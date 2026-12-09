//! IG2 game client (ADR 0006): loads an original save into the simulation, runs it at the original's 20 Hz and
//! renders the starmap at the display's refresh rate.
//!
//! Window:   `ig2-client [--save <file.sav>] [--speed 1|2|3] [--tutorial N] [--multiplayer] [--watch <file.ig2r>]`: the main menu
//!           (re/screens/mainscr.md; its load ring opens the Options screen's slots, re/screens/options.md), the game of
//!           `--save` at once, or a replay watched (ADR 0038 §6).
//! Main menu: `ig2-client --snapshot <out.png> --screen main [--ui-frames N] [--mouse X,Y] [--script S]` (no save).
//! Options:  `ig2-client --snapshot <out.png> [--save <file.sav>] --screen options|saves [--ui-frames N] [--mouse X,Y] [--script S]`
//!           (`saves`: the modern save and load page on slot 1); `--screen lobby|lobby-room|lobby-joining` the multiplayer pages
//!           with sample rooms or a hosted room (offline).
//! Headless: `ig2-client --snapshot <out.png> [--save <file.sav>] [--speed 1|2|3] [--ticks N] [--alpha A]
//!            [--size WxH] [--letterbox] [--sharp-ui] [--sharp-text] [--theme NAME] [--upscale 2|4] [--ui-scale P] [--battle-effects] [--smooth-glows] [--modern] [--scale S] [--hover X,Y] [--select-fleet N] [--reveal]`
//!           runs N sim ticks (default 0) and renders the frame `A` (0..1) of the way from tick N−1 to N;
//!           `--reveal` draws the fleets the human doesn't see too; `--colony P` draws planet P's colony screen
//!           (`--colony-cam X,Y,ZOOM,PITCH,ROTATE` moves its camera); `--screen info|messages|research [--chart C]
//!           [--open-message I | --show-message ID]` draws the info screen, the messages screen (inbox entry I or
//!           message ID open) or the research screen (after `--ui-frames` frames); `--ui-frames N` runs the message line N frames of 10 ms (default 150); `--paused`
//!           shows the clock paused; `--panel production|transfer:F1,F2[,tank]` opens the starmap's production view
//!           (the selected planet's) or the transfer panel between holders F1 and F2 (a planet is −p);
//!           `--planet-info` shows the selected planet's long info, `--rop-menu X,Y` holds the radial menu open at
//!           the virtual point, `--menu tax|autobuild|priority|sale:N|planets@X,Y` a select menu with its box at
//!           X,Y, `--mouse X,Y` the pointer (the menus' hover, a hot-spot's tooltip); `--screen spy` the spy screen,
//!           `--spy-frame F [--spy-closing]` held at frame F of its opening (closing); the research screen takes the
//!           same as `--anim-frame F [--anim-closing]` and `--script S` (an input script, one `OUT-t<T>.png` per
//!           grab, re/screens/sound.md §3); `--tutorial-window FILE` draws the tutorial's window from a probe
//!           record (re/rules/tutorial.md §2); `--clouds N` drifts the starmap's clouds as after N UI ticks
//!           on the starmap (the exe's `GomolygasCounter`; default 0); `--futofeny F` pins the starmap's UI clock
//!           (star twinkle, pulse and the planets' spin, fleet sprite frames; default ticks × 5); `--acttime S` the
//!           remaster's clock in seconds (the long info planet's cloud drift; default the frame time); `--info-turn K`
//!           the info screen's `infokeringeto` (its side lights and chart sweeps; default 0); `--info-list P,H,C`
//!           its list's first row, problem step and `Counter`, `--info-globes S,P0..P8,F0..F8;…` the list slots'
//!           spins, model rotations and positions (the exe's at a capture, re/screens/info.md §6); `--info-detail
//!           E,S,L,P` the detail mode on entry E (slot S, leaving, design pointer) with `--info-texts H,OC,OP`;
//!           `--info-star F` the star log at `infoframe` F and `--info-log FILE` its records (§6.8);
//!           `--info-select K,X,Y,I` the planet-settings menu of hot-spot K open at (X, Y) on item I (§7.1).
//! MP host:  `ig2-client --mp-host` hosts a room without a window through the relay server of `relay.txt` (for
//!           trying other clients, `mp_lobby::headless_host`).
//! Mod dev:  `ig2-client --mod-dev`: a changed texture, sound, text, `visuals.toml` or `effects.toml` of an enabled
//!           folder mod reloads while the game runs; other changed files ask for Apply on the Mods page (ADR 0092 §2).
//! MP join:  `ig2-client --mp-join ADDRESS|CODE` joins that room once the main menu is up (the restart after a room's
//!           mods were installed, ADR 0086 §3).
//! Play-through: `ig2-client --playthrough <runs> [--ticks N] [--seed S] [--save-every M] [--stall M] [--human ai|idle]` plays whole
//!           games headless (`playthrough.rs`, docs/BUILDING.md).
//! Info:     `ig2-client --info [--save <file.sav>] [--ticks N]` prints the starmap's planets and fleets.
//!
//! The install comes from `IG2_INSTALL_DIR`, else the one found (`install_root`; the window says so when there is none,
//! `setup`); the language from `--lang en|hu|de|fr|es|it`, else `IG2_LANG`, else the Options screen's Language row
//! (ADR 0031), else the one the GOG ig2.exe would pick on this machine (`ig2_formats::locale`, re/formats/locale.md). Mods
//! (ADR 0044): `--mod NAME` (repeatable), else `mods/enabled.txt` beside the settings, override the install's files. The default save is `quick-1.sav` in `IG2_SAVE_DIR` (else the
//! repository's `_local/saves`). Saves, installs and rendered PNGs hold game data: keep them out of the repo.

// The browser build runs only the window (`web::start`): the command line's other paths are compiled but unused there.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]
// Release builds on Windows have no console window (`stdio`); debug builds and the tests keep theirs.
#![cfg_attr(all(windows, not(debug_assertions), not(test)), windows_subsystem = "windows")]

// The browser has no stderr: the client's error lines go to the page's console (ADR 0047).
#[cfg(target_arch = "wasm32")]
macro_rules! eprintln {
    ($($t:tt)*) => { web_sys::console::error_1(&format!($($t)*).into()) };
}

