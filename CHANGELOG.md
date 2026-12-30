# Changelog

What changed in each version. Versions are MAJOR.MINOR.N (docs/VERSIONING.md).

## 0.7 — Playable 1.0 (in progress)
Getting the game from "every part works" to "a player can install it and play it through".

### Campaign and gameplay
- All three campaigns play through to their endings, campaign 2's own ending included: story spy missions, story offers, the story icons (wormhole, virus alert, gigabomb) and the attack on the story planet work as in the original.
- The galaxy map draws the Kra'Hen campaign's forbidden zone, the wobbling triangle where fleets vanish, as the original does.
- The planet information view shows the planet's space stations circling it, flying in as you zoom in, with the design name on hover and the sale menu on click.
- Single player: a planet invaded in real time is fought out on its colony screen, with dropships setting the tanks down and the original's sounds, explosions, tracers, smoke, debris and collapsing buildings; the rest of the galaxy pauses meanwhile, and losing every tank no longer leaves the fleet stuck.
- Ground war: with Enhanced battle effects the shots' flashes and trails no longer vanish under the smoke a few seconds into the fight.
- Colony view: fortresses can be selected again by clicking them, and repaired, demolished or switched off; tanks and turrets that appear during a fight can be picked and show their selection rings.
- Ground war: explosion debris from a finished battle no longer flies again every time the planet view opens; it falls, fades and is gone (old saves clear it after one more flight).
- Colony view: a selected tank's info shows its damage bar, firing range and the mines or strikes it has left, as in the original.
- Colony screen: a planet you can't see into (no satellite or spy) no longer shows its buildings' chimney and damage smoke or a ruin's collapsing building.
- Ground war: the defending tanks stand on the ground when an invasion starts instead of hovering above it.
- Space battles: ships obey orders however the battle is started, the retreat button works (losing computer fleets retreat too), and the "simulate" and "overrun" options change how battles are fought.
- The tutorial locks input as the original does and its chapters play through (chapter 4 up to its ground battle).
- Custom game: set the galaxy's planet count and seed and, per empire, the race, name, money, technology, start planets, computer level, aggressiveness and start relation; a map of the galaxy lets you pick your start star.
- "Computer empires: Enhanced" (for new games and multiplayer rooms): the computer empires expand, research and build up better, gather fleets before striking, invade only with enough troops, defend their colonies, make peace and pacts, and no longer gang up on empires they have never met; Classic plays as the original.
- Enhanced computer empires no longer stack factories or labs on a planet that has no workers or power for them.
- Enhanced computer empires no longer break a cease-fire or a fresh peace by joining a war together, offer alliances only against an enemy both fight, and write to you at most every 300 days (90 at war), and only once you have met them.
- Auto research: three switches on the research screen (ships, buildings, tanks) let an idle research slot pick its next project.
- Quick save (F12) and quick load (Shift+F12), autosaves every 10, 30 or 90 game days, fleet groups (Ctrl+1…9, Alt+1…9), and an optional starmap camera with wheel zoom and W/A/S/D.
- Every game records a replay you can watch from the main menu; after a win or a loss a statistics screen shows how the game went, History lists every finished game, and a won scenario can take your name into its high-score table.
- Messages: an event log with filters and search; urgent messages open at once; errors and the campaign's info lines show on the message line as in the original.
- "Campaign story: Enhanced" starts the besieging fleets of one story episode at their planet instead of the far corner of the map.
- New games name the starting ship designs and technologies in the game's language instead of Hungarian.
- An empire you first meet through a planet changing hands (captured, colonised or rebelling) now shows the "new empire" message and joins the diplomacy screen (#112).
- Fleets the story always shows, like Professor Zaschkin's ship in the capture mission, now appear on the starmap and minimap anywhere, not only inside radar range, and can be intercepted (#117).
- A mod's added ship hull now shows its 3D model in the ship designer (with the right parts to fit), and its research entry shows the original hull's ship in your race's look instead of another race's ship (#115).
- New option "New colonies' auto-build" (Game tab): choose which auto-build mode every planet you take over starts with (colonised, conquered, won by diplomacy or in battle, or rebelled to you), instead of always Civilian; it works in multiplayer too (#136).
- New option "Alliance victory" (Game tab, and a row in the multiplayer room): outside a campaign, you win when every other living empire is your ally, instead of having to fight your allies to end the game.
- New option "Restored cut-scenes" (Game tab): five campaign videos that ship with the original game but never play (the wormhole opening, the vanishing fleet in the triangle, the food shipments, the captured Solarian ship, the defenders lured away) now play at their moments in the story. The wormhole opening plays only in the Solarian campaign (it shows a Solarian ship), and the Kra'Hen campaign's Cha'Karg invasion now opens with the Cha'Karg fleet clip.
- Space battles: torpedoes, rockets and bombs fly at the original game's size (they were drawn about three and a half times too large), and Enhanced battle effects no longer wrap them in a glowing ball.
- Hired mercenaries, the campaign's story fleets and the travelling merchant's special ship offers now bring their real designs (a heavy battleship is no longer a lone destroyer) (#116).

### Multiplayer
- Internet games work out of the box: the project's relay server is the default, rooms can be private with a join code or on a public list, and hosting asks your router to open the game port; you can also run your own relay server (a Docker image is published).
- The game runs at the single-player pace, your own orders show at once, and each player's input delay follows their own connection (none on a LAN); fleets glide instead of jumping.
- A player who drops, leaves or is kicked is replaced by the computer and gets the empire back on rejoining; a saved game can be resumed without every player; defeated players can stay to watch, and others can join a running game to watch.
- The room: a card per empire, computer difficulty per seat, the Custom game settings, "Start anyway", the original's game modes (`story 1001` etc. in the chat) and optional space-battle formations.
- Mods in the room: a refused player is told which mods are missing or differ, and "Download and join" installs them and joins again.
- Games stay in step and running: battle ends, videos, Options and Help no longer stall anyone, you can't give orders to other players' fleets and planets, and a misbehaving player is dropped without stalling the game.
- Discord Rich Presence shows what you are doing, and a host's open room has a Join button for friends.
- The multiplayer pages fit at any UI scale: the panels no longer run over the Back, Host game and room footer buttons, and a column taller than the window scrolls.
- The trade, diplomacy and spy pages fit at any UI scale: the Buy plate, message panel, statue arrows and skill buttons no longer cover or touch each other, nothing runs under Exit, and a tall agent card scrolls.
- The modern Custom game, Information and Help pages fit at a larger UI scale: the empires table and the map keep their size on a narrow page (the page scrolls), the Information screen scrolls with the mouse wheel when the window is too short and keeps its list, charts and Exit button apart, and Help shows a scroll bar when its topics don't fit.
- Joining a multiplayer room shows what is happening: connect errors and refusals now appear on the connection page, "Connecting..." and "Waiting for the host..." count the seconds and can be stopped (Esc too, giving up after a minute), the room list shows each host's name and a state (open, full, in game, incompatible, password), and selecting a room turns Host game into Join (double-click joins too).
- The research and design pages fit at a large UI scale (150-200 %): the research categories scroll sideways with the mouse wheel and the Exit button stays on screen, and the design page's data panel no longer covers the blueprint list.

### Screens and controls
- Starmap: the planet's long info and the starmap menus answer the right button like the original; the tanks button and a right click on the info box now work from the long info, the production button shows only on your own planet, the station sale menu answers over its whole line, and the modern production view's design list picks on release.
- Starmap: another empire's fleet shows its ships and vehicles in the short info once your radar reaches level 2, and its speed at level 3, as the original does (classic and modern interface).
- Modern interface (Options, Interface; on by default; one switch for every screen): the starmap, colony, production, research, ship design, information, messages, diplomacy, spy and trade screens, the fleet and transfer panels and the space battle are redrawn with the same functions and keys; Classic keeps the original's screens.
- Modern menus: the main menu, new game with race portraits, the pause menu with a save and load page, help with search, the end-of-game screen, and pages for multiplayer, the tutorial, replays and scenarios.
- Settings in seven tabs, with key rebinding, a separate voice volume, extra game speeds, a language choice, display modes (window, borderless, fullscreen, resolution, vsync, 4:3 letterbox) and a UI scale from 50 to 200 %.
- The modern screens open and close with short fades and slides, use one line-icon set, show tooltips at once and have animated pointers.
- Many fixes to the modern screens reported by players: the ship designer's popups (new, sale, refit) are as wide as their longest row, so the refit cost is no longer cut; blueprint selection on the design screen, the research list's height, the colony's building chooser, tabs and zoom, the main menu's Back and Load pages, and the production tooltips.
- Modern research screen: the tech models can be clicked and grabbed, and the labs show their tooltips. Modern design screen: the popups and pod tech lists pick on the release of a held button, the design list follows a drag, and a press off the panels picks a pod on the hull.
- Text fields take the usual editing keys: select with Shift, jump by word with Ctrl, copy, cut, paste and undo, and a mouse press, drag or double click places the caret or selects; pasting works in the browser too. The mods browser search and the custom game's seed and empire names take them as well, and their caret can now move.
- Accessibility: subtitles for spoken messages and colour-blind empire colours.
- Closer to the original: the starmap's wormhole and rally arrows, radar zones, info lines and timings, the spy screen's lists, the space battle's radar and retreat box, and the colony's building pick.
- Optional fixes for small quirks of the original (clean name entry, models inside their boxes, centred Exit labels, Hungarian articles, title music with the intro).
- Hungarian: the remake's own menus and notices are translated and read more naturally.

### Graphics, options and mods
- Graphics options: anti-aliasing, per-pixel lighting, soft colony shadows, glow, smooth glows, sharp text and UI on 1440p and 4K, texture upscaling (2x or 4x) and richer battle effects; all off keeps the original's look.
- Mods: drop a zip into the `mods` folder and switch it on in the Mods page, or install, update and remove mods with their dependencies from the Browse tab; a broken mod no longer stops the game.
- Mods can give 3D models as glTF binary files (`.glb`) in place of the game's own model files, at the model's path or under `hires`; models made in Blender bring their own pictures and sit at the size of the model they replace (guide: "Models from Blender").
- `openIG2-check --mod` holds a mod's 3D models against the originals they replace (missing named parts, parts that no longer animate, odd proportions), and the modding guide lists which models to keep and which to make first.
- Mods: technologies a mod adds start unresearched in a generated galaxy, whatever technology level is picked.
- Mods: an equipment pod can take any number of fitting technologies, so a mod can add more than five new missiles or bombs.
- Mods: fighters built on a mod's added fighter hull fire the original hull's weapon in space battles instead of closing the game (#137).
- Apply in the Mods page loads the changed mods at once from the main menu, with no restart.
- Modders: `openIG2-check --new-mod FOLDER` (or New mod on the Mods page) writes a ready, commented mod to start from; with `--mod-dev` a folder mod's changed textures, sounds, texts and look files reload in the running game within a second, and rules, stories and data say "Changed, Apply to reload".
- Mods can change rule values, texts, textures and sounds, and add techs, buildings, ship hulls, weapons, parts, tanks, races, planet types and their own stories; computer empires, saves and multiplayer games use them.
- Mod sounds, voices and music can be Ogg Vorbis, FLAC or WAV files; a mod's added buildings and weapons can have their own sounds, and its `music/` files join the in-game and battle music.
- A mod's new ship hull can have its own equipment slots (`slots` in `[[hulls.new]]`), for example a destroyer with two rocket slots instead of its lasers; the designer, the battle and computer empires use them.
- Visual mods (`visuals.toml`) can switch on smoother edges, per-pixel lighting on every 3D model, soft shadows, scene glow and planet halos; they change only the look, so they work in multiplayer with players who don't have them.
- Visual mods can give the starmap more and deeper stars and finer clouds, rays in each system star's own colour, a darkened night side and cloud shadows on planets, and engine trails behind moving fleets (`[starmap]` in `visuals.toml`; all off by default). Two more keys add finer wisps, filaments and dust over the sky's nebulae and soft structure inside each galaxy cloud, fixed to the sky and moving with the clouds.
- `openIG2 --make-pack` makes a sharper texture pack from your own install (a few minutes; it stays on your computer): a learned upscaler for scene textures, an edge-keeping one for interface art.
- `openIG2 --make-pack` now upscales pictures with a higher-quality model by default (`--fast` keeps the compact one), keeps every picture's colours true to the original, draws tiled textures without seams and checks the free disk space first (`--only pictures` makes one stage).
- The HD pack now also makes sharper videos and talking heads (`--only videos`, `--only heads`): same timing, sound and colours as the original, played in its place when the pack is enabled.
- A mod's `visuals.toml` `[models]` rounds ships, buildings and vehicles (`smooth = 0..2`, hard edges and panel lines kept) and, with `normal_maps = true` and per-pixel lighting, shows surface relief under the light from maps that `openIG2 --make-pack --only maps` makes from your own install.
- `openIG2 --make-pack --only font` makes a sharp font from the original's glyphs (under a second); a mod's `visuals.toml` with `[text] sdf_font = true` then draws all in-game text from it, crisp at any window size and UI scale, with the original's widths, baselines and colours.
- `openIG2 --make-pack --smooth` adds in-between frames to the HD videos and talking heads, so they play twice as smoothly; timing and sound stay as in the original.
- Texture upscaling uses much less video memory and memory (each install picture is uploaded once and shared between screens; the planets' pictures are no longer uploaded again at every space battle) and starts faster; with vsync on, the pointer follows the hand one frame sooner; after a resize or a fullscreen switch the old window size's buffers are freed at once, and a minimised window no longer draws at full speed.
- Effect mods (`effects.toml`) can replace the space battle's and ground war's blasts, hits, shield flashes, smoke, engine glows and shot trails with their own particles and pictures; like look mods they work in multiplayer with players who don't have them.
- Effect mods can also replace the space battle's fire balls and the ground war's hit and blast flashes: with the original's own animation drawn smoothly, or with their own particles and animated pictures.
- A visual mod can also give the space battle soft shadows of the ships on each other and on the planet, and light the hulls from explosions and flying shots.
- For mod makers: a "Your first mod" guide, mod metadata (version, dependencies, conflicts), and `openIG2-check` to check and package a mod.
- For mod makers: the index entry `openIG2-check --package` writes now passes the mod index's check as it is (a look-only mod's `kind`, no empty `depends` or `conflicts`).
- The "openIG2 Remaster: look" mod (0.1.2, on the Mods page) now switches on the richer starmap (more stars, finer nebulae, star rays, night sides, fleet trails) and the battle's ship shadows and blast light; it needs this version or newer.

### Install, updates and platforms
- The game finds GOG and Steam installs by itself, checks them, and accepts a game folder dropped onto its window when it finds none.
- Builds for Windows, 64-bit Linux and Apple Silicon Macs; the game is now `openIG2.exe` (`./openIG2` elsewhere) with its own icons.
- Browser version: hosting a multiplayer game works too: the room shows a join code, and browser and desktop players join it through the relay server, which now also tells every player its internet address, so games across different homes connect more often.
- Browser and desktop players in the same multiplayer game now play smoothly: messages no longer wait, the input delay adapts to the connection, a minimized or hidden window keeps the game running so the others don't get "Slow connection!", and the browser joins faster.
- Browser version: single player with saves, multiplayer through a relay server, and videos; a server can host it with the game files, which download only for the chosen language, and the website has a "Play online" button.
- The game checks for a newer openIG2 at start; on Windows "Update and restart" installs it, keeping settings, saves and mods (Options, Game turns the check off).
- The game starts about three times faster, shows no white window or console window while loading, and keeps a log with crash details for bug reports.

### Fixes
- Mods: added space weapons sit in their original's group button of the weapon bar and follow its on/off, jamming, decoy and chain-lightning behaviour; added hulls show their original's race model and tank skin in the starmap fleet, transfer and production views; a new ship tech whose category is full takes a free field in the next one, so several mods load together.
- Colony view and ground battles: the sky behind the landscape shows again instead of a black void.
- Mods: a new ship whose tech has no `like` also moves to the next ship category when its own is full, so two mods that add ships and torpedoes load in either order.
- The window's mouse pointer no longer shows as a stale enlarged pointer in the corner on DisplayLink docking stations.
- Multiplayer in the browser works on a page served over HTTPS: it reaches the relay server over HTTPS (behind the server's TLS proxy), and the relay server counts its limits per player behind that proxy.
- Entering planets and space battles over and over no longer crashes with "Not enough memory left".
- A defence building under construction (turret, fortress) no longer shows its finished guns on the scaffolding or throws the finished building's shadow over its ground plate.
- Idle buildings in your colonies now show the original's floating marker: a lightning bolt without energy, a figure without workers, a cross when switched off.
- The galaxy simulation and the modern interface do less work every frame, and a ground war no longer stutters when a building falls.
- Fixed: a crash in campaign 1, a black screen after minimising, the spy screen's buttons, a desync after garrisons entered a battle, and a crash from a malformed diplomacy message.
- Fleet splitting, single clicks on the production buttons, the messages screen's list and the credits video work again.
- A mod deleted from the mods folder is dropped from the enabled list at start instead of leaving the Mods page stuck.
- The browser version no longer freezes on the Mods page's Browse tab; its multiplayer offers only internet games through the fixed relay server, without the relay field and port mapping.
- The automatic updater installs releases again (it stopped at the bundle's `models` folder). In the browser version Ctrl+V pastes a join code and the copy button copies it.
- The modern end-of-game statistics page answers mouse clicks on the graph's tabs and Continue, the right button goes Back again, and the graph is taller.
- The quit and exit confirmations are no longer dimmed along with the screen behind them.
- The browser version draws 3D models again (ships, asteroids, planets): the browser had rejected the model shader since the detailed starmap background came in.

## 0.6 — Fixes against the original
Every known difference from the original was sorted into fix, enhanced option or keep, and most fixes were made.

- Global input as in the original: function keys, key repeat, the top bar's pause, speed and message line on every
  screen, and the right button acting like the left on buttons.
- The game's own pointer and tooltips on every screen.
- Starmap, colony, ground war, space battle, design, options, trade, research, diplomacy, info, messages and spy
  screens take keys and clicks the way the original does.
- Looks: material transparency, levels of detail, environment mapping, panel and planet lighting, shield rings,
  cloud shells; colonies get construction scaffolding, snow and rain, and building smoke.
- The tutorial is fully wired: all five chapters, their gates and effects match the original.
- The campaign's stories run inside the game's own tick.
- Fixes from play testing: starmap right-click, Shift waypoint chains, hidden unseen planets, the speed button
  after an automatic slow-down.
- Multiplayer: chat, host commands to kick players, host-controlled pause and speed, saves resumed from the room,
  a new host taking over when the host leaves, renames shared with every player.
- Faster simulation ticks and screen drawing.
- Deliberate differences are documented: a live game behind overlay screens, kept behaviours, one language.

## 0.5 — Multiplayer playable
Multiplayer games can be set up and played from the client.

- A connection page and a game room with the original's room rules; the generated galaxy is built on every
  machine.
- Real-time battles in multiplayer stay in step, with session rules for drops and rejoin.
- Sessions survive problems: drop grace, rejoin and admission after the start, desync resync, pause, keep-alive,
  host migration.
- Multiplayer saves.
- For contributors: lockstep commands with a state hash, QUIC transport, LAN discovery and optional port mapping.

## 0.4 — Input and feel
The screens are checked against the original's input and at modern window sizes.

- Keys and hot-spots of every screen audited against the original's keyboard handlers, with fixes.
- Every screen checked at 16:9, 21:9, 4K and 5:4: 2D stays in the centred 4:3 frame, 3D scenes and backgrounds
  span the full width, narrower windows are letterboxed.
- Wireframe lines are one output pixel wide at every resolution.

## 0.3 — Every screen
The remaining screens arrive and every screen is compared with captures of the original.

- The tutorial overlay: the tutorial runs beside the game with its text window.
- The help screen with its topic list, pictures and scrolling; the credits with the remaster's text overlay.
- The high-score table.
- AI and story merchant ships get their proper design names.
- A comparison of every screen against captures of the original.

## 0.2 — Playable start to finish
A game can be started from the main menu and played to its end.

- New games: campaign, scenario, multiplayer galaxy, skirmish and tutorial starts, identical to the original's.
- Main menu: title, ring menus, race and difficulty, scenario and skirmish setup, name entry, exit animation.
- Options: settings, save and load slots, quit.
- Space battles on screen: camera, orders, formations, fighters, effects, sounds.
- The ground war on the colony screen: unit selection, orders, landing, camera, voices.
- Ship design with hulls, pods and tech models; the trade screen with purchases.
- The starmap's fleet and vehicle panels; the colony's planet info mode; answers to messages.
- Audio: music selection and crossfade, every screen's sounds, speech with ducking, alien voices.
- Video: the remaster's MP4 videos (title, campaign intros, story clips, endings, message heads).
- Game end: victory and defeat, the end videos by race, then the main menu.

## 0.1 — Foundations and the campaign
The game's data and rules are understood and the whole simulation runs.

- Readers for the game's files: containers, textures, models, colony maps, scenarios, texts, dialogue, story data
  and original save games. Rule values are read from your own `ig2.exe`; nothing from the game is shipped.
- The whole simulation, checked tick for tick against recordings of the original: colonies, production,
  research, fleets and radar, trade, info and messages.
- Diplomacy, espionage and the AI empires.
- Space and ground battles, auto-resolved and real-time, with the ground AI.
- Every campaign script and the story engine: storylines, random stories, fables, the multiplayer game modes and
  the tutorial's script interpreter.
- The first client screens: starmap, colony, research, diplomacy, spy, info and messages, drawn and lit like the
  original.
- The remaster's widescreen rule and a shared screen kit.
- For contributors: a capture-comparison tool and a sound tracer for checking the client against the original.
