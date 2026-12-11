//! The design screen, part 2: editing (re/screens/design.md §6, §7). The scratch design `DesignTervTervezett`
//! (`DesignTervezesMod` 1 new, 2 redesign, 3 modify), the popups of `Design_Main` (ELF 0x509140 / exe 0x4b2190:
//! the hull list of "new", the sale of "delete", the pay-or-keep choice of OK while modifying, the pod row's tech
//! list), the pod counts' −/+ with the `KezdoIdo` repeat, the name input (`IOMode`, `IOAzonosito` 0x33), the keys of
//! `DesignKeyboardHandler` (0x508dc0) and `DesignKeyboardEscPressed` (0x509040), and the orders 0x33
//! (`DesignTervezesOk` 0x50b310) and 0x34 as [`DesignOrder`]s, whose events re-sort the list (`MULTIGET_Design`).

use ig2_sim::bytes::{i16_at, i32_at};
use ig2_sim::ai::design::{auto_design_record, recompute_record, slot_max, tech_fits};
use ig2_sim::ai::AiRules;
use ig2_sim::colony_side::TechTable;
use ig2_sim::game::{DesignOrder, OrderEvent};
use ig2_sim::save::{va, SaveState};

use crate::audio::CLICK;
use crate::design::{field, name, Design, POD};
use crate::font::Align;
use crate::render::Frame;
use crate::starmap_panels::Draw2d;

/// `PodMode2x`: the pod row's tech list.
const POD_MODE2_X: i32 = 400;

/// What the screen reads to edit: the save, its techs, the client's tables and the sim's design rules.
pub struct Ctx<'a> {
    pub install: &'a ig2_formats::Install,
    pub state: &'a SaveState,
    pub techs: &'a TechTable,
    pub rules: &'a ig2_rules::Rules,
    pub sim: &'a AiRules,
    /// `DesignDebug`.
    pub debug: bool,
    pub texts: Option<&'a crate::ui::UiTexts>,
}

impl Ctx<'_> {
    pub(crate) fn en(&self) -> usize {
        self.state.mem.i32(va::EN).clamp(0, 18) as usize
    }

    /// `PlayerFaj[EN]`.
    fn race(&self) -> u8 {
        self.state.mem.u8(va::PLAYER_FAJ + self.en() as u32)
    }

    /// `MoneyMennyi(EN, 0)`.
    fn money(&self) -> f64 {
        self.state.treasuries()[self.en()].available(0)
    }

    fn stored(&self, d: usize) -> Option<&[u8; 0x84]> {
        self.state.designs.get(self.en())?.get(d).filter(|_| d > 0)
    }
}

/// The popup texts: `DesignTorlesValasztasNev[0]` (`GetString(0x11, 3, 0x1c)`, the sale) and
/// `DesignModifyOkValasztasNev[0..3]` (`GetString(0x11, 3, 0x20..=0x22)`: keep the old units, refit them, not
/// enough money).
#[derive(Debug, Clone, Default)]
pub struct Names {
    pub sell: Vec<u8>,
    pub modify: [Vec<u8>; 3],
}

impl Names {
    pub fn read(texts: &crate::ui::UiTexts) -> Self {
        Self { sell: texts.get(0x11, 3, 0x1c), modify: [texts.get(0x11, 3, 0x20), texts.get(0x11, 3, 0x21), texts.get(0x11, 3, 0x22)] }
    }
}

/// A popup menu held open by the left button (`Designd*Mode`) at `dSelectX/Y`.
#[derive(Debug, Clone, PartialEq)]
pub enum Popup {
    /// `DesigndSelectAlapMode` (spot 1): the hulls the empire can build.
    Base { x: i32, y: i32, items: Vec<usize> },
    /// `DesigndSelectDeleteMode` (spot 4): one row, the sale and its price.
    Delete { x: i32, y: i32, text: Vec<u8> },
    /// `DesigndSelectRedesignOkMode` (spot 5 while modifying): keep the old units (unless `+0x37`), refit them for
    /// `cost`. `m` = `dSelectM`, the longer row in characters.
    ModifyOk { x: i32, y: i32, m: i32, rows: Vec<Vec<u8>> },
    /// `DesigndSelectPodMode2` (spot 0x54 on a row while `CanModify`): the techs that fit the chosen pod.
    PodRow { items: Vec<usize> },
}

/// The name input (`IOMode` with `IOAzonosito` 0x33): the scratch design's name, or in the viewing mode the stored
/// design's (written in place, with no order: re/deviations.md).
#[derive(Debug, Clone, PartialEq)]
pub struct NameEntry {
    pub text: Vec<u8>,
    pub cursor: usize,
    /// `IOGombnyomasraTorles`: the first key replaces the text.
    pub clear: bool,
    /// The stored design it edits (`None` = the scratch).
    pub stored: Option<usize>,
    /// Ours (modern, deviation 544): the text is another listed design's name.
    pub taken: bool,
    /// Ours: the selection and undo (`crate::text_edit`).
    pub sel: crate::text_edit::Sel,
}

crate::text_edit::edit_field!(NameEntry, |e, b| e.key(EntryKey::Char(b)), clear);

