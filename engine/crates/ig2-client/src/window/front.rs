//! The main menu and the screens before a game (new game, multiplayer rooms, mods): their frame, acts and keys.

use super::*;

impl App {
    /// A frame of the main menu: its UI ticks due (10 ms each), the frame (`Mainscreen_Update3D`), the hover.
    pub(super) fn front_frame(&mut self) {
        self.options_tick();
        let ov = self.frame_overlay();
        let now = self.now_ms();
        let (Some(fr), true) = (&mut self.front, self.gpu.is_some()) else { return };
        let mut due = 0;
        let mut outs = Vec::new();
        let mut acts = Vec::new();
        while now >= fr.ui_ms + 10 {
            fr.ui_ms += 10;
            fr.s.tick();
            acts.extend(fr.s.due());
            if let Some(mp) = &mut fr.mp {
                outs.extend(mp.tick(&mut fr.net));
            }
            if let Some((_, t)) = &mut fr.page {
                t.tick();
            }
            due += 1;
        }
        for o in outs {
            self.front_mp_out(o);
        }
        for a in acts {
            self.front_act(a);
        }
        // Ours (ADR 0084): the page is out: what it was left for.
        if let Some(then) = self.front.as_mut().filter(|f| f.page.as_ref().is_some_and(|(_, t)| t.closed())).and_then(|f| f.then.take()) {
            then(self);
        }
        let (Some(fr), Some(g)) = (&mut self.front, &mut self.gpu) else { return };
        for _ in 0..due {
            self.audio.tick();
        }
        self.audio.frame(human_race(&self.world.game));
        fr.s.frame();
        // The main menu (`AktKep` 15) steps the row frame's globals too; the scenario list's frame carries them.
        let list = fr.s.scenario.as_mut().map(|sc| &mut sc.frame);
        carry_row_frame(&mut self.dk, &mut self.dk_owner, if list.is_some() { 6 } else { 0 }, list, due);
        fr.s.hover(fr.at);
        if let Some(st) = &mut fr.stats {
            st.hover(fr.at);
        }
        if let Some(rl) = &mut fr.replays {
            rl.hover(fr.at);
        }
        if let Some(st) = fr.s.take_started() {
            self.front_start(st);
            return;
        }
        let (bw, bh) = g.band();
        let size = [bw as f32, bh as f32];
        let scene = fr.scene.get_or_insert_with(|| crate::mainscr_scene::MainScene::load(&mut g.renderer, &self.install));
        let mut frame = crate::render::Frame::new([0.0, 0.0, 0.0, 1.0]);
        fr.s.race_boxes = scene.draw(&mut frame, &mut g.renderer, &self.install, &fr.s, &crate::font::Virtual::new(size));
        // Ours (ADR 0059): the panel stays out of reach under History and Replays.
        fr.s.covered = self.options.is_some() || (fr.mods.is_some() || fr.custom.is_some()) || (fr.s.flow && (fr.stats.is_some() || fr.replays.is_some()));
        if let Some(h) = &self.hud {
            let now = self.start.elapsed().as_secs_f64() * 1000.0;
            draw_front_2d(fr, h, &mut g.renderer, &self.install, &mut frame, size, now, self.display.statistics);
        }
        if let (Some(o), Some(h)) = (&mut self.options, &self.hud) {
            draw_options(o, h, &mut frame, size, self.start.elapsed().as_secs_f64() * 1000.0);
        }
        // Ours (ADR 0062): the modern Options screen, the multiplayer pages (ADR 0064) and the modern menu's pages (ADR
        // 0078) are egui pages, over the 2D and under the pointer.
        let mut top = None;
        let mut mp_outs = Vec::new();
        let mut mods_acts = Vec::new();
        let mut custom_act = None;
        let mut main_pick = None;
        let mut ng_act = None;
        let mut name_pick = None;
        let mut replay_act = None;
        let mut stats_close = false;
        let mut scenario_act = None;
        let mut updated = false;
        let theme = |h: &crate::ui::Hud| page_theme(h, size);
        if let (Some(o), Some(h)) = (self.options.as_mut().filter(|o| o.s.modern.is_some()), &self.hud) {
            let audio = &mut self.audio;
            let theme = theme(h);
            let t = page_in(&mut fr.page, Page::Options, o.s.leaving());
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| {
                // Load only: no save to hand back.
                let _ = o.s.modern_page(ctx, &h.texts, &theme, &mut |id| audio.play(id));
            });
            top = Some(pointer_over(&ov, h, size));
        } else if let (Some(mods), Some(h)) = (fr.mods.as_mut(), &self.hud) {
            // Ours (ADR 0068): the mod manager.
            let theme = theme(h);
            let t = page_in(&mut fr.page, Page::Mods, false);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| mods_acts = mods.show(ctx, &theme));
            top = Some(pointer_over(&ov, h, size));
        } else if let (Some(c), Some(h)) = (fr.custom.as_mut(), &self.hud) {
            // Ours (ADR 0085): the Custom game page.
            let theme = theme(h);
            let t = page_in(&mut fr.page, Page::Custom, false);
            let (install, pics, rules) = (&self.install, &mut fr.sc_pics, self.rules);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| {
                custom_act = c.show(ctx, &h.texts, |ctx, r| pics.head(ctx, install, r as i32), |cfg| crate::custom_game::Preview::generate(install, cfg, rules));
            });
            top = Some(pointer_over(&ov, h, size));
        } else if let (Some(st), true, Some(h)) = (fr.stats.as_mut(), fr.s.modern, &self.hud) {
            // Ours (ADR 0078): the modern end-of-game page over the scene.
            let theme = theme(h);
            let heads = fr.stats_heads.get_or_insert_with(|| crate::stats_screen::modern::load_heads(&g.gui.ctx, &self.install));
            let t = page_in(&mut fr.page, Page::Stats, false);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| stats_close = st.modern(ctx, &h.texts, &h.palette, heads, 1.0));
            top = Some(pointer_over(&ov, h, size));
        } else if let (Some(rl), true, Some(h)) = (fr.replays.as_mut(), fr.s.modern, &self.hud) {
            // Ours (ADR 0078): the modern replays page over the scene.
            let theme = theme(h);
            let t = page_in(&mut fr.page, Page::Replays, false);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| replay_act = rl.modern(ctx, &h.texts));
            top = Some(pointer_over(&ov, h, size));
        } else if let (true, Some(h), Some(a)) = (fr.s.scenarios_page_up() && fr.mp.is_none() && fr.mods.is_none() && fr.custom.is_none(), &self.hud, &fr.scenarios) {
            // Ours (ADR 0078): the modern scenarios page over the scene.
            let theme = theme(h);
            let t = page_in(&mut fr.page, Page::Scenarios, false);
            let (install, pics) = (&self.install, &mut fr.sc_pics);
            if let Some(sc) = fr.s.scenario.as_mut() {
                run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| scenario_act = crate::scenarios_modern::page(ctx, &h.texts, install, sc, &a.tables, pics));
            }
            top = Some(pointer_over(&ov, h, size));
        } else if let (Some(n), true, Some(h)) = (fr.s.name.as_ref(), fr.s.name_page_up() && fr.mp.is_none(), &self.hud) {
            // Ours (ADR 0078): the modern name prompt over the scene.
            let theme = theme(h);
            let gt = fr.s.gt.min(1.0);
            let t = page_in(&mut fr.page, Page::Name, false);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| name_pick = crate::mainscr_modern::name_page(ctx, &h.texts, n, gt));
            top = Some(pointer_over(&ov, h, size));
        } else if let (true, Some(h)) = (fr.s.new_game_up() && fr.mp.is_none(), &self.hud) {
            // Ours (ADR 0078): the modern new game page over the scene.
            let theme = theme(h);
            let heads = fr.ng_heads.get_or_insert_with(|| crate::newgame_modern::load_heads(&g.gui.ctx, &self.install));
            let (st, blurbs, gt) = (&mut fr.ng, &fr.s.blurbs, fr.s.gt.min(1.0));
            let t = page_in(&mut fr.page, Page::NewGame, false);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| ng_act = crate::newgame_modern::page(ctx, &h.texts, st, blurbs, heads, gt));
            top = Some(pointer_over(&ov, h, size));
        } else if let (true, Some(p), Some(h)) = (fr.s.modern && fr.mp.is_none(), fr.s.panel(), &self.hud) {
            // Ours (ADR 0078): the modern main menu over the scene.
            let theme = theme(h);
            let (history, can, line, gt) = (fr.s.history, fr.s.can_continue, fr.s.continue_line.clone(), fr.s.gt.min(1.0));
            let t = page_in(&mut fr.page, Page::Main(p), false);
            let update = &mut self.update;
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| {
                main_pick = crate::mainscr_modern::page(ctx, &h.texts, p, history, can, line.as_ref(), gt);
                // Ours (ADR 0087): a newer release's notice, on the main panel only.
                updated = p == crate::menu_flow::Panel::Main && update.notice(ctx, &h.texts, gt);
            });
            top = Some(pointer_over(&ov, h, size));
        } else if let (Some(mp), Some(h)) = (fr.mp.as_mut(), &self.hud) {
            let theme = theme(h);
            mp.load_heads(&g.gui.ctx, &self.install);
            let mut acts = Vec::new();
            let t = page_in(&mut fr.page, Page::Mp, false);
            run_page(&mut g.gui, t, (bw, bh), &crate::gui::style(&theme), |ctx| acts = mp.page(ctx, &h.texts, &h.palette, &theme, fr.s.flow));
            mp_outs = mp.apply(acts, &mut fr.net);
            top = Some(pointer_over(&ov, h, size));
        } else if let Some(h) = &self.hud {
            ov.draw(&mut frame, h, size);
        }
        // No page up: the next one opens (one on its way out runs its course first).
        if top.is_none() && fr.then.is_none() {
            fr.page = None;
        }
        if let Err(e) = g.present(frame, top, now as f32 / 1000.0) {
            self.surface_failed(e);
            return;
        }
        for o in mp_outs {
            self.front_mp_out(o);
        }
        // Ours (ADR 0087): the update is in place: the game starts again as the new version.
        if updated {
            self.mods_act(crate::mods_page::Act::Restart);
        }
        for a in mods_acts {
            self.mods_act(a);
        }
        if let Some(a) = custom_act {
            self.custom_act(a);
        }
        if stats_close {
            self.audio.play(crate::audio::CLICK);
            self.after_page(|app| {
                if let Some(f) = &mut app.front {
                    f.stats = None;
                }
            });
        }
        if let Some(a) = scenario_act {
            self.audio.play(crate::audio::CLICK);
            if a != crate::scenarios_modern::Act::Click {
                self.after_page(move |app| {
                    if let Some(f) = &mut app.front {
                        crate::scenarios_modern::finish(&mut f.s, a);
                    }
                });
            }
        }
        match replay_act {
            Some(crate::replay_viewer::ListAct::Close) => {
                self.audio.play(crate::audio::CLICK);
                self.after_page(|app| {
                    if let Some(f) = &mut app.front {
                        f.replays = None;
                    }
                });
            }
            Some(crate::replay_viewer::ListAct::Open(path)) => {
                self.audio.play(crate::audio::CLICK);
                self.watch_replay(&path);
            }
            None => {}
        }
        if let Some(p) = name_pick {
            self.audio.play(crate::audio::CLICK);
            self.after_page(move |app| {
                let Some(f) = &mut app.front else { return };
                match p {
                    crate::mainscr_modern::NamePick::Accept => {
                        if let Some(a) = f.s.name_key(crate::options::EntryKey::Enter) {
                            app.front_act(a);
                        }
                    }
                    crate::mainscr_modern::NamePick::Back => f.s.escape(),
                }
            });
        }
        if let Some(a) = ng_act {
            use crate::newgame_modern::Act;
            self.audio.play(crate::audio::CLICK);
            if a != Act::Picked {
                self.after_page(move |app| {
                    let Some(f) = &mut app.front else { return };
                    match a {
                        Act::Back => f.s.close_race(),
                        Act::Picked => {}
                        Act::Start { race, level } => f.s.start_campaign(race, level),
                        Act::Scenarios => {
                            f.s.close_race();
                            if let Some(a) = f.s.act_item(crate::menu_flow::Item::Scenarios) {
                                app.front_act(a);
                            }
                        }
                    }
                });
            }
        }
        // The click at once, the pick once the panel is out.
        match main_pick {
            Some(crate::mainscr_modern::Pick::Item(i)) => {
                self.audio.play(crate::audio::CLICK);
                self.after_page(move |app| {
                    if let Some(a) = app.front.as_mut().and_then(|f| f.s.act_item(i)).filter(|&a| a != crate::mainscr::Act::Click) {
                        app.front_act(a);
                    }
                });
            }
            Some(crate::mainscr_modern::Pick::Back) => {
                self.audio.play(crate::audio::CLICK);
                self.after_page(|app| {
                    if let Some(f) = &mut app.front {
                        f.s.escape();
                    }
                });
            }
            None => {}
        }
    }

    /// Ours (ADR 0084): `then` once the page up has closed (at once without one); a page already on its way out takes
    /// no other act.
    pub(super) fn after_page(&mut self, then: impl FnOnce(&mut App) + 'static) {
        let Some(f) = &mut self.front else { return };
        match &mut f.page {
            Some((_, t)) if t.closing() => {}
            Some((_, t)) => {
                t.close();
                f.then = Some(Box::new(then));
            }
            None => then(self),
        }
    }

    /// The mod manager's request (ADR 0068 §5).
    pub(super) fn mods_act(&mut self, a: crate::mods_page::Act) {
        use crate::mods_page::Act;
        let Some(f) = &mut self.front else { return };
        match a {
            Act::Back => self.after_page(|app| {
                if let Some(f) = &mut app.front {
                    f.mods = None;
                }
            }),
            Act::Restart => match crate::mods_page::restart() {
                Ok(()) => f.quit = true,
                Err(e) => eprintln!("ig2-client: restart: {e}"),
            },
            Act::Swap => {
                if let Err(e) = self.swap_mods() {
                    eprintln!("ig2-client: mod swap: {e}");
                    crate::mods_page::set_failed(Some(&e));
                }
            }
            Act::Click => {}
            Act::Reload => {
                if let Some(old) = f.mods.take() {
                    f.mods = Some(crate::mods_page::ModsPage::reopen(&self.install, old));
                }
                return;
            }
        }
        self.audio.play(crate::audio::CLICK);
    }

    /// Ours (ADR 0068 §5, 2026-11 amendment): the enabled mods load in place: the install, rules, tables, world, audio
    /// and every loaded picture start again as the game's start builds them, on the same window and device; the main
    /// menu stays where it was with the Mods page up. A start that fails leaves the running game as it was.
    pub(super) fn swap_mods(&mut self) -> Result<(), String> {
        let o = self.opts.clone().ok_or("no start arguments")?;
        let o = crate::Options { main_menu: true, watch: None, tutorial: None, multiplayer: false, new_campaign: None, mp_join: None, ..o };
        // shortcut: each swap leaks the old rules and tables (`World` borrows them for 'static); a few MB a swap.
        let mut new = super::build(&o, true)?;
        std::mem::swap(&mut new.update, &mut self.update);
        if let Some(g) = self.gpu.take() {
            let Gpu { window, surface, adapter, renderer, .. } = g;
            let (device, queue) = (renderer.device.clone(), renderer.queue.clone());
            drop(renderer);
            new.finish_gpu(GpuParts { window, surface, adapter, device, queue })?;
        }
        // The menu as it was; the pages' pictures belonged to the old page layer, the Mods page reads the new mods.
        if let (Some(old), Some(f)) = (self.front.take(), &mut new.front) {
            let browse = old.mods.map(|m| crate::mods_page::ModsPage::reopen(&new.install, m));
            (f.s, f.ng, f.page, f.at, f.mods) = (old.s, old.ng, old.page, old.at, browse);
        }
        *self = new;
        crate::mods_page::clear_stale();
        Ok(())
    }

    /// Ours (ADR 0085): the Custom game page's request; Start remembers the settings (as the quick game's) and leaves
    /// the menu for the game.
    pub(super) fn custom_act(&mut self, a: crate::custom_game::Act) {
        use crate::custom_game::Act;
        self.audio.play(crate::audio::CLICK);
        match a {
            Act::Click => {}
            Act::Back => self.after_page(|app| {
                if let Some(f) = &mut app.front {
                    f.custom = None;
                }
            }),
            Act::Start => {
                let Some(c) = self.front.as_ref().and_then(|f| f.custom.as_ref()) else { return };
                let v = c.s.to_setting();
                let custom = c.s.custom(c.kind, |n| self.install.lang().encoding().encode(n).0.into_owned());
                self.settings.set(crate::custom_game::KEY, &v);
                if let Err(e) = ig2_formats::options::Options::store_own(&[(crate::custom_game::KEY, &v)]) {
                    eprintln!("ig2-client: settings: {e}");
                }
                self.after_page(move |app| {
                    if let Some(f) = &mut app.front {
                        f.custom = None;
                        f.s.start_custom(custom);
                    }
                });
            }
        }
    }

    /// A ring's request (`crate::mainscr::Act`): load game starts the game from the save (the Options screen's load
    /// slots aren't ported yet), quit leaves; the rest wait for their screens.
    pub(super) fn front_act(&mut self, a: crate::mainscr::Act) {
        use crate::mainscr::Act;
        match a {
            Act::Quit => {
                if let Some(f) = &mut self.front {
                    f.quit = true;
                }
            }
            // `OptionsCsakLoadLehet = 1; AktKep = 0xd`: Options in load-only mode over the main menu's scene.
            Act::LoadGame => self.open_options(true),
            // Ours (ADR 0031): the same screen's settings without the slot list, Load and Save, drawn and driven as the
            // modern main-menu screen (ADR 0053) with the multiplayer name.
            Act::Settings => {
                self.open_options(true);
                let name = self.front.as_ref().map(|f| f.s.player.clone()).unwrap_or_default();
                if let Some(o) = &mut self.options {
                    o.s.settings_only = true;
                    o.s.slots = vec![None; crate::options::SLOTS + 1];
                    o.s.modern = Some(crate::options::modern::Modern::new(&o.s, name, self.bindings.clone()));
                }
            }
            // `Mainscreen_Update3D` exe 0x50147d: `OpenBink("misc/credits.bik", 1, 0, 0, force)`, blocking.
            Act::Credits => self.queue_videos(["misc/credits.bik".to_string()], true, AfterVideo::Resume),
            Act::Click => self.audio.play(crate::audio::CLICK),
            Act::OpenScenarios | Act::Campaign | Act::QuickGame => {
                let Some(f) = &mut self.front else { return };
                let owned;
                let texts = match self.hud.as_ref() {
                    Some(h) => &h.texts,
                    None => {
                        owned = crate::ui::UiTexts::load(&self.install);
                        &owned
                    }
                };
                crate::mainscr_scene::prepare(&mut f.s, a, &mut f.scenarios, &self.install, texts);
            }
            // `MainScr_IPEntered`: `SaveGlobalRegistrySettings` (the name into the settings file).
            Act::NameEntered => {
                if let Some(f) = &self.front {
                    let name = String::from_utf8_lossy(&f.s.player).into_owned();
                    self.settings.set("MultiplayerNev", &name);
                    crate::display::update_own_settings(|own| own.set("MultiplayerNev", &name));
                }
            }
            // `MainScr_Main` 0x23 / 0x22: the server path and the remaster's matchmaking; ours: our MP screens
            // (ADR 0014 §4; "inet" is the same screen without matchmaking).
            Act::MultiServer | Act::MultiMatchmaking => {
                let rules = self.install.read_raw("ig2.exe").map(|exe| ig2_net::session::rules_fingerprint(&exe)).unwrap_or_default();
                let mods = crate::mods_fingerprint(&self.install);
                let rules = ig2_net::session::modded_fingerprint(rules, mods);
                let Some(f) = &mut self.front else { return };
                let name = String::from_utf8_lossy(&f.s.player).into_owned();
                let story = ig2_formats::config::Config::read(self.install.root()).int("mpstory");
                let races = crate::rules::added_names(&self.install).0.iter().map(|a| a.race as u8).collect();
                let mod_list = crate::room_mods::list(self.install.mods());
                f.mp = Some(crate::mp_lobby::MpScreen::open(a == Act::MultiMatchmaking, &name, rules).with_mods(mods).with_mod_list(mod_list).with_races(races).with_story(story));
            }
            Act::Tutorial(_) => {}
            // Ours (ADR 0085): the Custom game page with the scenario list's tables and the skirmish entry's kind.
            Act::CustomGame => {
                let Some(f) = &mut self.front else { return };
                let owned;
                let texts = match self.hud.as_ref() {
                    Some(h) => &h.texts,
                    None => {
                        owned = crate::ui::UiTexts::load(&self.install);
                        &owned
                    }
                };
                let a = f.scenarios.get_or_insert_with(|| crate::mainscr_scenario::Assets::load(&self.install, texts));
                let kind = a.entries.iter().map(|e| e.kind).find(|&k| k > 0).unwrap_or(1);
                f.custom = Some(crate::custom_game::CustomPage::open(&a.tables, kind, crate::new_game::wall_ticks(), &self.install));
            }
            // Ours (ADR 0059): the newest save that reads, as the Load screen's Load.
            Act::Continue => {
                let saves = crate::options::slot_dir().map(|d| crate::menu_flow::saves_newest_first(&d)).unwrap_or_default();
                let _ = saves.iter().any(|p| self.load_file(p));
            }
            Act::History => self.open_history(),
            Act::Replays => self.open_replays(),
            Act::Mods => {
                if let Some(f) = &mut self.front {
                    f.mods = Some(crate::mods_page::ModsPage::open(&self.install));
                }
                self.audio.play(crate::audio::CLICK);
            }
            // Ours (ADR 0050): `AddHighscore` (`LoadHighscores`, the entry slotted in, `SaveHighscores`) into our
            // settings file (`options.dat` stays untouched), and the list's tables reloaded.
            Act::HighScore => {
                let Some(h) = self.front.as_mut().and_then(|f| f.s.scored.take()) else { return };
                let defaults = crate::mainscr_scenario::default_scores(&self.install);
                let mut reg = ig2_formats::options::Options::load();
                let mut t = ig2_formats::highscore::Table::load(&reg, &h.registry, &defaults);
                t.add(&ig2_formats::text::decode(&h.entry.text, self.install.lang()), h.score);
                t.save(&mut reg, &h.registry);
                let pairs: Vec<(String, String)> = reg.pairs.iter().filter(|(k, _)| k.starts_with(&format!("{}_", h.registry))).cloned().collect();
                let pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                if let Err(e) = ig2_formats::options::Options::store_own(&pairs) {
                    eprintln!("ig2-client: high scores: {e}");
                }
                let Some(f) = &mut self.front else { return };
                let texts = crate::ui::UiTexts::load(&self.install);
                let scores = crate::mainscr_scenario::high_scores(&reg, &defaults, &h.registry, &texts);
                let lists = f.scenarios.iter_mut().map(|a| &mut a.entries).chain(f.s.scenario.iter_mut().map(|sc| &mut sc.entries));
                for e in lists.flatten().filter(|e| e.registry.eq_ignore_ascii_case(&h.registry)) {
                    e.scores = scores.clone();
                }
            }
        }
    }

    /// What our MP screens ask (ADR 0014): the click, leaving them, or the room's start: the game built here
    /// (`mp_lobby::launch`), then the menu's exit animation into the starmap.
    pub(super) fn front_mp_out(&mut self, o: crate::mp_lobby::Out) {
        use crate::mp_lobby::Out;
        match o {
            Out::Click => self.audio.play(crate::audio::CLICK),
            Out::Copy(s) => {
                crate::text_edit::clipboard_set(s);
                self.audio.play(crate::audio::CLICK);
            }
            Out::Close => self.after_page(|app| {
                if let Some(f) = &mut app.front {
                    f.mp = None;
                    f.s.close_mp();
                }
            }),
            // Ours (ADR 0086 §3): the room's mods are in: the game again, joining the room.
            Out::Restart(target) => match crate::room_mods::restart_into(&target) {
                Ok(()) => {
                    if let Some(f) = &mut self.front {
                        f.quit = true;
                    }
                }
                Err(e) => {
                    eprintln!("ig2-client: restart: {e}");
                    if let Some(rm) = self.front.as_mut().and_then(|f| f.mp.as_mut()).and_then(|mp| mp.room_mods.as_mut()) {
                        rm.error = Some(e);
                    }
                }
            },
            Out::Mods => {
                self.after_page(|app| {
                    if let Some(f) = &mut app.front {
                        f.mp = None;
                        f.s.close_mp();
                    }
                    app.front_act(crate::mainscr::Act::Mods);
                });
            }
            Out::Start(b) => {
                let rules = self.rules;
                let ticks = crate::new_game::wall_ticks();
                let built = crate::new_game::StartTexts::read(&self.install).and_then(|t| t.with(&self.install, |data| crate::mp_lobby::launch(b, data, rules, ticks, Box::new(crate::mp_lobby::ClientNet::default())))).and_then(|r| r);
                let Some(f) = &mut self.front else { return };
                match built {
                    Ok(s) => {
                        f.session = Some(s);
                        f.mp = None;
                        f.s.start_mp();
                    }
                    Err(e) => {
                        eprintln!("ig2-client: multiplayer start: {e}");
                        if let Some(mp) = &mut f.mp {
                            mp.line = e.into_bytes();
                        }
                    }
                }
            }
        }
    }

    /// `MainScr_Kilep` step 3 (spec §2.2): the game the menu was left for, built from the install; the starmap
    /// follows (a campaign after its intro).
    pub(super) fn front_start(&mut self, st: crate::mainscr::Start) {
        use crate::mainscr::Start;
        if let Start::Multiplayer = st {
            match self.front.as_mut().and_then(|f| f.session.take()) {
                Some(s) => self.start_world(World::new_mp(s, self.rules)),
                None => {
                    let scene = self.front.take().and_then(|f| f.scene);
                    self.front = Some(Front::new(scene, self.now_ms(), &self.settings));
                }
            }
            return;
        }
        let seed = crate::new_game::wall_ticks();
        let rules = self.rules;
        let game = match &st {
            Start::Campaign { race, level } => {
                // `Nehezseg` by the ring: easy 1, normal (index 2) 2, hard (index 1) 4.
                let difficulty = [1, 4, 2][(*level as usize).min(2)];
                // `InitStory` (exe 0x5c2940): the config's `storyline` and `storymap` (0 = not set).
                let config = ig2_formats::config::Config::read(self.install.root());
                let (storyline, storymap) = (config.int("storyline"), config.int("storymap"));
                let cfg = ig2_sim::game::new_game::NewCampaign { campaign: *race as i32 + 1, difficulty, seed, ticks: seed, storyline, storymap, last_storyline: self.settings.int(&format!("Fable_{}", *race as i32 + 1)) };
                crate::new_game::campaign(&self.install, &cfg, rules)
            }
            Start::Scenario { file, .. } => crate::new_game::scenario(&self.install, file, seed, rules),
            Start::Tutorial(n) => crate::new_game::tutorial(&self.install, *n, seed, rules),
            Start::Multiplayer => unreachable!("handled above"),
            // Ours (ADR 0085): the Custom game page's galaxy.
            Start::Custom(c) => crate::new_game::custom(&self.install, c, rules),
            Start::Skirmish { settings: k, kind } => {
                // Ours (ADR 0039): the quick game's next settings.
                self.settings.set(crate::mainscr_scenario::QUICK_GAME, &k.to_setting());
                if let Err(e) = ig2_formats::options::Options::store_own(&[(crate::mainscr_scenario::QUICK_GAME, &k.to_setting())]) {
                    eprintln!("ig2-client: settings: {e}");
                }
                match self.front.as_ref().and_then(|f| f.scenarios.as_ref()) {
                    Some(a) => crate::new_game::skirmish(&self.install, &k.config(*kind, &a.tables, seed), rules),
                    None => Err("no scenario list".into()),
                }
            }
        };
        match game {
            Ok(g) => {
                let mut w = World::new_game(g);
                // Ours (ADR 0045): the computer empires' ruleset of the new game, from the Options row.
                w.game.enhanced_ai = self.settings.int(crate::display::ENHANCED_AI) == Some(1);
                // Ours (ADR 0052): the campaign story's ruleset, likewise.
                w.game.story_fixes = self.settings.int(crate::display::STORY_FIXES) == Some(1);
                // Ours (ADR 0094): the alliance victory outside a campaign, likewise.
                w.game.alliance_victory = self.settings.int(crate::display::ALLIANCE_VICTORY) == Some(1);
                // `MainScr` 0x4fef1b: `StoreScenarioDescription` after `Betolt_Scenario`.
                w.scenario = matches!(st, Start::Scenario { .. });
                w.ui.scenario = w.scenario;
                // `MainScr_Kilep` 0x4fef45..63: a scenario's start time and registry name (saved; only ADR 0050's
                // high-score entry reads them).
                if let Start::Scenario { registry, .. } = &st {
                    let m = &mut w.game.state.mem;
                    m.set_i32(SCENARIO_START, m.i32(ig2_sim::save::va::IDO));
                    let name = registry.as_bytes();
                    for i in 0..0x1e {
                        m.set_u8(SCENARIO_REGISTRY + i as u32, if i < 0x1d { name.get(i).copied().unwrap_or(0) } else { 0 });
                    }
                }
                let campaign = matches!(st, Start::Campaign { .. });
                if campaign {
                    w.campaign_intro();
                }
                let voice = w.start_voice.take();
                self.start_world(w);
                if let Start::Tutorial(n) = st {
                    self.start_tutorial(n as i32);
                }
                if campaign {
                    // The intro first; then `Starmap_Belep`'s music and the start voice.
                    self.take_video_requests();
                    self.after_video = AfterVideo::StarmapEntry(voice.unwrap_or(0));
                } else if let Some(c) = voice {
                    self.audio.play_start_voice(c);
                }
            }
            Err(e) => {
                eprintln!("ig2-client: {st:?}: {e}");
                let scene = self.front.take().and_then(|f| f.scene);
                self.front = Some(Front::new(scene, self.now_ms(), &self.settings));
            }
        }
    }

    /// A key on the main menu: Esc (`MainScr_ESCPressedWhenMultiplayerselect`), or the name entry's keys; our MP
    /// screens take every key while they are up.
    pub(super) fn front_key(&mut self, k: &Key) {
        use crate::options::EntryKey;
        let Some(f) = &mut self.front else { return };
        if let Some(st) = &mut f.stats {
            match k.as_ref() {
                Key::Named(NamedKey::Escape | NamedKey::Enter) => {
                    if st.back().is_some() {
                        self.after_page(|app| {
                            if let Some(f) = &mut app.front {
                                f.stats = None;
                            }
                        });
                    }
                }
                Key::Named(NamedKey::ArrowLeft) => st.step_metric(false),
                Key::Named(NamedKey::ArrowRight) => st.step_metric(true),
                _ => {}
            }
            return;
        }
        if f.replays.is_some() {
            if matches!(k.as_ref(), Key::Named(NamedKey::Escape | NamedKey::Enter)) {
                self.after_page(|app| {
                    if let Some(f) = &mut app.front {
                        f.replays = None;
                    }
                });
            }
            return;
        }
        if let Some(m) = &mut f.mods {
            // Ours: the search's selection, clipboard and undo (`crate::text_edit`); the keys it leaves are the page's.
            if m.typing() {
                match m.browse.search.0.key(&k.as_ref(), self.modifiers, crate::tr::game()) {
                    Some(true) => return m.browse.edited(),
                    Some(false) => return,
                    None => {}
                }
            }
            if let Some(a) = m.key(k, self.modifiers.shift_key(), self.modifiers.control_key() || self.modifiers.alt_key()) {
                self.mods_act(a);
            }
            return;
        }
        if let Some(c) = &mut f.custom {
            let popup = self.gpu.as_ref().is_some_and(|g| egui::Popup::is_any_open(&g.gui.ctx));
            if let Some(a) = c.key(k, self.modifiers, popup) {
                self.custom_act(a);
            }
            return;
        }
        if let Some(mp) = &mut f.mp {
            // Ours (ADR 0086 §3): the room-mods dialog takes every key (Esc its Cancel, Enter its action); nothing
            // reaches the page under it, an open drop-down closes.
            if mp.room_mods.is_some() {
                if let Some(g) = &self.gpu {
                    egui::Popup::close_all(&g.gui.ctx);
                }
                let (enter, escape) = (matches!(k.as_ref(), Key::Named(NamedKey::Enter)), matches!(k.as_ref(), Key::Named(NamedKey::Escape)));
                if let Some(o) = (enter || escape).then(|| mp.key(enter.then_some(EntryKey::Enter), escape, &mut f.net)).flatten() {
                    self.front_mp_out(o);
                }
                return;
            }
            // The focused field's selection, clipboard and undo (`crate::text_edit`); Ctrl+C with nothing selected
            // copies the host's join code.
            let m = self.modifiers;
            let ctrl = (m.control_key() || m.super_key()) && !m.alt_key();
            if ctrl && matches!(k.as_ref(), Key::Character(c) if c.eq_ignore_ascii_case("c")) && crate::text_edit::range(mp.field_mut()).is_none() {
                if let Some(o) = mp.copy() {
                    self.front_mp_out(o);
                }
                return;
            }
            let lang = self.hud.as_ref().map_or(ig2_formats::text::Lang::En, |h| h.texts.lang);
            match crate::text_edit::key(mp.field_mut(), &k.as_ref(), self.modifiers, lang) {
                crate::text_edit::Out::Pass => {}
                crate::text_edit::Out::Changed => return mp.edited(),
                _ => return,
            }
            // Ours (ADR 0064): Tab moves between the connection page's fields, the arrows through its list.
            match k.as_ref() {
                Key::Named(NamedKey::Tab) => return mp.next_field(),
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) => return mp.step_list(matches!(k.as_ref(), Key::Named(NamedKey::ArrowDown))),
                _ => {}
            }
            let escape = matches!(k.as_ref(), Key::Named(NamedKey::Escape));
            // An open drop-down takes Esc (it closes) and the keys meant for it.
            if let Some(g) = self.gpu.as_ref().filter(|g| egui::Popup::is_any_open(&g.gui.ctx)) {
                if escape {
                    egui::Popup::close_all(&g.gui.ctx);
                }
                return;
            }
            let key = match k.as_ref() {
                Key::Named(NamedKey::Enter) => Some(EntryKey::Enter),
                Key::Named(NamedKey::Backspace) => Some(EntryKey::Back),
                Key::Named(NamedKey::Delete) => Some(EntryKey::Delete),
                Key::Named(NamedKey::Home) => Some(EntryKey::Home),
                Key::Named(NamedKey::End) => Some(EntryKey::End),
                Key::Named(NamedKey::ArrowLeft) => Some(EntryKey::Left),
                Key::Named(NamedKey::ArrowRight) => Some(EntryKey::Right),
                Key::Named(NamedKey::Space) => Some(EntryKey::Char(b' ')),
                Key::Character(c) => {
                    let b = self.hud.as_ref().map_or_else(|| c.as_bytes().to_vec(), |h| h.texts.encode(c));
                    b.first().copied().filter(|&b| b >= 0x20).map(EntryKey::Char)
                }
                _ => None,
            };
            if let Some(o) = mp.key(key, escape, &mut f.net) {
                self.front_mp_out(o);
            }
            return;
        }
        if matches!(k.as_ref(), Key::Named(NamedKey::Escape)) {
            // Ours (ADR 0084): a modern page's step back once it is out (the main set has none).
            if matches!(f.page, Some((Page::Name | Page::NewGame, _))) || matches!(f.page, Some((Page::Main(p), _)) if p != crate::menu_flow::Panel::Main) {
                self.after_page(|app| {
                    if let Some(f) = &mut app.front {
                        f.s.escape();
                    }
                });
            } else {
                f.s.escape();
            }
            return;
        }
        if f.s.name.is_none() && f.s.high_score.is_none() {
            if let (Key::Character("o" | "O"), Some(a)) = (k.as_ref(), f.s.settings_key()) {
                self.front_act(a);
            }
            return;
        }
        // Ours: the selection, the clipboard and undo (`crate::text_edit`).
        let lang = self.hud.as_ref().map_or(ig2_formats::text::Lang::En, |h| h.texts.lang);
        let entry = match (&mut f.s.high_score, &mut f.s.name) {
            (Some(h), _) => Some(&mut h.entry),
            (None, n) => n.as_mut(),
        };
        if entry.is_some_and(|e| crate::text_edit::key(e, &k.as_ref(), self.modifiers, lang) != crate::text_edit::Out::Pass) {
            return;
        }
        let key = match k.as_ref() {
            Key::Named(NamedKey::Enter) => Some(EntryKey::Enter),
            Key::Named(NamedKey::Backspace) => Some(EntryKey::Back),
            Key::Named(NamedKey::Delete) => Some(EntryKey::Delete),
            Key::Named(NamedKey::Home) => Some(EntryKey::Home),
            Key::Named(NamedKey::End) => Some(EntryKey::End),
            Key::Named(NamedKey::ArrowLeft) => Some(EntryKey::Left),
            Key::Named(NamedKey::ArrowRight) => Some(EntryKey::Right),
            Key::Named(NamedKey::Space) => Some(EntryKey::Char(b' ')),
            // The high-score name takes the code page's letters (`HighScoreNev` goes through `KiirStr`).
            Key::Character(c) if f.s.high_score.is_some() => {
                let b = self.hud.as_ref().map_or_else(|| c.as_bytes().to_vec(), |h| h.texts.encode(c));
                b.first().copied().map(EntryKey::Char)
            }
            Key::Character(c) => c.bytes().next().filter(|b| b.is_ascii()).map(EntryKey::Char),
            _ => None,
        };
        let act = match f.s.high_score.is_some() {
            true => key.and_then(|key| f.s.high_score_key(key)),
            false => key.and_then(|key| f.s.name_key(key)),
        };
        if let Some(a) = act {
            self.front_act(a);
        }
    }
}