mod assets;
mod audio;
mod backdrop;
mod battle_fx;
mod bindings;
mod chat;
mod console;
mod colony;
mod colony_ui;
mod colony_fx;
mod colony_smoke;
mod colony_war;
mod colony_weather;
mod diplomacy;
mod diplomacy_scene;
mod discord;
mod display;
mod event_log;
mod fleet_groups;
mod font;
mod font_sdf;
mod gui;
mod hdr;
mod help;
mod hud;
mod icon;
mod info_modern;
mod messages_modern;
mod diplomacy_modern;
mod spy_modern;
mod trade_modern;
mod info_screen;
mod kit;
mod lighting;
mod mesh_detail;
mod mainscr;
mod custom_game;
mod mainscr_modern;
mod newgame_modern;
mod help_modern;
mod menu_flow;
mod mod_repo;
mod mods_browse;
mod mods_page;
mod mainscr_scene;
mod mainscr_race;
mod mainscr_scenario;
mod messages_screen;
mod mp_lobby;
mod mp_wait;
#[cfg(not(target_arch = "wasm32"))]
mod pack_tool;
#[cfg(not(target_arch = "wasm32"))]
mod learned;
mod new_game;
mod options;
mod orders;
mod playthrough;
mod prof;
mod room_mods;
mod render;
mod render3d;
mod research;
mod design;
mod design_edit;
mod design_pods;
mod design_scene;
mod rules;
mod scene;
mod setup;
mod script;
mod screen_frames;
#[cfg(windows)]
mod stdio;
mod starmap;
mod starmap_hud;
mod starmap_info;
mod starmap_menus;
mod starmap_modern;
mod colony_modern;
mod fleet_modern;
mod design_modern;
mod battle_modern;
mod production_modern;
mod research_modern;
mod spacewar_fx;
mod spacewar_hud;
mod spacewar_live;
mod spacewar_screen;
mod spacewar_ui;
mod spy_scene;
mod spy_screen;
mod starmap_panels;
mod starmap_planet;
mod starmap_radar;
mod starmap_stations;
mod starmap_tip;
mod replay_viewer;
mod replays_modern;
mod scenarios_modern;
mod stats_screen;
mod theme;
mod trade;
mod text_edit;
mod tr;
mod topbar_menus;
mod tutorial_ui;
mod upscale;
mod trade_scene;
mod ui;
mod update;
mod video;
mod visuals;
#[cfg(target_arch = "wasm32")]
mod web;
mod window;
mod world;

use std::path::PathBuf;

use ig2_formats::save::SaveGame;
use ig2_formats::text::Lang;
use ig2_formats::Install;
use ig2_sim::time::Speed;