impl NameEntry {
    /// A key by the input's rules: the first character, Backspace or Delete with `clear` replaces the text.
    pub fn key(&mut self, k: EntryKey) {
        let e = self;
        let clear = std::mem::take(&mut e.clear);
        if clear && matches!(k, EntryKey::Char(_) | EntryKey::Back | EntryKey::Delete) {
            e.text.clear();
            e.cursor = 0;
        }
        match k {
            EntryKey::Char(ch) if e.cursor < NAME_MAX => {
                e.text.truncate(NAME_MAX - 1);
                e.text.insert(e.cursor.min(e.text.len()), ch);
                e.cursor += 1;
            }
            EntryKey::Back if !clear && e.cursor > 0 => {
                e.cursor -= 1;
                e.text.remove(e.cursor);
            }
            EntryKey::Delete if !clear && e.cursor < e.text.len() => {
                e.text.remove(e.cursor);
            }
            EntryKey::Left => e.cursor = e.cursor.saturating_sub(1),
            EntryKey::Right => e.cursor = (e.cursor + 1).min(e.text.len()),
            EntryKey::Home => e.cursor = 0,
            EntryKey::End => e.cursor = e.text.len(),
            _ => {}
        }
    }
}

/// A key of the name input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKey {
    Char(u8),
    Back,
    Delete,
    Left,
    Right,
    Home,
    End,
}

/// `IOMaxLen`.
const NAME_MAX: usize = 0x10;

/// `strlen`-style name bytes written into a record (NUL-ended).
fn set_name(r: &mut [u8; 0x84], s: &[u8]) {
    let n = s.len().min(0x15);
    r[..n].copy_from_slice(&s[..n]);
    r[n] = 0;
}

/// The trailing ASCII digits of `s` (`isdigit` from the end).
fn split_digits(s: &[u8]) -> (&[u8], &[u8]) {
    let k = s.iter().rposition(|b| !b.is_ascii_digit()).map_or(0, |i| i + 1);
    s.split_at(k)
}

fn atoi(s: &[u8]) -> i32 {
    s.iter().fold(0i32, |n, &b| n.wrapping_mul(10).wrapping_add((b - b'0') as i32))
}

/// `DesignElnevez(emp, base, out)` (ELF 0x5083a0 / exe 0x4aef90): `base` without its trailing number, numbered past
/// every live design of `emp` whose name starts with that stem; `base` itself when nothing matches and it had no
/// number above 0.
pub fn numbered_name(designs: &[[u8; 0x84]], base: &[u8]) -> Vec<u8> {
    let (stem, digits) = split_digits(base);
    let mut n = atoi(digits) + 1;
    let mut used = n > 1;
    for r in designs.iter().skip(1).filter(|r| i16_at(&r[..], field::DELETED) >= 0) {
        let other = name(r);
        if other.starts_with(stem) {
            n = n.max(atoi(split_digits(other).1) + 1);
            used = true;
        }
    }
    if !used {
        return base.to_vec();
    }
    let mut out = stem[..stem.len().min(12)].to_vec();
    out.extend_from_slice(n.to_string().as_bytes());
    out
}

/// Ours (modern, deviation 544): `name` is the name of a listed live design of `designs` other than `except`.
pub fn name_taken(designs: &[[u8; 0x84]], name: &[u8], except: Option<usize>) -> bool {
    designs.iter().enumerate().skip(1).any(|(i, r)| {
        Some(i) != except && i16_at(&r[..], field::DELETED) >= 0 && r[field::LISTED] & 1 != 0 && self::name(r) == name
    })
}

/// `ModifyPlan` (exe 0x4b5f40)'s version bump: a non-zero trailing number after a `v` or `V` (not the first
/// character) goes up by one, written `v%d`.
pub fn bumped_name(s: &[u8]) -> Vec<u8> {
    let (head, digits) = split_digits(s);
    match head.last() {
        Some(b'v' | b'V') if head.len() > 1 && atoi(digits) != 0 => {
            let mut out = head[..head.len() - 1].to_vec();
            out.extend_from_slice(format!("v{}", atoi(digits) + 1).as_bytes());
            out
        }
        _ => s.to_vec(),
    }
}

impl Design {
    /// The record the screen shows and edits: the scratch while editing (`DesignTervezesMod != 0`).
    pub fn edited<'a>(&'a self, state: &'a SaveState) -> Option<&'a [u8; 0x84]> {
        if self.mode != 0 {
            Some(&self.scratch)
        } else {
            self.record(state)
        }
    }

    /// `TervUjraSzamol(EN, −1, false, true)`.
    pub(crate) fn recompute(&mut self, c: &Ctx) {
        recompute_record(&c.sim.design, c.race(), &mut self.scratch);
    }

    /// `TalalmanyRarakhato(base, t, pod, 5, EN, race)` for t = 0..=0xc0: the techs that fit pod `k` of the scratch.
    fn fitting(&self, c: &Ctx, k: usize) -> Vec<usize> {
        let (hull, pt) = (i32_at(&self.scratch, field::HULL).max(0) as usize, i16_at(&self.scratch, field::RACE));
        (0..0xc1).filter(|&t| tech_fits(c.sim, c.techs, c.debug, hull, t, k, 5, c.en(), pt)).collect()
    }

    /// `min(GetMaxRarakhato(race, base, k), Talalmanyok[tech].+0x24)` on the scratch.
    pub(crate) fn scratch_max(&self, c: &Ctx, k: usize) -> i32 {
        let (hull, pt) = (i32_at(&self.scratch, field::HULL).max(0) as usize, i16_at(&self.scratch, field::RACE));
        slot_max(c.sim, pt, hull, k).min(c.techs.byte(self.scratch[0x50 + k] as usize, 0x24) as i32)
    }

