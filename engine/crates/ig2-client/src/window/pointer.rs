//! What `UpdateFrame` (exe 0x4e3e90) draws over a finished frame, last (re/screens/input.md §8): the hot-spot tooltip
//! (here the top bar's; the screens with their own keep theirs), then the game pointer, `MOUSE.BMP`'s 20 × 20 cell of
//! column `Mouse_Tipus` and row `(MouseFazis / 5) % 40`. Nothing while a screen changes (`Belep`/`Atlepes`).

use super::App;
use crate::render::Frame;

/// The colony screen's part of the overlay: its pointer (virtual pixels), tooltip (hot-spot id and text), pointer type
/// and phase.
struct ColonyOver {
    at: [f32; 2],
    tip: Option<(u32, Vec<u8>)>,
    kind: i32,
    phase: u64,
}

/// The tooltip and pointer of one frame, picked before the frame borrows the window ([`App::frame_overlay`]).
#[derive(Default)]
pub(super) struct Overlay {
    tip: Option<(crate::kit::Tooltip, Vec<u8>)>,
    /// The pointer's place (virtual pixels), type and phase (`MouseFazis`).
    pointer: Option<([i32; 2], i32, u64)>,
    /// The multiplayer wait overlay, while it is open.
    wait: Option<crate::mp_wait::Wait>,
    /// The replay viewer's bar (ADR 0038 §6).
    replay: Option<crate::replay_viewer::Bar>,
}

impl Overlay {
    /// The wait overlay, the tooltip, then the pointer, over everything.
    pub fn draw(&self, f: &mut Frame, h: &crate::ui::Hud, size: [f32; 2]) {
        if let (Some(w), Some(font)) = (&self.wait, &h.font) {
            w.draw(f, font, h.white, &crate::font::Virtual::new(size), &h.palette, &|n| h.texts.get(18, 5, n), web_time::Instant::now());
        }
        if let (Some(b), Some(font)) = (&self.replay, &h.font) {
            let d = crate::options::Draw { font, white: h.white, glow: h.white, v: crate::font::Virtual::new(size), palette: &h.palette, texts: &h.texts, now_ms: 0.0 };
            b.draw(f, &d);
        }
        if let (Some((t, text)), Some(font)) = (&self.tip, &h.font) {
            t.draw(f, font, h.white, &crate::font::Virtual::new(size), &h.palette, text);
        }
        if let Some((at, kind, phase)) = self.pointer {
            h.draw_pointer_phase(f, size, at, kind, phase);
        }
    }
}

impl App {
    /// The starmap's tooltip at `at` (`crate::starmap_tip`).
    fn starmap_tip(&mut self, at: [f32; 2]) -> Option<crate::starmap_tip::StarmapTip> {
        let console = self.console_spot(at);
        let c = crate::starmap_tip::Ctx {
            texts: &self.hud.as_ref()?.texts,
            state: &self.world.game.state,
            sel: self.selection(),
            menus: &self.menus,
            panels: &self.panels,
            console,
            locked: self.tutorial.as_ref().is_some_and(|t| t.t.gates.starmap),
            human: self.world.curr.human,
        };
        crate::starmap_tip::tip(&c, at)
    }

    /// The starmap view's pointer type at `at` (`crate::orders::view_pointer`) when hot-spot 0x35 is the one under it:
    /// on without the long info, a panel or the tutorial's starmap lock, no lower spot under the pointer.
    fn starmap_view_pointer(&self, at: [f32; 2], tip: Option<u32>) -> Option<i32> {
        let locked = self.tutorial.as_ref().is_some_and(|t| t.t.gates.starmap);
        if locked || self.menus.info_on() || self.panels.info.is_some() || self.panels.transfer.is_some() || tip.is_some_and(|id| id != 0x35) {
            return None;
        }
        let v = self.view.as_ref()?;
        let sel = self.selection();
        let fleet_5c = self.world.game.state.fleets.get(sel.fleet).map_or(0, |f| i32::from_le_bytes([f[0x5c], f[0x5d], f[0x5e], f[0x5f]]));
        let c = crate::orders::ViewCtx { sel, production: self.panels.production_open(), redirect: self.menus.redirect, alt: self.modifiers.alt_key(), fleet_5c };
        crate::orders::view_pointer(&self.world.curr, &v.camera, at, &c)
    }

    /// The research screen's hand (`Research::hand`).
    fn research_hand(&self, at: [f32; 2]) -> bool {
        match (&self.research, &self.research_models) {
            (Some(r), Some(m)) => r.hand(&self.world.game.state, at, &m.centres),
            _ => false,
        }
    }