/// Command-line options.
#[derive(Debug, Clone)]
pub struct Options {
    pub save: PathBuf,
    /// `--new-campaign`: start this campaign instead of loading `save` (re/rules/new-game.md).
    pub new_campaign: Option<ig2_sim::game::new_game::NewCampaign>,
    /// The window starts on the main menu (re/screens/mainscr.md), unless `--save` names the game to run.
    pub main_menu: bool,
    /// `--tutorial N`: the window starts tutorial part N (1..=5) as the main menu's tutorial ring does.
    pub tutorial: Option<u8>,
    pub speed: Speed,
    pub ticks: u32,
    pub alpha: f32,
    pub size: (u32, u32),
    /// The window (`size` is its band, [`kit::Layout::band`]); `--letterbox`: the 3D stops at the 4:3 frame.
    pub window: (u32, u32),
    pub letterbox: bool,
    /// `--sharp-ui`: the 2D pictures and text sampled sharp (ADR 0043; else the settings file's `SharpUi`).
    pub sharp_ui: bool,
    /// `--sharp-text`: the glyphs' edges one screen pixel wide (ADR 0046; else the settings file's `SharpText`).
    pub sharp_text: bool,
    /// `--upscale 2|4`: the textures upscaled (ADR 0054; else the settings file's `TextureUpscale`); 1 = off.
    pub upscale: u8,
    /// `--ui-scale P`: the egui pages and HUD at P per cent, 50..=200 (ADR 0062; else the settings file's `UiScale`).
    pub ui_scale: Option<u32>,
    /// `--modern-lighting`: anti-aliasing, per-pixel lighting, soft shadows and bloom (ADR 0055; else the settings
    /// file's rows).
    pub modern_lighting: bool,
    /// `--battle-effects`: the battles' enhanced effects (ADR 0057; else the settings file's `BattleEffects`).
    pub battle_effects: bool,
    /// `--smooth-glows`: the glows and particles without a texel grid (ADR 0064; else the settings file's `SmoothGlows`).
    pub smooth_glows: bool,
    /// `--modern` (or any old `--modern-<screen>`): the modern interface on every screen (ADR 0082; snapshots draw the
    /// original's without it).
    pub modern: bool,
    /// `--multiplayer`: the main menu opens on the multiplayer connection page (ADR 0041).
    pub multiplayer: bool,
    /// `--background classic|live`: the game behind the overlay screens (ADR 0015; else the settings file's
    /// `LiveBackground`, live by default).
    pub background: Option<bool>,
    /// `--texts classic|one`: the name tables in the exe's Hungarian or in the game's language (ADR 0017; else the
    /// settings file's `OneLanguage`, one language by default; `--snapshot` classic, as the captures it is compared with).
    pub texts: Option<bool>,
    /// `--backdrop` (with `--snapshot`): the overlay screens over the starmap's picture, as after a starmap exit
    /// (`run_screen.py --via-starmap`); without it they are over black, as the exe's bare screen jumps.
    pub backdrop: bool,
    pub scale: f32,
    pub hover: Option<(f32, f32)>,
    pub select_fleet: Option<usize>,
    pub reveal: bool,
    /// Open the colony screen of this planet (`--colony P`).
    pub colony: Option<usize>,
    /// Override the colony camera: x, y, zoom, pitch, rotate (`--colony-cam`).
    pub colony_cam: Option<[f32; 5]>,
    /// `--colony-live`: the save was written on that colony screen (a capture's state save): the camera is the live
    /// `ColonyXStart…` chunks and the entry's selection stands.
    pub colony_live: bool,
    /// `--colony-ui pick|demolish|build`: the colony screen with the pick list held open, the demolish window up, or
    /// the build cursor out (the input driven through `colony_ui`'s own press/release).
    pub colony_ui: Option<String>,
    /// `--screen info|messages` (with `--chart C`), and how many 10 ms UI frames the message line runs (`--ui-frames`).
    pub screen: Option<String>,
    pub chart: usize,
    /// `--open-message I`: the messages screen with inbox entry `I` open (typed for `--ui-frames` frames).
    pub open_message: Option<usize>,
    /// `--show-message ID`: message `ID` open without an inbox entry (checks the dialogue's drawing).
    pub show_message: Option<i32>,
    pub ui_frames: u32,
    /// `--trade-cheat`: the exe's `TradeCheat` (every own planet counts as a trade port; re/screens/trade.md §5.3).
    pub trade_cheat: bool,
    /// `--stage-win DAYS`: once the game has run DAYS days every other empire dies, so the next tick's victory check
    /// ends it as won (the game-end trace's staging, re/rules/game-end.md §10; tests the end and its statistics).
    pub stage_win: Option<u32>,
    /// `--stage-alliance DAYS`: as `--stage-win`, but the first other living empire survives as the own empire's ally
    /// (level 5 both ways): the alliance victory's staging (ADR 0094).
    pub stage_ally: bool,
    /// `--stage-queue`: the snapshot's selected planet gets a production queue (`starmap_panels::stage_queue`).
    pub stage_queue: bool,
    /// `--dip-pick M,R;M,R…`: the diplomacy snapshot picks this menu path first (the modern page's replayed press).
    pub dip_pick: Option<Vec<(usize, usize)>>,
    pub design_edit: Option<usize>,
    /// `--design-ok` (with `--design-edit`): OK pressed after modify, the refit choice up.
    pub design_ok: bool,
    /// `--design-row N`: the list's row chosen first.
    pub design_row: Option<usize>,
    /// `--research-pick A,F`: the research snapshot shows category A's field F first (the modern panels' picks).
    pub research_pick: Option<(usize, i32)>,
    /// `--watch FILE`: the window opens this replay in the viewer (ADR 0038 §6).
    pub watch: Option<PathBuf>,
    /// `--trade-eta N`: the unsaved `AktEtaDays` (the trade screen's delivery time) as the exe had it.
    pub trade_eta: Option<i32>,
    /// `--dkm M,CEL,NOVELO`: the row frame's global phase at the script's start (`DesignKeret1`'s `dkm`, `dkmcel`,
    /// `GfxNovelo`, kept across screens by the exe).
    pub dkm: Option<[f32; 3]>,
    /// `--spy-frame F [--spy-closing]`: the spy screen with `spyframe` held at F while opening (or closing)
    /// (re/screens/spy.md §1.1, §8).
    pub spy_frame: Option<f32>,
    /// `--screen video:NAME --video-ms T [--video-at X,Y] [--video-loop]`: the window at time `T` of the `.bik`
    /// name's video, fullscreen or in the screen at `X,Y` of the 640×480 frame, looping like the message clips'
    /// loop and wait clips (re/screens/video.md §6).
    pub video_ms: u64,
    pub video_at: Option<[f32; 2]>,
    pub video_loop: bool,
    pub spy_closing: bool,
    /// `--clouds N`: the starmap clouds' drift clock (re/screens/starmap.md §6.2).
    pub clouds: i32,
    /// `--faders UI_JSON`: the starmap's `fifo` / `starf` fader phases at the exe's grab (re/screens/hud.md §1.2.1).
    pub faders: Option<crate::starmap_panels::StarmapFaders>,
    /// `--tutorial-window FILE`: draw the tutorial's window from a `tutwin` record (`tools/trace/probes/tutorial.js`).
    pub tutorial_window: Option<std::path::PathBuf>,
    /// `--futofeny F`: the starmap's UI clock (re/screens/starmap.md §6.4).
    pub futofeny: Option<f32>,
    /// `--acttime S`: the remaster's clock in seconds, which drifts the long info planet's clouds
    /// (re/screens/starmap.md §3.3).
    pub acttime: Option<f32>,
    /// `--info-alap A`: the fleet info panel's model turn (`InfoAlapRotation`, re/screens/starmap.md §19.3).
    pub info_alap: Option<f32>,
    /// `--spin-frames N`: drawn frames since the transfer or vehicle panel opened (its cells' turn; run_screen.py's
    /// `rop_frames`, re/screens/starmap.md §13.3).
    pub spin_frames: Option<f32>,
    /// `--console-held S`: the starmap console's hot-spot S (1..=6) held down, its button at frame 5.
    pub console_held: Option<u32>,
    /// `--info-turn K`: the info screen's `infokeringeto` (re/screens/info.md §1.1).
    pub info_turn: f32,
    /// `--info-list P,H,C`: the list's `BolygoFlottaPointer`, its problem step and `Counter` (re/screens/info.md §6.2).
    pub info_list: Option<(usize, usize, i32)>,
    /// `--info-globes S,P0..P8,F0..F8[,POS,HOME,START,TARGET,STEP];…`: per list slot the spin, the planet's and
    /// fleet's rotations and optionally the five positions (3 each) of the slot (`InfoBF`, re/screens/info.md §6.4,
    /// §6.6).
    pub info_globes: Vec<Vec<f32>>,
    /// `--info-detail E,S,L,P`: the detail mode on list entry E in slot S, leaving (0/1), the design list's pointer
    /// (re/screens/info.md §6.6); `--info-texts H,OC,OP` its info-text statics.
    pub info_detail: Option<(usize, usize, bool, usize)>,
    pub info_texts: Option<(usize, i32, usize)>,
    /// `--info-select K,X,Y,I`: the select menu of hot-spot K (26 tax, 27 auto-build, 28 priority) open at
    /// `infoSelectX/Y` (X, Y) with `infosmSelected` I (re/screens/info.md §7.1).
    pub info_select: Option<[i32; 4]>,
    /// `--info-star F`: star-log mode with `infoframe` F; `--info-log FILE` the star log (a line "pointer filled",
    /// then per record "colour hex-text") (re/screens/info.md §6.8).
    pub info_star: Option<f32>,
    pub info_log: Option<String>,
    /// `--script S`: an input script (re/screens/sound.md §3); the snapshot writes one PNG per grab.
    pub script: Option<String>,
    /// `--screen spacewar --battle FILE`: a battle-screen capture's dump (`run_spwc.py --grab-ticks`,
    /// re/screens/spacewar.md §9) drawn as the exe drew it.
    pub battle: Option<String>,
    /// `--sim-phase P` (with `--battle` and `--script`): the script frames whose sim tick runs are those with
    /// `t % 5 == P`, the exe run's phase of its 50 ms clock against the scripted 10 ms one (run_screendiff.py reads
    /// it from the exe's trace).
    pub sim_phase: u32,
    /// `--mouse-phase N` (with `--snapshot`): the pointer's `MouseFazis` at the exe's grab (run_screendiff.py reads it
    /// from the capture's ui.json), its animation row `(N / 5) % 40`.
    pub mouse_phase: u64,
    /// Show the clock as paused (`--paused`; the capture tool pauses the exe).
    pub paused: bool,
    /// `--panel production` or `--panel transfer:F1,F2[,tank]`: the starmap's production view or transfer panel up.
    pub panel: Option<String>,
    /// `--mp-wait SPEC`: the multiplayer wait overlay over the starmap, armed (`mp_wait::Wait::staged`).
    pub mp_wait: Option<String>,
    /// `--mp-join ADDRESS|CODE`: join that room once the main menu is up (the restart after the room's mods were
    /// installed, ADR 0086 §3).
    pub mp_join: Option<String>,
    /// `--planet-info`, `--rop-menu X,Y`, `--menu KIND@X,Y`, `--mouse X,Y` (re/screens/starmap.md §14–§17).
    pub planet_info: bool,
    pub rop_menu: Option<[f32; 2]>,
    pub menu: Option<String>,
    /// `--top-menu screens:X | research | research+T` and `--top-mouse X,Y`: a top-bar drop-down held open (pressed
    /// at x X; with T started first) and the pointer over it (re/screens/hud.md §2.1).
    pub top_menu: Option<String>,
    pub top_mouse: Option<[f32; 2]>,
    pub mouse: Option<[f32; 2]>,
    /// `--lang CODE`: the texts' language (default: the exe's own choice).
    pub lang: Option<Lang>,
    /// `--mod` (repeatable): the mods for this run, over `mods/enabled.txt` (ADR 0044).
    pub mods: Option<Vec<String>>,
    /// `--mod-dev`: an enabled folder mod's changed look-only files reload while the game runs (ADR 0092 §2).
    pub mod_dev: bool,
}