    /// The bases the empire can build (`Alapok[1..25]`, and a mod's after them, whose hull tech has status 5 for `EN`
    /// and isn't obsolete).
    pub(crate) fn bases(&self, c: &Ctx) -> Vec<usize> {
        (1..c.rules.hulls.len())
            .filter(|&b| {
                let t = c.rules.hulls.get(b).map_or(0, |h| h.tech).clamp(0, 192) as usize;
                c.techs.status(t, c.en()) == 5 && c.techs.byte(t, 0x26) & 1 == 0
            })
            .collect()
    }

    /// Ours (ADR 0075): an act of the modern panels, run through the hot-spots' own code (`Design_Main`, §6.1): a
    /// row of the list pressed (spot 9) and the rows the held pointer moves onto, the console buttons (1..=8; 1, 4 and
    /// the modifying OK open their popup, which the left button's release picks from or closes), a pod row (0x54:
    /// the pod, and its tech list while `CanModify`, picked from on the release too), a pod count's −/+ held (the
    /// cells 0x35..=0x52 with the `KezdoIdo` repeat), the name (0x56).
    pub fn modern_act(&mut self, c: &Ctx, a: crate::design_modern::Act) {
        use crate::design_modern::Act;
        let on = |s: &Self, id: u32| s.sub_zoom == 0.0 && (id != 0x54 || (s.opened && !s.closing)) && s.spot_state(c.state, c.techs, c.rules, id);
        // Another control pressed while a popup is up: the popup closes unpicked first (its button let go elsewhere).
        if self.popup.is_some() && matches!(a, Act::Row(_) | Act::Key(_) | Act::Button(_) | Act::Pod(_) | Act::Name) {
            self.selected = -1;
            self.held = None;
            self.edit_release(c);
        }
        match a {
            Act::Row(m) if on(self, 9) && (1..=self.count()).contains(&m) => {
                self.sounds.push(CLICK);
                self.sounds.push(crate::design::des(2));
                if m != self.pointer {
                    self.retexture = true;
                }
                self.pointer = m;
                self.scroll_to_pointer();
            }
            // Held (`Mouse_Megfogva`): the row follows the pointer, no sound.
            Act::Follow(m) if on(self, 9) && (1..=self.count()).contains(&m) => {
                self.retexture |= m != self.pointer;
                self.pointer = m;
            }
            Act::Key(up) => self.key(if up { crate::design::Key::Up } else { crate::design::Key::Down }),
            Act::Button(id) if on(self, id) => {
                self.edit_press(c, id, [320.0, 240.0]);
                // A one-shot button's hold ends at once; a popup's waits for the release.
                if self.popup.is_none() {
                    self.held = None;
                }
            }
            Act::Pick(sel) if self.popup.is_some() => {
                self.selected = sel;
                self.held = None;
                self.edit_release(c);
            }
            Act::Close => {
                self.selected = -1;
                self.held = None;
                self.edit_release(c);
            }
            Act::Pod(k) if on(self, 0x54) => {
                self.sounds.push(CLICK);
                self.pod = k;
                self.pod_row_press(c);
            }
            Act::Hold(Some((k, plus))) => {
                let id = 0x33 + 2 * k as u32 + plus as u32;
                if self.held != Some(id) && (0x35..=0x52).contains(&id) && on(self, id) {
                    self.sounds.push(CLICK);
                    self.held = Some(id);
                    self.repeat = 0;
                    self.count_held(c, id);
                }
            }
            Act::Hold(None) if matches!(self.held, Some(0x35..=0x52)) => self.held = None,
            Act::Name => self.name_press(c),
            _ => {}
        }
    }

    /// The name input on `stored` (the viewing mode's design) or the scratch.
    fn start_entry(&mut self, text: Vec<u8>, stored: Option<usize>) {
        self.entry = Some(NameEntry { cursor: text.len(), text, clear: true, stored, taken: false, sel: Default::default() });
    }

    /// `RedesignPlan` (ELF 0x508a60 / exe 0x4b6940): a copy of the chosen design, renamed, as a new design.
    pub fn redesign(&mut self, c: &Ctx) {
        let Some(r) = c.stored(self.current()).copied() else { return };
        self.push_button(3);
        self.can_modify = true;
        self.pod = 0;
        self.mode = 2;
        self.scratch = r;
        let n = numbered_name(&c.state.designs[c.en()], name(&r));
        set_name(&mut self.scratch, &n);
        self.start_entry(n, None);
    }

    /// `ModifyPlan` (exe 0x4b5f40): the chosen design edited in place, its name's version bumped; the pods can be
    /// changed (`CanModify`).
    pub fn modify(&mut self, c: &Ctx) {
        let Some(r) = c.stored(self.current()).copied() else { return };
        self.mode = 3;
        self.scratch = r;
        self.can_modify = true;
        self.pod = 0;
        self.push_button(4);
        let n = bumped_name(name(&r));
        set_name(&mut self.scratch, &n);
    }

    /// `DesignCancel` (ELF 0x508d30 / exe 0x4aee90).
    pub fn cancel(&mut self, c: &Ctx) {
        self.recompute(c);
        self.push_button(3);
        self.can_modify = false;
        self.mode = 0;
        self.pod = 0;
        self.resort(c.state);
        self.entry = None;
    }

