# ADR 0093: the auto-build mode a player's new colonies start with

Date: 2026-12-06. Status: accepted. Implemented by `ig2-sim::colony_side` (`new_colony_mode`, used by `transfer` and
`colonise`), `ig2-sim::game` (`Game::new_colony_autobuild`), `ig2-net::command` (`Command::NewColonyAutobuild`),
`ig2-net::snapshot` (version 17) and `ig2-client::display` (the "New colonies' auto-build" row). Row 582 of
`docs/ENHANCEMENTS.md`.

## Context
Every planet that changes hands, colonised or taken by conquest, diplomacy, battle or rebellion, gets auto-build
mode 1 (Civilian) and aggressiveness 2 (`BolygoElfoglal`, re/rules/colony-side.md §2 step 7, §5). A player who
builds by hand has to switch each new colony to "None" in its auto-build menu, or Civilian buildings are bought
for it with the colony pool's money.

## Decision
1. **A "New colonies' auto-build" row** (`NewColonyAutoBuild`, Game tab): Classic (the default) or one of the
   colony menu's modes 0..=8 (None, Civilian, Production, …, Trade; the names follow the menu's `txt17` 5/30..=38).
2. **Per empire, as an order**: the client sends the choice (`Command::NewColonyAutobuild`, stored as `m + 1` for
   mode `m`, 0 = classic) when a game starts or loads and when the row is set in a game, so it works the same in
   multiplayer and replays; each human has their own. Kept in the game state (`Game::new_colony_autobuild`), in our
   saves and the lockstep hash. Encoded only when set: a game without a choice saves and hashes exactly as
   version 16, so older saves, replays and the classic hashes stay unchanged.
3. **What it changes**: a planet a human empire takes over starts with the chosen mode instead of 1; the
   aggressiveness stays 2 (mode 0 alone stops the autobuild, §6.1), so picking a mode later in the colony's menu
   works as in the original. A mode past the race's menu (race 5 offers 0..=6) gives the original's 1. Computer
   empires are untouched.

## Rejected
- **A save-only or new-game-only setting** (like the computer empires' row): the choice is a player's habit, not
  a property of the galaxy; applying it to the running game is what the player expects from the Game tab.
- **Setting the aggressiveness to 0 for "None"**: a later mode pick in the colony menu would then stay inert.