/// The release's version, in the window's title and `--version`: `OPENIG2_VERSION` at build time (the release
/// build's MAJOR.MINOR.N, docs/VERSIONING.md), else the repository's `VERSION` with `-dev`.
pub fn version() -> &'static str {
    static V: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        option_env!("OPENIG2_VERSION").map_or_else(|| format!("{}-dev", include_str!("../../../../VERSION").trim()), str::to_owned)
    });
    &V
}

fn default_save() -> PathBuf {
    std::env::var_os("IG2_SAVE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../_local/saves"))
        .join("quick-1.sav")
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        save: default_save(),
        new_campaign: None,
        main_menu: true,
        tutorial: None,
        speed: Speed::Fastest,
        ticks: 0,
        alpha: 1.0,
        size: (1920, 1080),
        window: (1920, 1080),
        letterbox: false,
        sharp_ui: false,
        sharp_text: false,
        upscale: 1,
        ui_scale: None,
        modern_lighting: false,
        battle_effects: false,
        smooth_glows: false,
        modern: false,
        multiplayer: false,
        background: None,
        texts: None,
        backdrop: false,
        scale: 1.0,
        hover: None,
        select_fleet: None,
        reveal: false,
        colony: None,
        colony_cam: None,
        colony_live: false,
        colony_ui: None,
        screen: None,
        chart: 0,
        open_message: None,
        show_message: None,
        ui_frames: 150,
        trade_cheat: false,
        stage_win: None,
        stage_ally: false,
        stage_queue: false,
        dip_pick: None,
        design_edit: None,
        design_ok: false,
        design_row: None,
        research_pick: None,
        watch: None,
        trade_eta: None,
        dkm: None,
        spy_frame: None,
        video_ms: 0,
        video_at: None,
        video_loop: false,
        spy_closing: false,
        clouds: 0,
        faders: None,
        tutorial_window: None,
        futofeny: None,
        acttime: None,
        info_alap: None,
        spin_frames: None,
        console_held: None,
        info_turn: 0.0,
        info_list: None,
        info_globes: Vec::new(),
        info_detail: None,
        info_select: None,
        info_texts: None,
        info_star: None,
        info_log: None,
        script: None,
        battle: None,
        sim_phase: 0,
        mouse_phase: 0,
        paused: false,
        panel: None,
        planet_info: false,
        mp_wait: None,
        mp_join: None,
        rop_menu: None,
        menu: None,
        top_menu: None,
        top_mouse: None,
        mouse: None,
        lang: None,
        mods: None,
        mod_dev: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or(format!("{a} needs a value"));
        let num = |v: String| v.parse::<f32>().map_err(|e| format!("{a}: {e}"));
        match a.as_str() {
            "--save" => {
                o.save = PathBuf::from(val()?);
                o.main_menu = false;
            }
            "--new-campaign" => {
                o.new_campaign = Some(new_game::parse_campaign(&val()?)?);
                o.main_menu = false;
            }
            "--tutorial" => o.tutorial = Some(val()?.parse().map_err(|e| format!("--tutorial: {e}"))?),
            "--speed" => {
                o.speed = match val()?.as_str() {
                    "1" => Speed::Normal,
                    "2" => Speed::Fast,
                    "3" => Speed::Fastest,
                    v => return Err(format!("--speed {v}: 1, 2 or 3")),
                }
            }
            "--ticks" => o.ticks = val()?.parse().map_err(|e| format!("--ticks: {e}"))?,
            "--alpha" => o.alpha = num(val()?)?,
            "--scale" => o.scale = num(val()?)?,
            "--size" => {
                let v = val()?;
                let (w, h) = v.split_once('x').ok_or("--size WxH")?;
                o.size = (w.parse().map_err(|_| "--size WxH")?, h.parse().map_err(|_| "--size WxH")?);
            }
            "--hover" => {
                let v = val()?;
                let (x, y) = v.split_once(',').ok_or("--hover X,Y")?;
                o.hover = Some((num(x.into())?, num(y.into())?));
            }
            "--reveal" => o.reveal = true,
            "--letterbox" => o.letterbox = true,
            "--sharp-ui" => o.sharp_ui = true,
            "--battle-effects" => o.battle_effects = true,
            "--smooth-glows" => o.smooth_glows = true,
            "--modern" | "--modern-hud" | "--modern-menu" | "--modern-colony" | "--modern-info" | "--modern-messages" | "--modern-research" | "--modern-design" | "--modern-diplomacy" | "--modern-spy" | "--modern-trade" => o.modern = true,
            "--sharp-text" => o.sharp_text = true,
            "--upscale" => {
                o.upscale = match val()?.trim() {
                    "2" => 2,
                    "4" => 4,
                    _ => return Err("--upscale 2|4".into()),
                }
            }
            "--ui-scale" => o.ui_scale = Some(val()?.trim().parse().ok().filter(|p| (50..=200).contains(p)).ok_or("--ui-scale 50..200")?),
            "--modern-lighting" => o.modern_lighting = true,
            "--multiplayer" => o.multiplayer = true,
            "--backdrop" => o.backdrop = true,
            "--background" => {
                o.background = Some(match val()?.as_str() {
                    "live" => true,
                    "classic" => false,
                    v => return Err(format!("--background: {v} (classic or live)")),
                })
            }
            "--texts" => {
                o.texts = Some(match val()?.as_str() {
                    "one" => true,
                    "classic" => false,
                    v => return Err(format!("--texts: {v} (classic or one)")),
                })
            }
            "--paused" => o.paused = true,
            "--colony-cam" => {
                let v: Vec<f32> = val()?.split(',').map(|x| x.trim().parse::<f32>().map_err(|e| format!("--colony-cam: {e}"))).collect::<Result<_, _>>()?;
                o.colony_cam = Some(v.try_into().map_err(|_| "--colony-cam X,Y,ZOOM,PITCH,ROTATE")?);
            }
            "--colony-live" => o.colony_live = true,
            "--colony-ui" => o.colony_ui = Some(val()?),
            "--screen" => o.screen = Some(val()?),
            "--video-ms" => o.video_ms = val()?.parse().map_err(|e| format!("--video-ms: {e}"))?,
            "--video-loop" => o.video_loop = true,
            "--video-at" => {
                let v = val()?;
                let (x, y) = v.split_once(',').ok_or("--video-at X,Y")?;
                o.video_at = Some([num(x.into())?, num(y.into())?]);
            }
            "--chart" => o.chart = val()?.parse().map_err(|e| format!("--chart: {e}"))?,
            "--open-message" => o.open_message = Some(val()?.parse().map_err(|e| format!("--open-message: {e}"))?),
            "--show-message" => o.show_message = Some(val()?.parse().map_err(|e| format!("--show-message: {e}"))?),
            "--trade-cheat" => o.trade_cheat = true,
            "--watch" => o.watch = Some(PathBuf::from(val()?)),
            "--stage-queue" => o.stage_queue = true,
            "--dip-pick" => {
                let steps = val()?.split(';').map(|s| s.split_once(',').and_then(|(m, r)| Some((m.trim().parse().ok()?, r.trim().parse().ok()?)))).collect::<Option<Vec<_>>>();
                o.dip_pick = Some(steps.ok_or("--dip-pick M,R;M,R")?);
            }
            "--design-row" => o.design_row = Some(val()?.parse().map_err(|e| format!("--design-row: {e}"))?),
            "--research-pick" => {
                let (a, f) = val()?.split_once(',').and_then(|(a, f)| Some((a.trim().parse().ok()?, f.trim().parse().ok()?))).ok_or("--research-pick A,F")?;
                o.research_pick = Some((a, f));
            }
            "--design-edit" => o.design_edit = Some(val()?.parse().map_err(|e| format!("--design-edit: {e}"))?),
            "--design-ok" => o.design_ok = true,
            "--stage-win" => o.stage_win = Some(val()?.parse().map_err(|e| format!("--stage-win: {e}"))?),
            "--stage-alliance" => {
                o.stage_win = Some(val()?.parse().map_err(|e| format!("--stage-alliance: {e}"))?);
                o.stage_ally = true;
            }
            "--dkm" => {
                let v: Vec<f32> = val()?.split(',').map(|x| x.trim().parse().map_err(|e| format!("--dkm: {e}"))).collect::<Result<_, _>>()?;
                o.dkm = Some(v.try_into().map_err(|_| "--dkm: three numbers".to_string())?);
            }
            "--trade-eta" => o.trade_eta = Some(val()?.parse().map_err(|e| format!("--trade-eta: {e}"))?),
            "--ui-frames" => o.ui_frames = val()?.parse().map_err(|e| format!("--ui-frames: {e}"))?,
            "--spy-frame" | "--anim-frame" => o.spy_frame = Some(val()?.parse().map_err(|e| format!("--anim-frame: {e}"))?),
            "--spy-closing" | "--anim-closing" => o.spy_closing = true,
            "--tutorial-window" => o.tutorial_window = Some(val()?.into()),
            "--clouds" => o.clouds = val()?.parse().map_err(|e| format!("--clouds: {e}"))?,
            "--faders" => o.faders = Some(crate::starmap_panels::StarmapFaders::from_ui_json(std::path::Path::new(&val()?))?),
            "--futofeny" => o.futofeny = Some(val()?.parse().map_err(|e| format!("--futofeny: {e}"))?),
            "--info-turn" => o.info_turn = val()?.parse().map_err(|e| format!("--info-turn: {e}"))?,
            "--info-list" => {
                let v: Vec<i64> = val()?.split(',').map(|x| x.trim().parse::<i64>()).collect::<Result<_, _>>().map_err(|e| format!("--info-list: {e}"))?;
                let [p, h, c] = v[..] else { return Err("--info-list P,H,C".into()) };
                o.info_list = Some((p.max(0) as usize, h.max(0) as usize, c as i32));
            }
            "--info-globes" => {
                for g in val()?.split(';') {
                    let v: Vec<f32> = g.split(',').map(|x| x.trim().parse::<f32>()).collect::<Result<_, _>>().map_err(|e| format!("--info-globes: {e}"))?;
                    if v.len() != 19 && v.len() != 34 {
                        return Err("--info-globes: 19 or 34 values a slot".into());
                    }
                    o.info_globes.push(v);
                }
            }
            "--info-detail" => {
                let v: Vec<i64> = val()?.split(',').map(|x| x.trim().parse::<i64>()).collect::<Result<_, _>>().map_err(|e| format!("--info-detail: {e}"))?;
                let [e, s, l, p] = v[..] else { return Err("--info-detail E,S,L,P".into()) };
                o.info_detail = Some((e.max(0) as usize, s.clamp(0, 3) as usize, l != 0, p.max(0) as usize));
            }
            "--info-select" => {
                let v: Vec<i32> = val()?.split(',').map(|x| x.trim().parse::<i32>()).collect::<Result<_, _>>().map_err(|e| format!("--info-select: {e}"))?;
                let [k, x, y, i] = v[..] else { return Err("--info-select K,X,Y,I".into()) };
                o.info_select = Some([k, x, y, i]);
            }
            "--info-texts" => {
                let v: Vec<i64> = val()?.split(',').map(|x| x.trim().parse::<i64>()).collect::<Result<_, _>>().map_err(|e| format!("--info-texts: {e}"))?;
                let [h, c, p] = v[..] else { return Err("--info-texts H,OC,OP".into()) };
                o.info_texts = Some((h.clamp(1, 5) as usize, c as i32, p.max(0) as usize));
            }
            "--info-star" => o.info_star = Some(val()?.parse().map_err(|e| format!("--info-star: {e}"))?),
            "--info-log" => o.info_log = Some(val()?),
            "--script" => o.script = Some(val()?),
            "--battle" => o.battle = Some(val()?),
            "--mouse-phase" => o.mouse_phase = val()?.parse::<u64>().map_err(|e| format!("--mouse-phase: {e}"))?,
            "--sim-phase" => o.sim_phase = val()?.parse::<u32>().map_err(|e| format!("--sim-phase: {e}"))? % 5,
            "--acttime" => o.acttime = Some(val()?.parse().map_err(|e| format!("--acttime: {e}"))?),
            "--console-held" => o.console_held = Some(val()?.parse().map_err(|e| format!("--console-held: {e}"))?),
            "--spin-frames" => o.spin_frames = Some(val()?.parse().map_err(|e| format!("--spin-frames: {e}"))?),
            "--info-alap" => o.info_alap = Some(val()?.parse().map_err(|e| format!("--info-alap: {e}"))?),
            "--colony" => o.colony = Some(val()?.parse().map_err(|e| format!("--colony: {e}"))?),
            "--panel" => o.panel = Some(val()?),
            "--planet-info" => o.planet_info = true,
            "--mp-wait" => o.mp_wait = Some(val()?),
            "--mp-join" => o.mp_join = Some(val()?),
            "--menu" => o.menu = Some(val()?),
            "--top-menu" => o.top_menu = Some(val()?),
            "--top-mouse" => {
                let v = val()?;
                let (x, y) = v.split_once(',').ok_or("--top-mouse X,Y")?;
                o.top_mouse = Some([num(x.into())?, num(y.into())?]);
            }
            "--rop-menu" | "--mouse" => {
                let v = val()?;
                let (x, y) = v.split_once(',').ok_or(format!("{a} X,Y"))?;
                let p = Some([num(x.into())?, num(y.into())?]);
                if a == "--mouse" {
                    o.mouse = p;
                } else {
                    o.rop_menu = p;
                }
            }
            "--mod" => o.mods.get_or_insert_with(Vec::new).push(val()?),
            "--mod-dev" => o.mod_dev = true,
            "--lang" => {
                let v = val()?;
                o.lang = Some(Lang::from_code(&v).ok_or(format!("--lang {v}: en, hu, de, fr, es or it"))?);
            }
            "--select-fleet" => o.select_fleet = Some(val()?.parse().map_err(|e| format!("--select-fleet: {e}"))?),
            _ => return Err(format!("unknown argument {a}")),
        }
    }
    o.window = o.size;
    kit::layout::set_letterbox(o.letterbox);
    render::set_sharp_ui(o.sharp_ui);
    render::set_sharp_text(o.sharp_text);
    upscale::set_factor(o.upscale);
    gui::set_ui_scale(o.ui_scale.unwrap_or(100));
    if o.modern_lighting {
        render3d::set_lighting(render3d::Lighting { msaa: true, per_pixel: true, soft_shadows: true, bloom: true });
    }
    battle_fx::set_enhanced(o.battle_effects);
    render::set_smooth_glows(o.smooth_glows);
    Ok(o)
}

