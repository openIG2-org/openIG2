//! The battle screen on a live battle slot (re/screens/spacewar.md §4.1, §9): what runs it each frame, shared by the
//! window and the scripted snapshot (`--screen spacewar --battle FILE --script S`). The sim's battle advances with the
//! world's ticks; the screen keeps its own state ([`SpaceWarUi`]) and sends its orders as lockstep commands.

use ig2_net::Command;

use crate::spacewar_screen::Gfx;
use crate::spacewar_ui::{Out, SpaceWarUi};
use crate::world::World;

pub struct Live {
    pub ui: SpaceWarUi,
    pub gfx: Option<Gfx>,
    /// The battle tick the poses last saw.
    seen_tick: i32,
    /// When the last battle tick came and the time between the last two (ms): the share of the next tick passed.
    ticked: (u32, u32),
    /// `STAR_M.RAW` (kep 0x1f): the camera cluster's hot-spot mask.
    mask: Vec<u8>,
    /// The mouse buttons held.
    pub left: bool,
    pub right: bool,
    /// The opening zoom has ended.
    zoomed: bool,
    /// The end check closed the battle (`SpaceWarVege` clears `spacewarbanvanbarkacs`, exe 0xF176EE).
    pub ended: bool,
    /// The pointer in window pixels and the window's size (`SpaceWar_Autoscroll` reads the physical window), the
    /// UI ticks done (`Fake_FRISSITES`' 100 Hz loop).
    pub pointer: [i32; 2],
    pub window: [i32; 2],
    ticks100: u64,
    /// The effects (`None` without the exe's tables).
    pub fx: Option<crate::spacewar_fx::Fx>,
    /// The weapon loops' channels (the shots' handles `+0x84..`), the window's.
    pub loops: std::collections::HashMap<(usize, usize, u8), usize>,
    /// The hot-spots' tooltip.
    tip: crate::kit::tooltip::Tooltip,
    /// The frame's tooltip and pointer, which go over the top bar and the tutorial's window (`UpdateFrame` draws
    /// them last): the caller appends them after those.
    pub over_bar: Option<crate::render::Frame>,
    /// Ours (ADR 0077): the modern HUD's placed controls (its last frame's), while it is on.
    pub modern: Option<crate::battle_modern::State>,
    /// The zoom-out runs towards the options screen (`starmaphovaleptovabb = 0xd`, `SpaceWar_Kilep` phase 1).
    pub to_options: bool,
    /// The zoom-out runs towards another screen (an F-key or the top bar's spot 7, both only with `DEBUGX`): its
    /// `AktKep`. At its end the battle is parked and the starmap asks for it again at once (re/screens/spacewar.md §4.1.2).
    pub to_screen: Option<i32>,
}

impl Live {
    /// `SpaceWar_Belep` on battle slot `slot`, from the starmap camera `cam`.
    pub fn enter(world: &mut World, slot: usize, cam: &crate::starmap::Camera, install: &ig2_formats::Install, now: u32) -> Option<Self> {
        let b = world.game.realtime.slots.get(slot)?;
        let me = world.game.local_view().empire as i32;
        let mut ui = SpaceWarUi::enter_as(slot, b, cam, now, me);
        if let Some((ready, pick)) = world.game.formation_side(slot, me) {
            ui.mp_formation(ready, pick);
        }
        let mask = install.read("dataraw/screen/star_m.raw").ok().and_then(|b| b.get(800..800 + 640 * 480).map(|x| x.to_vec())).unwrap_or_default();
        let seen_tick = b.tick;
        world.game.sp_battles.on_screen = true;
        world.game.realtime.fx.clear();
        let fx = crate::spacewar_fx::Tables::read(install).map_err(|e| eprintln!("ig2-client: the battle effects' tables: {e}")).ok().map(crate::spacewar_fx::Fx::new);
        Some(Self { ui, gfx: None, seen_tick, ticked: (now, 50), mask, left: false, right: false, zoomed: false, ended: false, pointer: [320, 240], window: [640, 480], ticks100: now as u64 / 10, fx, loops: Default::default(), tip: Default::default(), over_bar: None, modern: None, to_options: false, to_screen: None })
    }

