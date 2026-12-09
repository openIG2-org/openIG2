# ADR 0094: an alliance victory outside the campaign

Date: 2026-12-09. Status: accepted. Implemented by `ig2-sim::game::death` (`Game::victory_check`), `ig2-sim::game`
(`Game::alliance_victory`), `ig2-net::galaxy` (`GalaxyOptions::alliance_victory`, lobby protocol 16),
`ig2-net::snapshot` (version 18) and `ig2-client::display` (the "Alliance victory" row). ENHANCEMENTS row 583.

## Context
`MegnyeresEllenoriz` (exe 0x53f8c0, `re/rules/diplomacy.md` §12.2) has two wins: no other empire alive (step 1,
every game), and no living empire that isn't an ally (step 2). Step 2 runs only in a single-player campaign
(`CampaignType` > 0). In a skirmish, a scenario or multiplayer an alliance can therefore never win: the allies have to
break their pact and fight each other to end the game.

## Decision
1. **A per-game switch** (`Game::alliance_victory`, off = the exe): with it on and no campaign running, step 2's test
   runs for every game: the own empire alive and every other living empire at level 5 (allied) towards it → won
   (`GameOver::Won`, the same end sequence as step 1). In a campaign nothing changes: the exe's step 2 runs as before.
2. **Each machine's own empire**: in multiplayer the test uses the peer's local empire (as step 1 does,
   `re/rules/multiplayer.md` §2 and `game-end.md`), so two allied humans both win on the same tick, and a human
   allied only with computer empires wins once every non-ally is dead. A dead or spectating player doesn't.
3. **No surrender story**: the last enemy's surrender (story 0x195) stays campaign-only; outside a campaign it has no
   story to run.
4. **Where it is set**: the Remake row "Alliance victory" (`AllianceVictory`, Game tab) for a new single-player game,
   the multiplayer room's "Alliance victory" option for the room's game. Kept in the game state, our saves and the
   lockstep hash; written only when on, so a game without it saves and hashes as version 17.

## Rejected
- **Dropping the gate for everyone**: Classic stays the exe's rules (`CONTRIBUTING.md` → Deviations).
- **Counting non-aggression pacts (level 4)**: the exe's step 2 counts only alliances.