    /// `DesignTervezesOk(keepOld)` (ELF 0x50b310 / exe 0x4b1b20): the scratch goes to the sim as order 0x33 unless
    /// a redesign left it equal to its original (`TervEqual`).
    fn store(&mut self, c: &Ctx, keep_old: bool) {
        // Ours (modern, deviation 544): a name another design has keeps the edit open, the name input started.
        let except = e_except(self.mode, self.current());
        if self.modern && name_taken(&c.state.designs[c.en()], name(&self.scratch), except) {
            self.start_entry(name(&self.scratch).to_vec(), None);
            if let Some(e) = &mut self.entry {
                e.taken = true;
            }
            return;
        }
        self.can_modify = false;
        self.recompute(c);
        let mode = self.mode;
        if mode != 2 || c.stored(self.current()).is_none_or(|r| !design_equal(r, &self.scratch)) {
            clear_empty(&mut self.scratch);
            self.orders.push(DesignOrder::Store { mode: mode as i32, design: self.current() as i32, record: self.scratch, copy: keep_old });
        }
        self.mode = 0;
    }

    /// `Design_UjraRendez` with the chosen rank kept (`AktTerv = R[AktTervMutato]`).
    pub fn resort(&mut self, state: &SaveState) {
        self.order = crate::design::sorted(state, state.mem.i32(va::EN).clamp(0, 18) as usize);
        if self.count() == 0 {
            self.pointer = 0;
        }
        self.pointer = self.pointer.min(self.count());
    }

    /// `MULTIGET_Design`'s follow-ups for the human (`AktKep == 5 && DesignTervezesMod == 0 && !DeleteMode`).
    /// An order's event (`MULTIGET_Design`). The exe handles the frame's messages before `Design_Main`, so an
    /// order sent this frame acts on the next: the frame after the input is still drawn with the old `AktTerv`
    /// (OK on a new design slides the old hull out first) [obs: be1 after OK, design-edit.json].
    pub fn event(&mut self, e: &OrderEvent) {
        self.events.push(*e);
    }

    /// The events of the orders the last tick's `Design_Main` sent (`step`'s start).
    pub(crate) fn apply_events(&mut self, state: &SaveState) {
        for e in std::mem::take(&mut self.events) {
            self.apply_event(state, &e);
        }
    }

    fn apply_event(&mut self, state: &SaveState, e: &OrderEvent) {
        let en = state.mem.i32(va::EN).clamp(0, 18) as u8;
        if self.mode != 0 || matches!(self.popup, Some(Popup::Delete { .. })) {
            return;
        }
        match *e {
            OrderEvent::DesignStored { empire, design } if empire == en => {
                self.resort(state);
                if let Some(k) = self.order.iter().position(|&d| d == design) {
                    self.pointer = k;
                }
            }
            OrderEvent::DesignSold { empire, design, holder: 0 } if empire == en => {
                if self.current() == design && self.count() <= self.pointer {
                    self.pointer = self.pointer.saturating_sub(1);
                }
                self.resort(state);
            }
            _ => return,
        }
        self.scroll_to_pointer();
    }

    /// The left button went down on `id` (`Design_Main` with `Mouse_Lenyom`). True = handled here.
    pub fn edit_press(&mut self, c: &Ctx, id: u32, at: [f32; 2]) -> bool {
        let (mx, my) = (at[0] as i32, at[1] as i32);
        match id {
            1 => {
                self.sounds.push(CLICK);
                self.push_button(0);
                let items = self.bases(c);
                let y = 0x16e - 13 * items.len() as i32;
                self.popup = Some(Popup::Base { x: mx + 12, y, items });
                self.held = Some(1);
                self.hover_popup(at);
            }
            4 if !self.tutorial_paused => {
                self.sounds.push(CLICK);
                self.push_button(5);
                let (_, sum) = crate::starmap_info::units_of(c.state, c.en() as u8, 0, self.current());
                let div = crate::starmap_info::sale_divisor(c.state, c.en() as u8, self.current());
                let price = if div < 0.0 { 0 } else { (sum as f32 / div) as i32 };
                let mut text = self.names.sell.clone();
                text.extend_from_slice(price.to_string().as_bytes());
                self.popup = Some(Popup::Delete { x: mx + 16, y: my - 8, text });
                self.held = Some(4);
                self.hover_popup(at);
            }
            5 if self.sub_zoom == 0.0 => {
                self.sounds.push(CLICK);
                self.push_button(0);
                self.recompute(c);
                if self.mode == 3 {
                    self.popup = Some(self.modify_ok(c, at));
                    self.held = Some(5);
                    self.hover_popup(at);
                } else {
                    // `Design_Main` (exe 0x4b29e0): the tutorial's 0xc on hull model 6 (`AktAlap`) with a pod fitted.
                    let pods = self.scratch.get(0x4c).copied().unwrap_or(0) as usize;
                    if self.model == 6 && (1..=pods).any(|i| self.scratch.get(0x50 + i).is_some_and(|&t| t != 0)) {
                        self.tutorial.push(0xc);
                    }
                    self.store(c, false);
                }
            }
            // The 3D −/+ only with nothing sliding and a pod chosen (no click otherwise).
            0x1f | 0x20 if !self.buttons_free() => {}
            0x1f | 0x20 | 0x35..=0x52 => {
                self.sounds.push(CLICK);
                self.held = Some(id);
                self.repeat = 0;
                self.count_held(c, id);
            }
            // The `onRelease` spots: `IG2_gameUpdate` (exe 0x4e0440) hands them to `Design_Main` once, on the press
            // (`Mouse_Lenyom`: their click), then runs frames until the button is up.
            2 | 3 => {
                self.sounds.push(CLICK);
                if id == 2 {
                    self.redesign(c);
                } else {
                    self.modify(c);
                }
            }
            6 => {
                self.sounds.push(CLICK);
                self.cancel(c);
            }
            7 => {
                self.sounds.push(CLICK);
                self.push_button(4);
                let (en, race) = (c.en(), c.race());
                // `TervAutoDesign` (exe 0x541a7f) raises the tutorial's 0xb per slot it fills while the human has laser
                // 2.0 (tech 0x12) on a hull of tech 5.
                let raised = auto_design_record(c.sim, c.techs, c.debug, &mut self.scratch, en, race, 0, true);
                self.tutorial.extend(std::iter::repeat_n(0xb, raised));
                self.recompute(c);
            }
            8 => {
                self.sounds.push(CLICK);
                self.push_button(5);
                ig2_sim::spacewar::clear_design_record(&mut self.scratch);
                self.recompute(c);
            }
            _ => return false,
        }
        true
    }