    /// The colony screen up (not under another screen).
    fn colony_shown(&self) -> bool {
        self.colony.is_some() && self.overlay.is_none() && self.spy.is_none() && self.help.is_none() && self.options.is_none()
    }

    /// The colony screen's tooltip, pointer type and phase at its pointer (`ColonyUi::tip`, `cursor`, `mouse_phase`).
    fn colony_overlay(&self) -> Option<ColonyOver> {
        let (Some(c), Some(h), Some(snap)) = (&self.colony, &self.hud, &self.world.colony_curr) else { return None };
        let at = crate::font::Virtual::new(c.view.camera.size).virtual_of(self.cursor);
        let ctx = crate::colony_ui::Ctx { state: &self.world.game.state, snap, rules: self.tables, sim: self.world.game.rules, texts: &h.texts, tech_name: &|t| h.tech_name(t) };
        Some(ColonyOver { at, tip: c.ui.tip(&ctx, at), kind: c.ui.cursor(&ctx, at), phase: c.ui.mouse_phase().max(0) as u64 })
    }

    /// The pointer on the 640 × 480 virtual screen of the screen up.
    fn overlay_at(&self) -> [f32; 2] {
        match () {
            _ if self.front.is_some() => self.front.as_ref().map_or([0.0; 2], |f| f.at),
            _ if self.options.is_some() => self.options.as_ref().map_or([0.0; 2], |o| o.s.at),
            _ if self.help.is_some() => self.help.as_ref().map_or([0.0; 2], |h| h.s.at),
            _ => self.starmap_virtual(self.virtual_cursor()),
        }
    }

    /// A screen hot-spot under `at` as `IG2_gameUpdate`'s hit test (exe 0x510390) finds one for a press: the screens'
    /// tooltips' `AktIkon`; the colony, the space battle and the screens without a hit test here count as one (their
    /// mains keep the pointer). Research's rows and models are no hot-spots (`ResearchGfx2D_2` and
    /// `CheckIfTalalmanyokFolottVan` test the pointer themselves).
    pub(super) fn screen_spot_at(&mut self, at: [f32; 2]) -> bool {
        let spot = |t: Option<&crate::kit::Tooltip>| t.is_none_or(|t| t.under != 0);
        if self.front.is_some() || self.colony.is_some() || self.spacewar.is_some() {
            return true;
        }
        if self.options.is_some() {
            return spot(self.options.as_ref().map(|o| &o.s.tip));
        }
        if self.help.is_some() {
            return spot(self.help.as_ref().map(|h| &h.s.tip));
        }
        if self.spy.is_some() {
            return spot(self.spy.as_ref().map(|s| &s.screen.tip));
        }
        match (self.overlay, &self.hud) {
            (Some(crate::ui::Screen::Research), _) => spot(self.research.as_ref().map(|r| &r.tip)),
            (Some(crate::ui::Screen::Design), _) => self.design.as_ref().is_none_or(|d| d.tip.under != 0),
            (Some(crate::ui::Screen::Trade), _) => spot(self.trade.as_ref().map(|t| &t.tip)),
            (Some(crate::ui::Screen::Info), Some(h)) => h.info.held.is_some() || h.info.spot_at(&self.tables.race_name_x, at, &self.world.ui).is_some(),
            (Some(crate::ui::Screen::Messages), Some(h)) => h.messages.spot_at(at).is_some(),
            (None, _) => self.starmap_tip(at).is_some(),
            _ => true,
        }
    }

