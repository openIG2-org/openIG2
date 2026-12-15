# ADR 0095: the campaign cut-scenes the original ships but never plays

Date: 2026-12-11. Status: accepted. Implemented by `ig2-client::video` (`restored`, `Request::Restored`),
`ig2-client::world` (queued with the story's videos), `ig2-client::window::media` (dropped unless the option is on)
and `ig2-client::display` (the "Restored cut-scenes" row). ENHANCEMENTS row 584.

## Context
The install's `anim/mpeg4/` holds story cut-scenes no code path of the exe or the ELF plays
(`re/screens/video.md` §5.5): `wormhole.mp4` has no reference at all; `landing.mp4`, `disappear.mp4`,
`vonosugar.mp4` and `atvez40.mp4` have `s_anims.txt` keys that no `st_ShowAnim(_s(6, key))` call reaches. Players
notice them in the game folder and expect them to play. The classic client plays them nowhere, as the original.

## Decision
1. **An opt-in Remake row** "Restored cut-scenes" (`RestoredCutScenes`, Game tab, off by default): with it on, each
   clip plays before the story moment its `s_anims.txt` key and comment name (the key is a message id; "uzenet
   elott" = before the message), and `wormhole.mp4` when a story opens its wormhole, in the Solarian campaign
   only (the clip shows a Solarian ship). The table is in `re/screens/video.md` §5.5.
2. **Client side only**: the client reads the moments from the sim's story events (`StoryEvent::NewMessage`,
   `StoryEvent::Wormhole`); the sim, its state, its random draws, saves, replays and multiplayer lockstep are
   unchanged. The world queues them as `Request::Restored` beside the exe's videos and the window drops them while
   the option is off, so the setting takes effect at once, also in a loaded game.
3. **Moments for messages the script never sends** take the nearest message of the same story: `disappear.mp4`
   (message 8150) before 8151 and 8152, the two "fleet vanished" messages of story 815; `landing.mp4` (message 8110,
   "Food cargo delivered") before 8112, the one-time "continue shipping" message of the monthly deliveries (story
   850), not before every monthly delivery.
4. **`arriving.mp4` before the Kra'Hen campaign's Cha'Karg invasion** (story 832, message 8320): the clip shows
   the Cha'Karg fleet the Solarian storyline 560 introduces, and the Kra'Hen storyline 710's invasion has no clip.

## Rejected
- **`arriving.mp4` at its unused keys**: 5690, 6431 and 6432 belong to stories 569 and 643, which the script
  doesn't have.
- **`wormhole.mp4` outside the Solarian campaign**: it shows a Solarian ship.
- **`landing.mp4` at key 1674**: message 1674 belongs to a story the script doesn't have.
- **`tutorial.mp4` and the message loop clips**: no story moment for them; `tutorial.mp4` is a recorded
  touch-screen walkthrough, not a destroyer capturing a trader (story 913 only offers a destroyer on the market).
- **Playing them by default**: classic stays the exe (`CONTRIBUTING.md` → Deviations).