    /// `Design_Main` on OK while modifying: the rows and where they open.
    fn modify_ok(&self, c: &Ctx, at: [f32; 2]) -> Popup {
        let one = c.stored(self.current()).is_some_and(|r| r[field::NO_SPEED] & 1 != 0);
        let cost = self.refit_cost(c);
        let mut refit = if (cost as f64) <= c.money() || cost < 1 { self.names.modify[1].clone() } else { self.names.modify[2].clone() };
        refit.extend_from_slice(b" - $");
        refit.extend_from_slice(cost.to_string().as_bytes());
        let keep = if one { 0 } else { self.names.modify[0].len() };
        let m = refit.len().max(keep) as i32;
        let x = (at[0] as i32 + 12).min((m + 1) * -8 + 0x27c);
        let y = at[1] as i32 - if one { 0x13 } else { 0x22 };
        let rows = if one { vec![refit] } else { vec![self.names.modify[0].clone(), refit] };
        Popup::ModifyOk { x, y, m, rows }
    }

    /// `max(0, (HanyHajoVanATervbol(EN, 0, AktTerv)·scratch.+0x24 − TervHajoinakAra(EN, 0, AktTerv))·2)`.
    fn refit_cost(&self, c: &Ctx) -> i32 {
        let (n, sum) = crate::starmap_info::units_of(c.state, c.en() as u8, 0, self.current());
        (n.wrapping_mul(i32_at(&self.scratch, field::PRICE)).wrapping_sub(sum)).wrapping_mul(2).max(0)
    }

    /// While held: the popup row under the pointer (`dSelected`).
    pub fn hover_popup(&mut self, at: [f32; 2]) {
        let (mx, my) = (at[0] as i32, at[1] as i32);
        self.selected = -1;
        match &self.popup {
            Some(Popup::Base { x, y, items }) => {
                for (n, &b) in items.iter().enumerate() {
                    let n = n as i32;
                    if *x <= mx && mx <= x + 0x78 && y + 13 * n <= my && my < y + 13 * (n + 1) {
                        self.selected = b as i32;
                    }
                }
            }
            Some(Popup::Delete { x, y, text }) => {
                if *x <= mx && mx <= x + 6 * text.len() as i32 && *y <= my && my < y + 13 {
                    self.selected = 1;
                }
            }
            Some(Popup::ModifyOk { x, y, m, rows }) => {
                for i in 1..=rows.len() as i32 {
                    if *x <= mx && mx <= x + m * 8 && y + 15 * (i - 1) <= my && my < y + 15 * i {
                        self.selected = i;
                    }
                }
            }
            Some(Popup::PodRow { items }) => {
                let top = POD[1] as i32 + self.pod as i32 * 15;
                for (n, &t) in items.iter().enumerate() {
                    let n = n as i32;
                    if POD_MODE2_X < mx && mx < POD_MODE2_X + 0x6e && n * 13 + top + 2 <= my && my < n * 13 + top + 0xf {
                        self.selected = t as i32;
                    }
                }
            }
            None => {}
        }
    }

    /// Spot 0x54 pressed while `CanModify`: the row picks the pod and opens its tech list.
    pub fn pod_row_press(&mut self, c: &Ctx) {
        if self.can_modify && self.pod > 0 && self.mode != 0 {
            let items = self.fitting(c, self.pod);
            self.popup = Some(Popup::PodRow { items });
            self.selected = -1;
        }
    }

    /// The 3D −/+ take a press: `SubZoomDes`, `SubZoom2Des` and `AddZoomDes` at 0 and a pod chosen.
    fn buttons_free(&self) -> bool {
        self.sub_zoom == 0.0 && self.pods.sub2 == 0.0 && self.add_zoom == 0.0 && self.pod != 0
    }

    /// One held frame of a −/+ (`Design_Main` exe 0x4b2190, `AktIkon2` kept by `Mouse_Megfogva` while held, also
    /// off the cell): the counter (0xa41be8 +, 0xa41bec −, 0xa41bf0 the cells' −, 0xa41bf4 their +, each reset by a
    /// press of its kind, so one counter here) counts up and acts at 1 and past 7; the 3D buttons are pressed again
    /// every held frame (`DesMelyikGombot` 2 + / 1 −, `DesGombNew`), the cells press none.
    fn count_held(&mut self, c: &Ctx, id: u32) {
        if id == 0x1f || id == 0x20 {
            self.push_button(if id == 0x20 { 1 } else { 2 });
        }
        self.repeat += 1;
        if self.repeat == 1 || self.repeat > 7 {
            self.step_count(c, id);
        }
    }