/// Ours (ADR 0084): which egui page the front shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Options,
    Mods,
    Custom,
    Stats,
    Replays,
    Scenarios,
    Name,
    NewGame,
    Main(crate::menu_flow::Panel),
    Mp,
}

/// The transition of page `p`: its opening when it has just come up (or comes up again once out); closing while
/// `leaving` (the Settings page's own leave, held until it is out: `App::options_tick`).
fn page_in(slot: &mut Option<(Page, crate::gui::Transition)>, p: Page, leaving: bool) -> crate::gui::Transition {
    match slot {
        Some((q, t)) if *q == p && (!t.closed() || leaving) => {
            if leaving {
                t.close();
            }
            *t
        }
        _ => {
            let mut t = crate::gui::Transition::opening();
            if leaving {
                t.close();
            }
            *slot = Some((p, t));
            t
        }
    }
}

/// A page's run `t` of the way in: its areas slide in from their sides and it fades (ADR 0084, as the in-game
/// screens' panels); closing, it takes no input.
fn run_page(gui: &mut crate::gui::Gui, t: crate::gui::Transition, size: (u32, u32), style: &egui::Style, mut page: impl FnMut(&egui::Context)) {
    if t.closing() {
        gui.mute();
    }
    gui.alpha = t.panels();
    gui.run(size, style, |ctx| {
        page(ctx);
        crate::gui::transition::slide_areas(ctx, t.panels());
    });
    gui.alpha = 1.0;
}