/// Everything a session needs from the user's install and save.
pub struct Loaded {
    pub install: Install,
    pub rules: ig2_sim::game::GameRules,
    pub tech_defaults: Vec<u8>,
    pub volatile: Vec<(u32, Vec<u8>)>,
    /// The save of `--save`; `None` with `--new-campaign` or on the main menu without the default save.
    pub save: Option<SaveGame>,
    /// The exe's tables the screens draw with (models, colours).
    pub tables: ig2_rules::Rules,
}

pub fn load(o: &Options) -> Result<Loaded, String> {
    mods_page::set_failed(None);
    match load_with(o) {
        // Ours (ADR 0068 §2): a mod that breaks the load can't keep the game from starting (the Mods page says why).
        Err(e) if o.mods.as_ref().is_none_or(|m| !m.is_empty()) && !ig2_formats::vfs::Mod::enabled(o.mods.clone()).0.is_empty() => {
            eprintln!("ig2-client: the mods failed to load, starting without them: {e}");
            mods_page::set_failed(Some(&e));
            load_with(&Options { mods: Some(Vec::new()), ..o.clone() })
        }
        r => r,
    }
}

fn load_with(o: &Options) -> Result<Loaded, String> {
    let install = open_install(o)?;
    prof::mark("install");
    let (rules, tech_defaults) = rules::load(&install)?;
    prof::mark("rules");
    let volatile = rules::scenario_globals(&install)?;
    prof::mark("scenario globals");
    let save = match o.new_campaign {
        Some(_) => None,
        // A player's first start: no save yet, the menu over a stand-in game ([`start_world`]).
        None if o.main_menu && !o.save.exists() => None,
        None => {
            let bytes = std::fs::read(&o.save).map_err(|e| format!("{}: {e}", o.save.display()))?;
            let save = SaveGame::parse(&bytes).map_err(|e| format!("{}: {e}", o.save.display()))?;
            prof::mark("save");
            Some(save)
        }
    };
    let tables = ig2_rules::Rules::from_install(&install)?;
    prof::mark("tables");
    Ok(Loaded { install, rules, tech_defaults, volatile, save, tables })
}