    /// One `KezdoIdo` step of a held −/+: the count of pod `k` down or up to what it takes (the 3D buttons 0x20 −,
    /// 0x1f + on `DesignAktPod`; the cells on their row).
    fn step_count(&mut self, c: &Ctx, id: u32) {
        let (k, minus) = match id {
            0x1f => (self.pod, false),
            0x20 => (self.pod, true),
            _ => (((id - 0x33) / 2) as usize, (id - 0x33) % 2 == 0),
        };
        if k == 0 || k > 12 {
            return;
        }
        if minus {
            self.scratch[0x5d + k] = self.scratch[0x5d + k].saturating_sub(1);
        } else if (self.scratch[0x5d + k] as i32) < self.scratch_max(c, k) {
            self.scratch[0x5d + k] += 1;
        }
        self.recompute(c);
    }

    /// Each UI tick while a −/+ is held.
    pub fn edit_held(&mut self, c: &Ctx) {
        match self.held {
            Some(0x1f | 0x20) if !self.buttons_free() => {}
            Some(id @ (0x1f | 0x20 | 0x35..=0x52)) => self.count_held(c, id),
            _ => {}
        }
    }

    /// The left button went up (`Mouse_Felenged`): the held popup acts on its row (`dSelected`) and closes.
    pub fn edit_release(&mut self, c: &Ctx) {
        let popup = self.popup.take();
        match popup {
            Some(Popup::Base { .. }) if self.selected > 0 => {
                let b = self.selected as usize;
                // `SetSecondMenu` (its pod light and `SelectedPod` are part 3); `DesignAktPod` stays as it was.
                self.mode = 1;
                self.can_modify = true;
                ig2_sim::spacewar::clear_design_record(&mut self.scratch);
                self.scratch[field::HULL..field::HULL + 4].copy_from_slice(&(b as i32).to_le_bytes());
                self.scratch[field::RACE..field::RACE + 2].copy_from_slice(&(c.race() as u16).to_le_bytes());
                self.recompute(c);
                let t = c.rules.hulls.get(b).map_or(0, |h| h.tech).clamp(0, 192) as usize;
                let n = numbered_name(&c.state.designs[c.en()], &c.texts.map_or_else(Vec::new, |x| crate::hud::tech_name(x, t)));
                set_name(&mut self.scratch, &n);
                self.start_entry(n, None);
            }
            Some(Popup::Delete { .. }) => {
                if self.selected > 0 {
                    self.orders.push(DesignOrder::Sell { design: self.current() as i32, mode: self.selected + 1, holder: 0 });
                }
                self.resort(c.state);
            }
            Some(Popup::ModifyOk { rows, .. }) => {
                let one = rows.len() == 1;
                if self.selected == 2 || (one && self.selected == 1) {
                    let cost = self.refit_cost(c);
                    if (cost as f64) <= c.money() || cost < 1 {
                        self.store(c, false);
                    }
                } else if self.selected == 1 {
                    self.store(c, true);
                }
            }
            Some(Popup::PodRow { items }) => {
                if self.selected != -1 && self.can_modify {
                    let k = self.pod;
                    if self.selected == 0 {
                        self.scratch[0x50 + k] = 0;
                        self.scratch[0x5d + k] = 0;
                    } else if items.contains(&(self.selected as usize)) {
                        // `Design_Main` (exe 0x4b2304) and the flight's `KiszamolErtek` (exe 0x4b4a14): laser 2.0 (0x12)
                        // into a pod of a hull whose tech (`Alapok+0xc`) is 5.
                        let hull = i32_at(&self.scratch, field::HULL);
                        if self.selected == 0x12 && c.rules.hulls.get(hull.max(0) as usize).is_some_and(|h| h.tech == 5) {
                            self.tutorial.push(0xb);
                        }
                        self.scratch[0x50 + k] = self.selected as u8;
                        self.scratch[0x5d + k] = self.scratch_max(c, k).clamp(0, 255) as u8;
                    }
                    self.recompute(c);
                }
            }
            Some(Popup::Base { .. }) | None => {}
        }
        self.selected = -1;
    }

    /// The name input took a key (`DoKeyboard` with `IOMode`, exe 0x4db1a0): the name is written as typed. A
    /// character clears the text first while `IOGombnyomasraTorles` holds, then goes in at the cursor while it is
    /// before `IOMaxLen`; a full text loses its last character to it. Backspace and Delete clear the flagged text;
    /// the cursor keys only drop the flag.
    /// Modern (deviation 544): a stored design's name is not written while it is another listed design's (`designs`).
    pub fn entry_key(&mut self, designs: &[[u8; 0x84]], k: EntryKey) -> Option<(usize, Vec<u8>)> {
        self.entry.as_mut()?.key(k);
        self.entry_written(designs)
    }