    /// The end check closed the battle (`AktKepKell = 2`): `SpaceWar_Kilep`'s zoom-out.
    pub fn over(&mut self, world: &World, now: u32) {
        self.ended = true;
        if let Some(b) = world.game.realtime.slots.get(self.ui.slot) {
            self.ui.leave(b, now);
        }
    }

    /// Esc or O (`ESC_Pressed`, `AktKepKell = 0xd`): `SpaceWar_Kilep`'s phase 1 (exe 0x562b50) plays the zoom-out to
    /// the starmap first; the options screen opens when it ends (phase 2, `OptionsHarcFolyik = 1`).
    pub fn leave_for_options(&mut self, world: &World, now: u32) {
        if let Some(b) = world.game.realtime.slots.get(self.ui.slot) {
            self.ui.leave_at(b, now, 5.0);
            self.to_options = true;
        }
    }

    /// `AktKepKell = to` for another screen (`SpaceWar_Kilep` phase 1, exe 0x562b50): the zoom-out at the normal speed,
    /// `starmaphovaleptovabb = to`.
    pub fn leave_for_screen(&mut self, world: &World, now: u32, to: i32) {
        if let Some(b) = world.game.realtime.slots.get(self.ui.slot) {
            self.ui.leave(b, now);
            self.to_screen = Some(to);
        }
    }

    /// Back from the options screen: `AktKep = OptionsElottiKep` (0xb → 2) with `starmaphovaleptovabb = 0xb`, and the
    /// starmap asks for the battle again at once; `SpaceWar_Belep` keeps the screen's state (`initgfx` is guarded) and
    /// plays the opening zoom from the starmap again (the intro flag, exe trace 2026-10-25). The exe shows the
    /// starmap for its `_Belep` load (~100 ticks); the client loads without those ticks (re/screens/input.md §1.1).
    pub fn reenter(&mut self, world: &mut World) {
        world.game.sp_battles.on_screen = true;
        self.to_options = false;
        self.to_screen = None;
        self.zoomed = false;
        self.ui.reenter();
    }

