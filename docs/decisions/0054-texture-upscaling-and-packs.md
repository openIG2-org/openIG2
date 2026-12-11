# ADR 0054: texture upscaling and high-resolution packs

Date: 2026-11-01. Status: accepted. Implemented by `ig2-client::upscale` (the filters, the pack lookup, the cache),
`ig2-client::assets` (`Image::hires`), `ig2-client::render` (the upload's mip chain), `ig2-client::scene` (pack
models), `ig2-client::display` (the "Texture upscaling" row) and `ig2-client::pack_tool` with `ig2-client::learned` (`--make-pack`, §8).

## Context
The install's textures (re/formats/pvr.md) are 64 to 1024 texels a side, made for 800 × 600; at 1440p and 4K every
picture and model texture is magnified two to five times and blurs. The project ships no graphics (ADR 0001, the
2026-11-01 decision in `docs/ENHANCEMENTS.md`), so better textures can only come from the player's own install, by a
filter at load, or from packs players make and drop into `mods/` (ADR 0044).

Every install texture the client draws goes through `Image::load` (decode → RGBA8 + the PVR's own levels) and
`Renderer::add_texture` (upload with a mip chain). Sprites address textures with normalised UVs (`Instance::uv`) and
meshes with the model's UVs times the PVR's `uv_mul`, and the shaders read the texel size from the bound texture
(`textureDimensions`), so a bound texture of another size draws in the same place. What must stay the original's is
the image's own size and pixels: screens lay out with `Image::width/height` (the pointer, the help pictures, the
info globes), and some read pixels (hit masks, the charset).

## Decision
1. **A "Texture upscaling" row** (`TextureUpscale`, Display group; values Off / 2x / 4x; `--upscale 2|4` for one
   run). Off by default: nothing is filtered and the 800 × 600 captures and snapshots are the exe's. A change applies
   to the textures a screen loads from then on (opening a screen again, or the next start, picks it up).
2. **The image keeps its size**: `Image` gains `hires`, the pixels the renderer uploads instead of `rgba` (another
   size, any aspect); `width`, `height`, `rgba` and `mips` stay the file's, so layout and pixel reads don't change.
   The renderer uploads `hires` as level 0 and box-filters it down; an upscaled level reaches the image's own size
   after one or two halvings and that level is the original's pixels, followed by the PVR's own levels (the
   alpha-tested scaffolding keeps its stored levels, re/formats/pvr.md). A pack's picture is box-filtered all the
   way down. A `hires` larger than the device's limit is dropped (the original is uploaded).
3. **Two filters, chosen by the picture**: flat-colour art (at least 40 % of horizontally adjacent opaque texels
   exactly equal: interface pictures, icons, masks) is scaled with xBRZ (the `xbrz-rs` crate, GPL-3.0-only, which
   AGPL-3.0 §13 allows combining with), which keeps edges and turns staircases into lines; everything else (the
   rendered pictures, model and planet textures: a few equal neighbours) is scaled Catmull-Rom on premultiplied
   colour, which is smooth and never brings a transparent texel's colour into the edge. The factor drops from 4 to 2,
   then to none, so that no side exceeds 4096 texels. The font atlas is never filtered (`Image::load_original`, ADR
   0046 sharpens it in the shader).
4. **Cache**: the filtered pictures are kept in memory per (path, factor) and shared between screens; the cache is
   emptied when it passes 256 MiB. Nothing is written to disk: the filter runs on load only for pictures a screen
   draws, and the cache never reaches the repository or the install.
5. **Texture packs**: an enabled mod's `hires/` folder holds pictures by game path, at any size:
   `mods/<name>/hires/dataraw/textures/colony/foo_bmp.png` (or the same name with `.pvr`) replaces how
   `dataraw/textures/colony/foo_bmp.pvr` is drawn. The original still decides the size, the `uv_mul` and the pixels
   read, so a pack picture of any resolution or aspect draws in the original's place. A pack picture wins over the
   filter. A plain ADR 0044 override (`mods/<name>/dataraw/…`) still replaces the file itself, size included.
6. **Model packs**: `mods/<name>/hires/dataraw/vector/colony/<stem>.xv` is drawn instead of the install's
   `<stem>.xv` (buildings, and any other model loaded by name), its root's half-extents scaled uniformly so that the
   largest equals the original's: `AddToScene` already sizes a model by its own box, and `AddToSceneGenesis`
   (absolute half-extents) then gets the original's size too, so a model built at any scale fits the original's
   place. Its textures are looked up by name like the original's, so it can bring its own (`hires/` for higher
   resolution versions of the install's, or new names in the mod's `dataraw/textures/…`). Each level of a
   level-of-detail chain and each animation frame is looked up the same way (`Model::load_at`, `load_lod`,
   `load_poses`), so a pack of the install's own models draws every model exactly as the original (scale, pivots,
   child poses, textures, frames: the test `a_pack_of_the_originals_draws_every_model_unchanged`). The game finds
   some parts by name (the nodes it moves and animates, the chimneys `fust…`, the glass and dome parts `_a_`, `_b_`,
   `_c_`), so `openIG2-check --mod` holds each pack model against its original: losing one of those names, or the
   animation of an animated original, fails; proportions more than a tenth off the original's are a note (row 569).
   The detail the project derives from the install itself is row 573's (smoothing and normal maps as models load);
   more detailed models are made by hand and shared through the mod index (ADR 0088 §6).
7. **Multiplayer**: `hires/` files only change what is drawn, so they stay out of the room's mods fingerprint (ADR
   0044 §4): players with and without a pack can play together.
8. **The pack tool** (`openIG2 --make-pack`, `ig2-client::pack_tool`; ADR 0088 §5–6, row 567): makes a §5 pack
   from the game's own files (no mods) on the player's machine, into the mods folder's `texture-pack/` (`--out`
   another folder): every install `.pvr` but the font atlas, at 4× (`--factor 2`; §3's 4096 limit still applies),
   flat art through xBRZ as in §3, the rest through Real-ESRGAN's compact model `realesr-general-x4v3` (BSD-3-Clause,
   bundled in the release's `models/`, checked by its SHA-256) run on the graphics card by a compute shader in
   256-texel tiles with a 34-texel halo (one per convolution, so a tile's inside is exact), alpha from Catmull-Rom,
   2× as the 4× halved; without the model (`--filters-only`, or no `models/` beside the exe nor `IG2_MODEL_DIR`) §3's
   Catmull-Rom. The model also denoises: grainy textures (grass) come out smoother. Written as `hires/<game path without .pvr>.png`, with a `mod.toml` of `kind = "visual"` (ADR 0086
   §2: outside the multiplayer check). A picture is written beside and renamed, and one already there is kept
   (`--force` remakes it), so a stopped run continues; `--prefix <game path prefix>` makes part of it. ADR 0089 extends the tool (stages, the quality model, the fidelity lock). The colony's 565
   textures take about 45 s and 160 MB at 4×. The pack derives from the install: it is never shared or carried by the
   mod index (ADR 0088 §6).

## Rejected
- **A disk cache**: the filters take about 0.35 s per million texels at 4× on one core (the starmap's set, the
  largest, about 4 s the first time it opens, then nothing: the memory cache; since 2026-11-01 they run on every core,
  about 1.5 s, `docs/perf.md` part 2); a cache folder would hold data derived from the
  install outside of it, to be kept in sync with the install and the mods.
- **One filter for everything**: xBRZ on the rendered pictures and model textures (no flat areas) posterises them;
  a smooth filter on interface art blurs its edges like the GPU's bilinear magnification already does.
- **Pack pictures replacing the file**: a different size would move every picture laid out by its size.