    /// The input's text written: into the scratch, or the stored design's to rename (`None` while the modern
    /// screen finds it taken).
    pub fn entry_written(&mut self, designs: &[[u8; 0x84]]) -> Option<(usize, Vec<u8>)> {
        let except = e_except(self.mode, self.current());
        let modern = self.modern;
        let e = self.entry.as_mut()?;
        e.taken = modern && name_taken(designs, &e.text, e.stored.or(except));
        let (text, stored, taken) = (e.text.clone(), e.stored, e.taken);
        match stored {
            None => {
                set_name(&mut self.scratch, &text);
                None
            }
            Some(_) if taken => None,
            Some(d) => Some((d, text)),
        }
    }

    /// Spot 0x56: the name input on the shown design (`IOString` = the stored record while viewing).
    pub fn name_press(&mut self, c: &Ctx) {
        if self.mode != 0 {
            let n = name(&self.scratch).to_vec();
            self.start_entry(n, None);
        } else if let Some(r) = c.stored(self.current()) {
            let n = name(r).to_vec();
            self.start_entry(n, Some(self.current()));
        }
    }

    /// `DesignKeyboardHandler`'s 'r' and Enter (viewing, a design whose hull and itself aren't obsolete).
    pub fn edit_key(&mut self, c: &Ctx, redesign: bool) {
        if self.mode != 0 || self.count() == 0 || !self.spot_state(c.state, c.techs, c.rules, 2) {
            return;
        }
        // Modern (deviation 544): `r` edits in place like Enter; only New makes a design.
        if redesign && !self.modern {
            self.redesign(c);
        } else {
            self.modify(c);
        }
    }

    /// `DesignKeyboardEscPressed` (0x509040 / exe 0x4b17a0): the input ends; while editing the tech models fold,
    /// the edit is cancelled and the menus close. True = it was the screen's (the viewing mode's Esc leaves the screen).
    pub fn escape(&mut self, c: &Ctx) -> bool {
        let had = self.entry.take().is_some();
        if self.mode != 0 {
            self.pods_escape();
            self.popup = None;
            self.cancel(c);
            return true;
        }
        had
    }

    /// Popups' frames (`FadeKerettelKerekit(.., 0, 10, 0, 0x3c, 0, 5, 0, 0x1e, ..)`) and their rows
    /// (`DesignGfx2D_2`: colour 2 on `dSelected`, else 1).
    pub fn draw_popups(&self, f: &mut Frame, d: &Draw2d, rules: &ig2_rules::Rules) {
        let Some(p) = &self.popup else { return };
        let col = |k: usize| d.palette.get(k).copied().unwrap_or([1.0; 3]);
        let frame = |f: &mut Frame, r: [i32; 4]| {
            crate::kit::fader::fader(f, d.white, &d.v, r.map(|x| x as f32), [0.0, 10.0, 0.0], 60.0, [0.0, 5.0, 0.0], 30.0);
        };
        let item = |f: &mut Frame, s: &[u8], x: i32, y: i32, len: usize, size: usize, on: bool| {
            d.font.text(f, &d.v, s, x as f32, y as f32, len, size, Align::Left, col(if on { 2 } else { 1 }), None);
        };
        match p {
            Popup::Base { x, y, items } => {
                frame(f, [x - 6, y - 2, 0x82, items.len() as i32 * 13 + 4]);
                for (n, &b) in items.iter().enumerate() {
                    let t = rules.hulls.get(b).map_or(0, |h| h.tech).clamp(0, 192) as usize;
                    item(f, &crate::hud::tech_name(d.texts, t), *x, y + 3 + 13 * n as i32, 16, 2, self.selected == b as i32);
                }
            }
            Popup::Delete { x, y, text } => {
                frame(f, [x - 6, y - 2, 6 * text.len() as i32 + 10, 0x11]);
                item(f, text, *x, y + 3, 40, 2, self.selected == 1);
            }
            Popup::ModifyOk { x, y, m, rows } => {
                frame(f, [x - 6, y - 2, 8 * m + 10, rows.len() as i32 * 15 + 4]);
                for (i, r) in rows.iter().enumerate() {
                    let i = i as i32 + 1;
                    item(f, r, *x, y - 12 + 15 * i, r.len(), 3, self.selected == i);
                }
            }
            Popup::PodRow { items } => {
                let top = POD[1] as i32 + self.pod as i32 * 15;
                frame(f, [POD_MODE2_X - 6, top, 0x82, items.len() as i32 * 13 + 4]);
                for (n, &t) in items.iter().enumerate() {
                    item(f, &crate::hud::tech_name(d.texts, t), POD_MODE2_X, top + 5 + 13 * n as i32, 16, 2, self.selected == t as i32);
                }
            }
        }
    }
}

/// `TervEqual(EN, AktTerv, −1)` (exe 0x542260 → `TervEqual2` 0x5421e0): the same class, owner race, hull, hull tech
/// and slot count, and the same tech and count in every slot (the name and the price aside).
/// The design the scratch replaces when stored (`ModifyPlan`'s mode 3), not a clash with its own name.
fn e_except(mode: u8, current: usize) -> Option<usize> {
    (mode == 3).then_some(current)
}

fn design_equal(a: &[u8; 0x84], b: &[u8; 0x84]) -> bool {
    let n = i32_at(a, 0x4c).clamp(0, 12) as usize;
    i16_at(a, 0x16) == i16_at(b, 0x16)
        && i16_at(a, 0x40) == i16_at(b, 0x40)
        && [0x44, 0x48, 0x4c].iter().all(|&o| i32_at(a, o) == i32_at(b, o))
        && (1..=n).all(|i| a[0x50 + i] == b[0x50 + i] && a[0x5d + i] == b[0x5d + i])
}