    /// The frame's update: the poses after the battle ticks, the UI ticks (`FRISSIT_SpaceWar2`, `SpaceWar_Autoscroll`), the view animation,
    /// the fade the end check reads.
    pub fn update(&mut self, world: &mut World, now: u32) -> Vec<Out> {
        let mut out = Vec::new();
        let events: Vec<_> = std::mem::take(&mut world.game.realtime.fx).into_iter().filter(|e| e.0 == self.ui.slot).map(|e| e.1).collect();
        let Some(b) = world.game.realtime.slots.get(self.ui.slot) else { return out };
        let ticks = (b.tick - self.seen_tick).clamp(0, 8);
        for k in 0..ticks {
            self.ui.battle_ticked(b);
            if k == 0 {
                for e in &events {
                    self.ui.battle_voice(b, e);
                }
            }
            if let Some(fx) = self.fx.as_mut() {
                let (eye, target) = self.ui.eye_target();
                let back = crate::scene::normalise([eye[0] - target[0], eye[1] - target[1], eye[2] - target[2]]);
                let matrices: Vec<_> = self.ui.units.iter().map(|g| g.matrix).collect();
                fx.tick(b, &world.game.rules.space.weapons, if k == 0 { &events } else { &[] }, &matrices, back);
                out.extend(fx.sounds.drain(..).map(Out::Sound));
            }
        }
        // `setsounds` after `Update3D`: the loops once a rendered frame.
        if let Some(fx) = self.fx.as_mut() {
            fx.frame_loops(b, &world.game.rules.space.weapons);
            out.extend(fx.loop_out.drain(..).map(Out::Loop));
        }
        self.seen_tick = b.tick;
        if ticks > 0 {
            self.ticked = (now, now.wrapping_sub(self.ticked.0).div_ceil(ticks as u32).clamp(10, 500));
        }
        if let Some(x) = self.fx.as_mut().and_then(|fx| fx.extra.as_mut()) {
            x.sub = (now.wrapping_sub(self.ticked.0) as f32 / self.ticked.1 as f32).min(0.999);
        }
        // `Fake_FRISSITES`' 100 Hz loop (exe 0x4de850, `while now − stamp > 10`) runs `FRISSIT_SpaceWar2` and then
        // `SpaceWar_Autoscroll` (off while the tutorial runs) once per UI tick (§7.2).
        let due = (now as u64 / 10).saturating_sub(self.ticks100).min(10);
        self.ticks100 += due;
        if due > 0 {
            let combat = world.game.state.combat();
            let tech = &world.game.rules.space.building_tech;
            let blocks = world.game.state.buildings.get(b.planet.max(0) as usize);
            let gun_tech = b.guns.iter().map(|g| blocks.and_then(|x| x.get(g.building.max(0) as usize)).filter(|_| g.building > 0).and_then(|x| tech.get(x[0] as usize)).map_or(-1, |&t| t as i32)).collect();
            let hp = &world.game.rules.space.building_hp;
            let gun_hp = b.guns.iter().map(|g| blocks.and_then(|x| x.get(g.building.max(0) as usize)).filter(|_| g.building > 0).map_or([0; 2], |x| [i32::from_le_bytes(x[4..8].try_into().unwrap()), hp.get(x[0] as usize).copied().unwrap_or(0)])).collect();
            let plans = crate::spacewar_ui::Plans { designs: &combat.designs, ships: &combat.ships, gun_tech, gun_hp, firepower: &world.game.rules.ai.design.firepower, fleets: &world.game.state.fleets };
            let scroll = world.game.state.mem.u8(ig2_sim::save::va::TUTORIAL_ACTIVE) == 0;
            self.ui.story_no_retreat = world.game.state.mem.i32(ig2_sim::save::va::STORY_ADAT + 0x98) != 0;
            // Ours (ADR 0077): the modern rail reaches the window's right edge, where the original's column ended 20
            // pixels short of it: on the rail the right edge doesn't scroll.
            let mut at = self.pointer;
            if let Some(m) = &self.modern {
                let v = crate::font::Virtual::new([self.window[0] as f32, self.window[1] as f32]);
                if at[0] as f32 >= v.x0 + m.rail_left() * v.k {
                    at[0] = at[0].min(self.window[0] - 9);
                }
            }
            for _ in 0..due {
                self.ui.tick(b, &plans, &mut out);
                if scroll {
                    self.ui.autoscroll(at, self.window, self.left || self.right);
                }
            }
        }
        self.ui.frame(b, now, &mut out);
        // Without a formation phase nothing on this screen unpauses the battle: the top bar's pause button does
        // (spec §7.4; `IG2_gameUpdate` exe 0x4e0440), and not during the zoom (`nemlehetidotallitani`).
        if !self.zoomed && !self.ui.entering && !self.ui.restoring && self.ui.fade >= 1.0 {
            self.zoomed = true;
        }
        if due > 0 {
            if let Some(pick) = self.ui.formation_due() {
                if self.ui.mp_phase {
                    world.send(Command::SpaceFormation { battle: self.ui.slot as u8, pick });
                } else {
                    world.game.pick_formation(self.ui.slot, pick);
                    if let Some(b) = world.game.realtime.slots.get(self.ui.slot) {
                        self.ui.placed(b);
                    }
                }
            }
            // An MP pick lands some turns later (ADR 0023), and the other sides' picks too.
            if let Some(b) = world.game.realtime.slots.get(self.ui.slot).filter(|b| self.ui.mp_phase && self.ui.formation(b)) {
                self.ui.placed(b);
            }
        }
        world.game.sp_battles.fade = self.ui.fade;
        out
    }