/// The pointer and its tooltip in a frame of their own, drawn over the egui page.
fn pointer_over(ov: &super::pointer::Overlay, h: &crate::ui::Hud, size: [f32; 2]) -> crate::render::Frame {
    let mut f = crate::render::Frame::new([0.0; 4]);
    ov.draw(&mut f, h, size);
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new page opens, the same one keeps its transition; leaving closes it and holds it closed until it goes; out
    /// and up again, it opens again.
    #[test]
    fn pages_open_and_close() {
        let mut slot = None;
        let tick = |slot: &mut Option<(Page, crate::gui::Transition)>| (0..40).for_each(|_| slot.as_mut().unwrap().1.tick());
        assert_eq!(page_in(&mut slot, Page::Mods, false).panels(), 0.0);
        tick(&mut slot);
        assert_eq!(page_in(&mut slot, Page::Mods, false).panels(), 1.0);
        assert_eq!(page_in(&mut slot, Page::Options, false).panels(), 0.0);
        tick(&mut slot);
        assert!(page_in(&mut slot, Page::Options, true).closing());
        tick(&mut slot);
        assert!(page_in(&mut slot, Page::Options, true).closed());
        let t = page_in(&mut slot, Page::Options, false);
        assert!(!t.closing() && t.panels() == 0.0);
    }
}