/// The session's game: `--new-campaign`'s start (its intro queued), else the save.
/// Takes [`Loaded`]'s parts: the window keeps the rules for the whole process.
pub fn start_world<'r>(o: &Options, install: &Install, save: Option<&SaveGame>, rules: &'r ig2_sim::game::GameRules, tech_defaults: &[u8], volatile: &[(u32, Vec<u8>)]) -> Result<world::World<'r>, String> {
    Ok(match (&o.new_campaign, save) {
        (Some(c), _) => {
            let mut w = world::World::new_game(new_game::campaign(install, c, rules)?);
            w.campaign_intro();
            w
        }
        (None, Some(s)) => {
            world::check_kinds(&ig2_sim::save::SaveState::from_save(s, tech_defaults), rules)?;
            world::World::load(s, rules, tech_defaults, volatile)
        }
        // The main menu without the default save: campaign 1's start stands in until the player picks a game. It is
        // not a started campaign: no start voice (it would replace the title's menu music) and no queued clips.
        (None, None) if o.main_menu => {
            let mut w = world::World::new_game(new_game::campaign(install, &new_game::parse_campaign("1")?, rules)?);
            w.start_voice = None;
            w.videos.clear();
            w
        }
        (None, None) => return Err("no game: --save or --new-campaign".into()),
    })
}

/// A float chunk of the session's save (0 without one or for a new game).
pub fn save_f32(save: Option<&SaveGame>, n: &str) -> f32 {
    save.and_then(|s| s.chunk(n)).and_then(|b| b.get(..4)).map_or(0.0, |b| f32::from_le_bytes(b.try_into().unwrap()))
}

/// The install's folder (`ig2_rules::install`: `IG2_INSTALL_DIR`, the folder remembered in the settings file, the GOG
/// registry and default folders); one found otherwise than remembered is remembered for the next start.
pub fn install_root() -> Result<PathBuf, Vec<(ig2_rules::install::Candidate, ig2_rules::install::Verdict)>> {
    // The files the page handed over (ADR 0047).
    #[cfg(target_arch = "wasm32")]
    return Ok(PathBuf::from(web::ROOT));
    #[cfg(not(target_arch = "wasm32"))]
    install_on_disk()
}