    /// Once a frame: the top bar's tooltip (`Mouse_Init`'s texts `GetString(18, 1, n)` on every screen below 0xe,
    /// `UpdateFrame`'s rest timer) and the pointer `UpdateFrame` draws: none while a screen changes, outside the window,
    /// or where the screen draws its own (the colony, the space battle, the tutorial's parked recording); the hand (1) over the
    /// bar's spots, the main menu's rings and boxes, research's rows and models and design's pods and models, the
    /// starmap view's types 2/5/6/7, else the arrow (0).
    pub(super) fn frame_overlay(&mut self) -> Overlay {
        // The game draws its own pointer on every screen: the window's is hidden (a blank one outside the web, `Gpu`).
        #[cfg(target_arch = "wasm32")]
        if !self.cursor_hidden
            && let Some(g) = &self.gpu
        {
            g.window.set_cursor_visible(false);
            self.cursor_hidden = true;
        }
        let now = self.start.elapsed().as_secs_f64() * 1000.0;
        let at = self.overlay_at();
        // Ours (ADR 0079): the pointer and its tooltip stay where the pointer is; only the hot-spots see the modern long
        // info's remap.
        let drawn = if self.front.is_some() || self.options.is_some() || self.help.is_some() { at } else { self.virtual_cursor() };
        let game = self.front.is_none();
        let colony = self.colony_shown().then(|| self.colony_overlay()).flatten();
        let starmap_shown = game && self.colony.is_none() && self.overlay.is_none() && self.spy.is_none() && self.help.is_none() && self.options.is_none() && self.spacewar.is_none();
        // Ours (ADR 0065): under the modern HUD no bar spot, its panels' own tooltips over them, the map's elsewhere
        // but the info box's (8, 10, 11, its card's).
        let info_modern = self.info_modern_up();
        // The modern research and design screens (ADR 0071, 0075) have the modern bar too, and egui's pointer.
        let pages = self.research_modern_up() || self.design_modern_up();
        let modern = self.modern_up() || info_modern || pages;
        let over_gui = self.over_gui();
        // Ours (ADR 0082): the Modern interface's own bar on every screen, its keys' tooltips its own.
        let interface_modern = self.display.modern;
        let bar_spot = |at: [f32; 2]| if modern || interface_modern { None } else { crate::hud::bar_tip_spot(at) };
        let over_modern_bar = interface_modern && crate::hud::bar_tip_spot(colony.as_ref().map_or(at, |c| c.at)).is_some();
        let starmap = if starmap_shown && bar_spot(at).is_none() && !over_gui { self.starmap_tip(at).filter(|t| !modern || !(matches!(t.id, 8 | 10 | 11) || (t.id == 0x35 && t.now))) } else { None };
        // The info and messages screens' hot-spots (`Info_MouseInit`'s texts); a held one keeps its own (`Mouse_Megfogva`).
        let info = match (&self.hud, self.overlay) {
            (Some(h), Some(crate::ui::Screen::Info)) if game && !info_modern => {
                let id = h.info.held.or_else(|| h.info.spot_at(&self.tables.race_name_x, at, &self.world.ui));
                id.map(|id| (id, h.info.tip_text(id, &h.texts, &h.empire_names, &self.world.ui, at)))
            }
            // The messages screen's (`Messages_MouseInit`'s texts).
            (Some(h), Some(crate::ui::Screen::Messages)) if game => {
                h.messages.spot_at(at).map(|id| (id, crate::messages_screen::MessagesScreen::tip_text(id, &h.texts)))
            }
            _ => None,
        };
        // The screen's own pointer type where no bar spot is under the pointer (`Mouse_Tipus`, −1: the spot's, 0).
        // Every screen's spots pass 1 (the hand), the starmap's 0x33, 0x34, 0x35, 0x58, 0x59, 100 and 0x6f 0
        // (`Starmap_MouseInit` exe 0x5b99d0); the screens' own writers come on top.
        let spot = |t: Option<&crate::kit::Tooltip>| t.is_some_and(|t| t.under != 0);
        let screen_kind = match self.overlay {
            _ if !game || bar_spot(at).is_some() => 0,
            None | Some(crate::ui::Screen::Info) if over_gui => self.gpu.as_ref().map_or(0, |g| g.gui.pointer_kind()),
            Some(crate::ui::Screen::Research | crate::ui::Screen::Design) if pages && over_gui => self.gpu.as_ref().map_or(0, |g| g.gui.pointer_kind()),
            _ if self.options.is_some() => spot(self.options.as_ref().map(|o| &o.s.tip)) as i32,
            _ if self.help.is_some() => spot(self.help.as_ref().map(|h| &h.s.tip)) as i32,
            _ if self.spy.is_some() => spot(self.spy.as_ref().map(|s| &s.screen.tip)) as i32,
            // Under the modern panels the console's spots aren't there: the hand only over the models and pods.
            Some(crate::ui::Screen::Research) => ((!pages && spot(self.research.as_ref().map(|r| &r.tip))) || self.research_hand(at)) as i32,
            Some(crate::ui::Screen::Design) => self.design.as_ref().is_some_and(|d| (!pages && d.tip.under != 0) || d.pods.hand) as i32,
            Some(crate::ui::Screen::Trade) => spot(self.trade.as_ref().map(|t| &t.tip)) as i32,
            Some(crate::ui::Screen::Info | crate::ui::Screen::Messages) => info.is_some() as i32,
            None if starmap_shown => match starmap.as_ref().map(|t| t.id) {
                Some(id) if ![0x33, 0x34, 0x35, 0x58, 0x59, 100, 0x6f].contains(&id) => 1,
                id => self.starmap_view_pointer(at, id).unwrap_or(0),
            },
            _ => 0,
        };
        let mut out = Overlay::default();
        if game && self.akt_kep_now() < 0xe && !over_modern_bar {
            // `AktIkonKiir`: the bar's slots (2..=8) win over the screen's (id + 0x1e).
            let bar = bar_spot(at);
            let (slot, text) = match (bar, &self.hud, &colony, &starmap) {
                (Some(n), Some(h), ..) => (n, h.texts.get(18, 1, n as u16 - 1)),
                (None, _, Some(ColonyOver { tip: Some((id, t)), .. }), _) => (id + 0x1e, t.clone()),
                (None, _, _, Some(t)) => (t.id + 0x1e, t.text.clone()),
                (None, ..) if info.is_some() => info.clone().map_or((0, Vec::new()), |(id, t)| (id + 0x1e, t)),
                _ => (0, Vec::new()),
            };
            self.bar_tip.moved(colony.as_ref().map_or(drawn, |c| c.at));
            let len = text.split(|&b| b == 0).next().map_or(0, <[u8]>::len);
            if starmap.as_ref().is_some_and(|t| t.now) {
                self.bar_tip.update_now(now, slot, len);
            } else {
                self.bar_tip.update(now, slot, len, self.mouse_held != 0);
            }
            if self.bar_tip.shown != 0 {
                out.tip = Some((self.bar_tip, text));
            }
        }
        // The tutorial's recording moves the pointer (`Mouse_Tutorial_Kezel`); its shape is the hot-spot's under the
        // replayed spot as for a live one (`UpdateFrame`'s `Mouse_Tipus == -1` hit test, exe 0x4e3e90), none while parked
        // (`Mouse_Tipus = -2`).
        let replay = self.tutorial_owns_input();
        let own = self.spacewar.is_some() || (replay && self.tutorial_kind < 0);
        if (self.pointer_in || replay) && !own && !self.screen_changing() {
            out.pointer = Some(match &colony {
                // The colony's own type (spec §11.10), but the hand over the bar.
                Some(c) => {
                    let kind = if crate::hud::bar_tip_spot(c.at).is_some() { 1 } else { c.kind };
                    ([c.at[0] as i32, c.at[1] as i32], kind, c.phase)
                }
                None => {
                    let kind = if !game {
                        // Ours (ADR 0062): the hand over an egui page's buttons.
                        let page = self.options.as_ref().is_some_and(|o| o.s.modern.is_some()) || (self.options.is_none() && self.front.as_ref().is_some_and(|f| f.mp.is_some() || (f.mods.is_some() || f.custom.is_some()) || (f.s.modern && f.s.panel().is_some())));
                        if page { self.gpu.as_ref().map_or(0, |g| g.gui.pointer_kind()) } else { self.front.as_ref().is_some_and(|f| f.s.hand) as i32 }
                    } else if bar_spot(at).is_some() {
                        1
                    } else {
                        screen_kind
                    };
                    ([drawn[0] as i32, drawn[1] as i32], kind, now as u64 / 10)
                }
            });
        }
        // Ours (ADR 0077): over the modern fleet and transfer panels the tooltip is the panels' (the kit's look).
        if starmap_shown && self.fleet_modern_up() {
            let lang = self.hud.as_ref().map(|h| h.texts.lang);
            self.fleet_modern.tip = out.tip.take().zip(lang).map(|((_, t), lang)| ig2_formats::text::decode(t.split(|&b| b == 0).next().unwrap_or(&[]), lang).trim().to_string()).filter(|t| !t.is_empty());
        }
        // `GFX_DrawOver`'s last line: `Mouse_Tipus = DrawOverSelected > 0`; no tooltip under it.
        if self.mp_wait.is_open() {
            out.tip = None;
            if let Some(p) = &mut out.pointer {
                p.1 = (self.mp_wait.hover > 0) as i32;
            }
        }
        if self.mp_wait.shown() {
            out.wait = Some(self.mp_wait.clone());
        }
        if self.replay_bar_up() {
            let hover = crate::replay_viewer::Bar::spot(at);
            out.replay = self.world.viewer.as_ref().map(|v| v.bar(hover));
        }
        out
    }
}