    /// The frame's input (`SpwC::main`, the retreat window, then `SpaceWarMouse` after the picture) and its picture
    /// on the starmap's view `v` (the top bar is the caller's).
    #[allow(clippy::too_many_arguments)]
    pub fn frame(&mut self, world: &World, r: &mut crate::render::Renderer, install: &ig2_formats::Install, assets: &crate::starmap::Assets, v: &mut crate::starmap::View, hud: &crate::ui::Hud, tables: &ig2_rules::Rules, mouse: [f32; 2], shift: bool, now: u32, alpha: f32, t: f32, size: [f32; 2], globe: Option<crate::render::TexId>) -> (Option<crate::render::Frame>, Vec<Out>) {
        let mut out = Vec::new();
        let Some(b) = world.game.realtime.slots.get(self.ui.slot) else { return (None, out) };
        // Under the modern HUD its controls are the original's hot-spots, at the point on them the original's code
        // reads (the radar, the slider); the original's own places are the battlefield's.
        let pointer = mouse;
        let (raw, mut mouse) = match self.modern.as_ref().map(|m| m.spot(mouse)) {
            Some(Some((id, at))) => (Some(id), at),
            // The battlefield fills the window: beyond the original's 640 × 480 it is the battlefield too.
            Some(None) => (Some(self.ui.spot(&self.mask, mouse).map_or(0x4c, |s| if crate::battle_modern::replaced(s) { 0x4c } else { s })), mouse),
            None => (self.ui.spot(&self.mask, mouse), mouse),
        };
        let spot = self.ui.latch(raw);
        // A latched drag keeps its control's mapping (the radar's pan, the slider), clamped to it; one begun on the
        // battlefield keeps the real pointer across the HUD (`Mouse_Megfogva`).
        if let Some(m) = &self.modern {
            match spot {
                Some(id @ (0x1f | 0x37)) => mouse = m.map_to(id, pointer).unwrap_or(mouse),
                Some(0x4c) => mouse = pointer,
                _ => {}
            }
        }
        self.ui.mouse = mouse;
        self.ui.buttons(self.left, self.right, spot == Some(0x4c));
        self.ui.megfogva_update(spot);
        if !self.left && self.ui.retreat_window {
            let yes = match &self.modern {
                Some(m) => m.yes(pointer),
                None => crate::spacewar_hud::retreat_hover(hud, mouse) == 1,
            };
            let paused = world.game.state.mem.u8(ig2_sim::save::va::TUTORIAL_PAUSED) != 0;
            self.ui.retreat_window_frame(yes, paused, &mut out);
        }
        self.ui.hot_spots(b, spot, now, &mut out);
        let mut shown = self.ui.shown(b, tables);
        shown.modern = self.modern.is_some();
        shown.fx = self.fx.as_ref().map(|fx| (fx, world.game.rules.space.weapons.as_slice()));
        // The guns' buildings' damaged fraction (`building +4 / EpuletekLeiro[type] +8`).
        let blocks = world.game.state.buildings.get(b.planet.max(0) as usize);
        let hp = &world.game.rules.space.building_hp;
        shown.gun_damage = b
            .guns
            .iter()
            .map(|g| {
                let Some(x) = blocks.and_then(|x| x.get(g.building.max(0) as usize)).filter(|_| g.building > 0) else { return 0.0 };
                let max = hp.get(x[0] as usize).copied().unwrap_or(0);
                if max == 0 { 0.0 } else { i32::from_le_bytes(x[4..8].try_into().unwrap()) as f32 / max as f32 }
            })
            .collect();
        // A selected gun's building's model (`kisinfogfxfrissit` ELF 0x6860c0): `TTeruletek[t − 1]` of its
        // `EpuletekLeiro` tech `t` (+0), with 0x71 and 0x73 swapped.
        if self.ui.info_type >= 50000 {
            let kind = blocks.and_then(|x| x.get((self.ui.info_type - 50000) as usize)).map_or(0, |x| x[0]);
            let tech = tables.buildings.get(kind as usize).filter(|_| kind != 0).map(|x| match x.tech { 0x71 => 0x73, 0x73 => 0x71, t => t });
            shown.info_other = tech.and_then(|t| tables.research_screen.models.get((t as usize).wrapping_sub(1)).filter(|n| !n.is_empty()).map(|n| (n.clone(), true)));
        }
        let gfx = self.gfx.get_or_insert_with(|| Gfx::load(r, install, &shown));
        crate::spacewar_screen::prepare(v, gfx, assets.white, &shown);
        v.battle_fade = Some(shown.erosseg);
        let mut frame = v.build(assets, &world.prev, &world.curr, alpha, t);
        let surface = world.curr.planets.iter().find(|p| p.index as i32 == b.planet).map(|p| p.surface);
        // `StarmapGfx2D_1`'s names while `starmaphideflottak` is clear (e > 0; spec §5.2), under the console.
        if shown.erosseg > 0.0 {
            hud.draw_starmap_names(&mut frame, v, assets, &world.prev, &world.curr, alpha, t);
        }
        crate::spacewar_screen::draw(&mut frame, r, install, gfx, assets, &v.camera, hud, &shown, surface, size);
        let lv = world.game.local_view();
        let sel = crate::orders::Selection { mode: lv.starmap_mode, planet: lv.planet.max(0) as usize, fleet: lv.fleet.max(0) as usize };
        hud.draw_battle_starmap(&mut frame, &world.game.state, tables, v, &world.prev, &world.curr, &sel, alpha, t, shown.fade, globe);
        let virt = crate::font::Virtual::new(size);
        if let Some(big) = shown.big.as_ref().filter(|_| !shown.modern) {
            crate::spacewar_hud::big_box(&mut frame, hud, &virt, &shown, big);
        }
        // The notices end at virtual x 620; the modern rail's left edge where a narrow screen puts it nearer.
        let dx = self.modern.as_ref().map_or(0.0, |m| (m.rail_left() - 8.0 - 620.0).min(0.0));
        crate::spacewar_hud::notices(&mut frame, hud, &virt, [b.human_retreated, b.ai_retreated, self.ui.formation(b)], self.ui.column[0], self.ui.fade, dx);
        if self.ui.mp_waiting(b) {
            crate::spacewar_hud::waiting(&mut frame, hud, &virt, self.ui.fade);
        }
        // The MP versus banner (exe 0x57f800): with more than one empire present (`+0xe30`), the first two of the
        // list (`+0xe09`, `+0xe0a`) with their players' names (`PlayerNev` 0xBAE588, 11 bytes each).
        if world.game.state.mem.u8(ig2_sim::save::va::MULTIPLAYER) != 0
            && b.present.empires.len() > 1
            && let Some(t0) = self.ui.start_ms
        {
            let name = |e: usize| {
                let r = world.game.state.mem.read(0xBAE588 + 0xb * e as u32, 0xb);
                r[..r.iter().position(|&c| c == 0).unwrap_or(r.len())].to_vec()
            };
            let emp = |e: usize| hud.empire_names.get(e).cloned().unwrap_or_default();
            let (a, c) = (b.present.empires[0].0 as usize, b.present.empires[1].0 as usize);
            let mut t = emp(a);
            t.extend(b" (");
            t.extend(name(a));
            t.extend(b") vs. ");
            t.extend(emp(c));
            t.extend(b" (");
            t.extend(name(c));
            t.extend(b")");
            // `a2az` (Hungarian articles; the other languages' texts have no markers).
            let t = crate::diplomacy::articles(&t, hud.texts.lang == ig2_formats::text::Lang::Hu);
            crate::spacewar_hud::banner(&mut frame, hud, &virt, &t, now.saturating_sub(t0), self.ui.fade);
        }
        // `WriteRetreatWindow` is the frame's last text (spec §3 step 14), over the console and the radar.
        if self.ui.retreat_window && !shown.modern {
            crate::spacewar_hud::retreat_window(&mut frame, hud, &virt, mouse);
        }
        // The tooltip (`GFX_DateMoneyScrollFade`'s fader pass 3) and the cursor (`UpdateFrame`): `MousePointerType` 0 → 1,
        // 2 → 5, 3 → 7, 4 → 6; 1 keeps the hot-spots' type 1.
        let tips = crate::spacewar_hud::tooltips(hud, &shown, self.ui.formation(b));
        self.tip.moved(pointer);
        let under = raw.map_or(0, |a| a.saturating_sub(0x1e));
        let len = tips.get(under as usize).map_or(0, |t| t.len());
        self.tip.update(now as f64, if len == 0 { 0 } else { under }, len, self.left || self.right);
        let mut top = crate::render::Frame::new([0.0; 4]);
        if let (Some(t), Some(font), false) = (tips.get(self.tip.shown as usize), hud.font.as_ref(), shown.modern) {
            self.tip.draw(&mut top, font, hud.white, &virt, &hud.palette, t);
        }
        let kind = match shown.pointer {
            0 | 1 => 1,
            2 => 5,
            3 => 7,
            4 => 6,
            _ => 1,
        };
        // Ours (ADR 0073 §6): the modern pointer set (select, move, attack) with modern cursors on.
        if crate::gui::ds::cursor::modern() {
            hud.draw_pointer_phase(&mut top, size, [pointer[0] as i32, pointer[1] as i32], kind, self.ticks100);
        } else {
            crate::spacewar_hud::cursor(&mut top, &virt, gfx.cursor, kind, self.ticks100, pointer);
        }
        self.over_bar = Some(top);
        let (units, guns) = crate::spacewar_screen::pick(gfx, assets, &shown, &v.camera);
        let plane = crate::spacewar_screen::plane_point(&shown, mouse, crate::spacewar_ui::PLANE_H * shown.view.scale);
        let cam = v.camera;
        let pole = |p: [f32; 2], y: f32| crate::spacewar_screen::pole_height(&shown, &cam, p, y);
        self.ui.mouse_frame(b, &units, &guns, plane, pole, shift, spot == Some(0x4c), &mut out);
        (Some(frame), out)
    }