#[cfg(not(target_arch = "wasm32"))]
fn install_on_disk() -> Result<PathBuf, Vec<(ig2_rules::install::Candidate, ig2_rules::install::Verdict)>> {
    use ig2_rules::install::Source;
    let settings = ig2_formats::options::Options::load();
    let remembered = settings.get(setup::INSTALL_KEY).filter(|s| !s.is_empty()).map(PathBuf::from);
    let found = ig2_rules::install::find(remembered.as_deref())?;
    if matches!(found.source, Source::Registry | Source::DefaultFolder | Source::Steam | Source::BesideRemake) {
        if let Err(e) = ig2_formats::options::Options::store_own(&[(setup::INSTALL_KEY, &found.path.to_string_lossy())]) {
            eprintln!("ig2-client: remembering the install: {e}");
        }
    }
    Ok(found.path)
}

/// The install ([`install_root`]) in the texts' language.
pub fn open_install(o: &Options) -> Result<Install, String> {
    let root = install_root().map_err(|tried| {
        let places: Vec<String> = tried.iter().map(|(c, v)| format!("{} ({}): {}", c.path.display(), c.source.label(), v.describe())).collect();
        format!("no Imperium Galactica II install found; set IG2_INSTALL_DIR to its folder (looked in: {})", places.join("; "))
    })?;
    #[cfg(not(target_arch = "wasm32"))]
    let files = std::sync::Arc::new(ig2_formats::vfs::Disk);
    #[cfg(target_arch = "wasm32")]
    let files = web::files();
    let install = Install::open_from(files, &root, language(o, &root), enabled_mods(o)).map_err(|e| e.to_string())?;
    mods_page::set_loaded(&install);
    for m in install.mods() {
        eprintln!("ig2-client: mod {} ({} files)", m.name, install.overrides().iter().filter(|f| f.mod_name == m.name).count());
    }
    for (m, _) in install.rule_patches().unwrap_or_default() {
        eprintln!("ig2-client: mod {m}: rules.toml");
    }
    for (m, f, _) in install.text_patches().unwrap_or_default() {
        eprintln!("ig2-client: mod {m}: {f}");
    }
    for (m, _) in install.story_files().unwrap_or_default() {
        eprintln!("ig2-client: mod {m}: {}", ig2_formats::vfs::STORY_FILE);
    }
    for (m, _) in install.visual_files().unwrap_or_default() {
        eprintln!("ig2-client: mod {m}: {}", ig2_formats::visuals::VISUALS_FILE);
    }
    for (m, _) in install.effect_files().unwrap_or_default() {
        eprintln!("ig2-client: mod {m}: {}", ig2_formats::effects::EFFECTS_FILE);
    }
    visuals::load(&install);
    tr::set_game(install.lang());
    Ok(install)
}

/// The mods to load (ADR 0044 §2): `--mod` names, else `mods/enabled.txt`'s, found in the mods folders (ADR 0068 §1);
/// a missing or broken one is reported and skipped.
fn enabled_mods(o: &Options) -> Vec<ig2_formats::vfs::Mod> {
    mods_page::GIVEN.store(o.mods.is_some(), std::sync::atomic::Ordering::Relaxed);
    if o.mods.is_none() {
        ig2_formats::vfs::Mod::prune_enabled();
    }
    let (mods, missing) = ig2_formats::vfs::Mod::enabled(o.mods.clone());
    for (n, why) in missing {
        eprintln!("ig2-client: mod {n} not loaded: {why}");
    }
    // A mod the Mods page would refuse (ADR 0086 §2) isn't loaded either, nor then the mods that need it.
    let mut mods = mods;
    loop {
        let infos: Vec<_> = mods.iter().map(|m| m.info().unwrap_or_default()).collect();
        let ids: Vec<_> = mods.iter().zip(&infos).map(|(m, i)| (i.id_or(&m.name), i)).collect();
        let refused = ig2_formats::vfs::refusals(&ids, version());
        if refused.iter().all(Option::is_none) {
            return mods;
        }
        for (m, why) in mods.iter().zip(&refused) {
            if let Some(why) = why {
                eprintln!("ig2-client: mod {} not loaded: it {why}", m.name);
            }
        }
        let mut keep = refused.iter().map(Option::is_none);
        mods.retain(|_| keep.next().unwrap_or(true));
    }
}

/// The enabled mods' fingerprint for the multiplayer room (`ig2_net::session::mods_fingerprint`): the override files
/// but a pack's pictures and models (only drawn, ADR 0054 §7) and sound and music files (only heard, ADR 0091 §3),
/// each `rules.toml` as `rules.toml#<k>` in the order they apply (ADR 0044 §9), each text patch as `texts.<lang>.toml#<k>`
/// likewise (§13) and each `stories.toml` as `stories.toml#<k>` in the order they run (ADR 0061 §6); a
/// `kind = "visual"` mod's files are left out as a pack's are (ADR 0086 §2), its patches not; `None` without mods.
pub fn mods_fingerprint(install: &Install) -> Option<[u8; 32]> {
    let visual: Vec<&str> = install.mods().iter().filter(|m| m.info().is_ok_and(|i| i.kind == ig2_formats::vfs::ModKind::Visual)).map(|m| m.name.as_str()).collect();
    let mut files: Vec<(String, Vec<u8>)> = install.overrides().iter().filter(|f| !f.path.starts_with(upscale::PACK_DIR) && ig2_formats::sound::stem(f.path).is_none() && !visual.contains(&f.mod_name)).map(|f| (f.path.to_owned(), install.read_file(f.file).unwrap_or_default())).collect();
    files.extend(install.rule_patches().unwrap_or_default().into_iter().enumerate().map(|(k, (_, b))| (format!("rules.toml#{k}"), b)));
    files.extend(install.text_patches().unwrap_or_default().into_iter().enumerate().map(|(k, (_, f, b))| (format!("{f}#{k}"), b)));
    files.extend(install.story_files().unwrap_or_default().into_iter().enumerate().map(|(k, (_, b))| (format!("{}#{k}", ig2_formats::vfs::STORY_FILE), b)));
    ig2_net::session::mods_fingerprint(files.iter().map(|(p, b)| (p.as_str(), b.as_slice())))
}

/// The texts' language: [`forced_language`], else the settings file's Language row (ADR 0031), else what the GOG exe
/// would run in (`ig2.settings`' `language=`, a `locale.txt`, the system locale).
fn language(o: &Options, root: &std::path::Path) -> Lang {
    forced_language(o)
        .or_else(|| display::language(&ig2_formats::options::Options::load()))
        .unwrap_or_else(|| ig2_formats::locale::exe_language(root).0)
}