/// `TervClearEmpty(EN, −1)` (exe 0x541c60): a slot with no units loses its tech.
fn clear_empty(r: &mut [u8; 0x84]) {
    for i in 1..=12 {
        if r[0x5d + i] == 0 {
            r[0x50 + i] = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_number_past_the_designs_with_the_same_stem() {
        let mut t = vec![[0u8; 0x84]; 3];
        set_name(&mut t[1], b"Cruiser2");
        set_name(&mut t[2], b"Other");
        assert_eq!(numbered_name(&t, b"Cruiser"), b"Cruiser3");
        assert_eq!(numbered_name(&t, b"Fighter"), b"Fighter");
        assert_eq!(numbered_name(&t, b"Fighter4"), b"Fighter5");
    }

    #[test]
    fn modify_bumps_a_v_number() {
        assert_eq!(bumped_name(b"Hawk v2"), b"Hawk v3");
        assert_eq!(bumped_name(b"HawkV9"), b"Hawkv10");
        assert_eq!(bumped_name(b"Hawk2"), b"Hawk2");
        assert_eq!(bumped_name(b"v3"), b"v3");
        assert_eq!(bumped_name(b"Hawk v0"), b"Hawk v0");
    }

    #[test]
    fn a_name_is_taken_by_another_listed_live_design() {
        let mut t = vec![[0u8; 0x84]; 4];
        for (i, n) in [(1, &b"Hawk"[..]), (2, b"Romb"), (3, b"Gone")] {
            set_name(&mut t[i], n);
            t[i][field::LISTED] = 1;
        }
        t[3][field::DELETED..field::DELETED + 2].copy_from_slice(&(-1i16).to_le_bytes());
        assert!(name_taken(&t, b"Hawk", None));
        assert!(!name_taken(&t, b"Hawk", Some(1)), "its own name");
        assert!(!name_taken(&t, b"Gone", None), "deleted");
        assert!(!name_taken(&t, b"Haw", None));
        t[2][field::LISTED] = 0;
        assert!(!name_taken(&t, b"Romb", None), "out of the list (an upgraded design's old record)");
    }

    /// quick-1.sav (skips without the install and save): the modern Redesign (spot 3) stores over the chosen design,
    /// a name another design has keeps the edit open, and a typed stored name equal to another's isn't written.
    #[test]
    fn the_modern_redesign_saves_over_the_design_under_a_unique_name() {
        let Some(Ok(install)) = ig2_formats::Install::from_env(ig2_formats::text::Lang::En) else { return };
        let Some(dir) = std::env::var_os("IG2_SAVE_DIR") else { return };
        let Ok(bytes) = std::fs::read(std::path::Path::new(&dir).join("quick-1.sav")) else { return };
        let save = ig2_formats::save::SaveGame::parse(&bytes).unwrap();
        let (rules, defaults) = crate::rules::load(&install).unwrap();
        let volatile = crate::rules::scenario_globals(&install).unwrap();
        let tables = ig2_rules::Rules::from_install(&install).unwrap();
        let mut w = crate::world::World::load(&save, &rules, &defaults, &volatile);
        let en = w.game.state.mem.i32(va::EN).clamp(0, 18) as usize;
        let listed = |s: &SaveState| s.designs[en].iter().skip(1).filter(|r| i16_at(&r[..], field::DELETED) >= 0 && r[field::LISTED] & 1 != 0).count();
        let before = listed(&w.game.state);
        let order = {
            let techs = w.game.state.tech();
            let c = Ctx { install: &install, state: &w.game.state, techs: &techs, rules: &tables, sim: &rules.ai, debug: false, texts: None };
            let mut s = Design::open(&w.game.state, false);
            s.modern = true;
            assert!(s.count() >= 2, "two designs to clash");
            s.pointer = (1..=s.count()).find(|&m| { s.pointer = m; s.spot_state(c.state, c.techs, c.rules, 3) }).expect("an editable design");
            let d = s.current();
            let other = (1..=s.count()).map(|k| s.order[k]).find(|&k| k != d).unwrap();
            let other_name = name(c.stored(other).unwrap()).to_vec();
            // `r` edits in place like Enter.
            s.edit_key(&c, true);
            assert_eq!(s.mode, 3);
            set_name(&mut s.scratch, &other_name);
            s.store(&c, false);
            assert!(s.orders.is_empty() && s.mode == 3 && s.entry.as_ref().is_some_and(|e| e.taken), "refused");
            set_name(&mut s.scratch, b"Unique Name");
            s.store(&c, false);
            assert_eq!(s.mode, 0);
            // A stored design's name typed into another's isn't written.
            s.start_entry(Vec::new(), Some(d));
            let mut last = None;
            for &ch in &other_name {
                last = s.entry_key(&c.state.designs[en], EntryKey::Char(ch));
            }
            assert_eq!(last, None);
            assert!(s.entry.as_ref().is_some_and(|e| e.taken));
            (s.orders.pop().unwrap(), d)
        };
        let (o, d) = order;
        assert!(matches!(o, DesignOrder::Store { mode: 3, design, .. } if design as usize == d), "{o:?}");
        w.game.design_order(en as u8, o);
        assert_eq!(listed(&w.game.state), before, "no new design");
        assert_eq!(name(&w.game.state.designs[en][d]), b"Unique Name");
    }
}