    /// `nemlehetidotallitani` (exe 0xBAD0D4) clear: `SpaceWar_Belep` sets it and the opening zoom's end clears it (spec
    /// §2.5), so the pause and speed keys and buttons wait for the zoom (`DoKeyboard`, `IG2_gameUpdate`).
    pub fn clock_free(&self) -> bool {
        self.zoomed && !self.ui.leaving
    }

    /// The commands an output becomes (`Multi_Send(.., EN, ..)`); `Out::Click` and `Out::Left` are the caller's.
    pub fn commands(&self, o: &Out) -> Vec<Command> {
        use ig2_net::StarmapCmd;
        use ig2_sim::game::StarmapOrder;
        match o {
            Out::Order(order) => vec![Command::SpaceOrder { battle: self.ui.slot as u8, order: (*order).into() }],
            Out::Start if self.ui.mp_phase => vec![Command::SpaceReady { battle: self.ui.slot as u8 }],
            Out::Start => vec![
                Command::Starmap { order: StarmapCmd::from(StarmapOrder::Speed { level: 1 }) },
                Command::Starmap { order: StarmapCmd::from(StarmapOrder::Pause { paused: false }) },
            ],
            Out::Left => vec![Command::SpaceBattleLeft],
            Out::Click | Out::Sound(_) | Out::Loop(_) => Vec::new(),
        }
    }
}

/// The screen's view after leaving: the starmap's own camera again.
pub fn restore_view(v: &mut crate::starmap::View) {
    v.camera.look = None;
    v.battle_fade = None;
    v.backdrop.clear();
}