/// `--lang`, else `IG2_LANG`: over the Language row, which is greyed then.
pub fn forced_language(o: &Options) -> Option<Lang> {
    o.lang.or_else(|| std::env::var("IG2_LANG").ok().and_then(|c| Lang::from_code(&c)))
}

fn info(o: &Options) -> Result<(), String> {
    let l = load(o)?;
    let mut w = start_world(o, &l.install, l.save.as_ref(), &l.rules, &l.tech_defaults, &l.volatile)?;
    w.set_speed(o.speed);
    // `--colony P`: the ticks run with P's colony screen up (its ground war's `WF::MI`/`WF::Refresh`, the dropships).
    w.game.sp_battles.colony = o.colony;
    for _ in 0..o.ticks {
        if o.colony.is_some() {
            for _ in 0..5 {
                w.game.colony_ui_tick();
            }
            // `StartGrWar` pauses; the player unpauses on the screen.
            w.game.set_pause(false, false);
        }
        w.tick();
        for e in w.realtime.drain(..) {
            println!("tick {}: {e:?}", w.curr.tick);
        }
        // DEBUG-113
        {
            let mut n = std::collections::BTreeMap::new();
            for (p, e) in std::mem::take(&mut w.ground_fx) {
                let k = format!("{e:?}");
                *n.entry(format!("{p}:{}", &k[..k.find(|c: char| !c.is_alphanumeric()).unwrap_or(k.len())])).or_insert(0) += 1;
            }
            let shots: usize = colony::ColonySnap::read(&w.game.state, o.colony.unwrap_or(0), &w.game.rules.side.colony).map_or(0, |c| c.shots.len());
            println!("DBG tick {} shots {shots} {n:?}", w.curr.tick);
        }
    }
    let s = &w.curr;
    let (y, m, d) = s.date();
    println!("tick {} date {y}-{m:02}-{d:02} human {} view {:?} orbit {}", s.tick, s.human, w.view, s.orbit);
    for p in &s.planets {
        let l = p.look;
        println!(
            "planet {:3} {:>16} ({:8.2}, {:8.2}) owner {:2} surface {} known {} | color {:08x} size {} star {} spin {} dist {} speed {}",
            p.index, p.name, p.pos[0], p.pos[1], p.owner, p.surface, p.known, l.color, l.size, l.star_size, l.spin, l.dist, l.speed
        );
    }
    if o.colony.is_some() {
        for p in &s.planets {
            if let Some(c) = colony::ColonySnap::read(&w.game.state, p.index, &w.game.rules.side.colony) {
                let vehicles = c.units.iter().filter(|u| u.flags & ig2_sim::ground::flag::TURRET == 0).count();
                if !c.buildings.is_empty() || !c.units.is_empty() {
                    println!("colony {:3} owner {:2} map {:2} surface {} | {} buildings, {} units ({vehicles} vehicles), {} shots, war {}", p.index, c.owner, c.map, c.surface, c.buildings.len(), c.units.len(), c.shots.len(), c.at_war);
                }
            }
        }
    }
    for f in &s.fleets {
        println!("fleet {:3} ({:8.3}, {:8.3}) owner {:2} visible {} order {} flags {:04x} target {:?}", f.slot, f.pos[0], f.pos[1], f.owner, f.visible, f.order, f.flags, f.target);
    }
    Ok(())
}

fn dump_pvr(path: &str, out: &std::path::Path) -> Result<(), String> {
    let install = open_install(&parse(&[])?)?;
    let img = assets::Image::load(&install, path)?;
    println!("{path}: {}x{}", img.width, img.height);
    assets::write_png(out, img.width, img.height, &img.rgba)
}

fn colony_check(map: &str, surface: &str) -> Result<(), String> {
    let install = open_install(&parse(&[])?)?;
    let (rules, _) = rules::load(&install)?;
    let map = map.parse().map_err(|_| "map: a number")?;
    colony::check(&install, &rules, map, surface.parse().map_err(|_| "surface: a number")?)
}

/// Waits for a wgpu request.
#[cfg(not(target_arch = "wasm32"))]
pub use pollster::block_on;

/// The browser never blocks: its window asks the GPU asynchronously, and the paths that would block (`--snapshot`, the
/// setup window) don't run there.
#[cfg(target_arch = "wasm32")]
pub fn block_on<F: std::future::Future>(_: F) -> F::Output {
    unreachable!("the browser build never blocks on the GPU")
}

/// The page starts the client through `web::start` once the install's files are in (web/main.js).
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    #[cfg(windows)]
    stdio::route();
    // A crash report needs the version and the call path: the default message has neither.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        eprintln!("openIG2 {}
{}", version(), std::backtrace::Backtrace::force_capture());
    }));
    prof::start();
    update::clean_start();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--snapshot") => match args.get(1) {
            // A still: the design kit's state changes are instant (ADR 0073).
            Some(out) => parse(&args[2..]).and_then(|o| {
                gui::ds::set_motion(false);
                render::snapshot(&o, std::path::Path::new(out))
            }),
            None => Err("usage: --snapshot <out.png> [options]".into()),
        },
        Some("--playthrough") => playthrough::main(&args[1..]),
        Some("--ui-gallery") => gui::ds::gallery::snapshot(&args[1..]),
        Some("--mp-host") => mp_lobby::headless_host(),
        Some("--info") => parse(&args[1..]).and_then(|o| info(&o)),
        Some("--version") => {
            println!("openIG2 {}", version());
            Ok(())
        }
        Some("--make-pack") => install_root()
            .map_err(|_| "no Imperium Galactica II install found; set IG2_INSTALL_DIR to its folder".to_string())
            .and_then(|root| {
                // The game's own files: a mod's replaced texture is not upscaled into the pack.
                let lang = language(&parse(&[])?, &root);
                Install::open_from(std::sync::Arc::new(ig2_formats::vfs::Disk), &root, lang, Vec::new()).map_err(|e| e.to_string())
            })
            .and_then(|install| pack_tool::main(&args[1..], &install)),
        Some("--colony-check") => match &args[1..] {
            [map, surface] => colony_check(map, surface),
            _ => Err("usage: --colony-check <map> <surface>".into()),
        },
        Some("--dump-pvr") => match &args[1..] {
            [path, out] => dump_pvr(path, std::path::Path::new(out)),
            _ => Err("usage: --dump-pvr <game-path.pvr> <out.png>".into()),
        },
        _ => parse(&args).and_then(|o| match install_root() {
            Ok(_) => window::run(o),
            Err(tried) => setup::run(tried),
        }),
    };
    if let Err(e) = result {
        eprintln!("ig2-client: {e}");
        std::process::exit(1);
    }
}
