# Ticket 2901: candidate test set (proposal, nothing downloaded yet)

Checked on 2026-12-02. All 30 main images are CC0 or the engine's own (MIT OR Apache-2.0).
**5 ours + 25 CC0**: pixel art 8 (2 ours), painted backdrops 8, portraits 7, UI 7 (3 ours), plus spares.
Downloading the main set means **24 files, 56,451,657 bytes (about 56.5 MB)**. The 12 spares add 13,362,399 bytes.

How the numbers were read: byte sizes come from `curl -sIL` (Content-Length). Pixel sizes for single
files come from each file's first bytes, read with an HTTP range request into a pipe. For a file
inside a zip, the size and pixel size come from range reads of the zip's central directory and the
entry's first few KB, held in memory. Nothing was written to disk. "ct3" means a palette PNG, "ct6"
means RGBA and "ct0" means greyscale.

## Licence pages checked today

| Source | Licence page(s) | What it says | AI/ML in the terms? |
|---|---|---|---|
| Kenney | https://kenney.nl/support ; each pack page https://kenney.nl/assets/<pack> links https://creativecommons.org/publicdomain/zero/1.0/ ; `License.txt` in each zip | "all game assets on the asset pages are public domain licensed (CC0)"; License.txt: "License: (Creative Commons Zero, CC0)" | No mention |
| OpenGameArt (OGA) | Each item's "License(s)" field (CC0 links https://creativecommons.org/publicdomain/zero/1.0/); FAQ https://opengameart.org/content/faq | Only items whose licence field includes CC0 are used. Where an item offers several licences (GPL or CC0), CC0 is the one we take. | No mention (FAQ or items) |
| The Met (Open Access) | https://www.metmuseum.org/policies/image-resources ; https://www.metmuseum.org/policies/terms-and-conditions | OA images "available for unrestricted use ... in accordance with the Creative Commons Zero (CC0) designation"; T&C: "available for any purpose, including commercial and noncommercial use". I used only objects with `isPublicDomain: true` (Met Collection API). | No mention |
| Cleveland Museum of Art (CMA) | https://www.clevelandart.org/open-access | Images and data are CC0; image downloads are "only available for CC0 artworks". The API record shows `share_license_status: CC0` for each pick. | No restriction. AI comes up only once, as an example: Google Arts & Culture used Gemini over the CMA API. |
| Engine's own | `LICENSE-MIT`, `LICENSE-APACHE` in the repository | MIT OR Apache-2.0 | n/a |

## Group 1: pixel-art sprites and tiles (8)

| # | Title / file | Author | Page | File to download (path inside zip) | Bytes | Pixels | Licence | AI/ML | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P1 | Pixel Platformer 1.2: tile sheet | Kenney | https://opengameart.org/content/pixel-platformer-0 (also https://kenney.nl/assets/pixel-platformer) | https://opengameart.org/sites/default/files/kenney_pixel-platformer.zip → `Tilemap/tilemap_packed.png` | zip 260,312 (entry 5,913) | 360x162 ct3 | CC0 (Kenney) | No | 18x18 tiles, hard edges, palette and transparency |
| P2 | Pixel Platformer 1.2: character sheet | Kenney | same | same zip → `Tilemap/tilemap-characters_packed.png` | (same zip; entry 1,990) | 216x72 ct3 | CC0 | No | 24x24 sprites with alpha |
| P3 | Tiny Dungeon: tile sheet | Kenney | https://opengameart.org/content/tiny-dungeon | https://opengameart.org/sites/default/files/kenney_tinydungeon.zip → `Tilemap/tilemap_packed.png` | zip 98,530 (entry 5,294) | 192x176 ct3 | CC0 | No | 16x16 tiles, characters and monsters |
| P4 | 1-Bit Pack 1.1: coloured, transparent | Kenney | https://opengameart.org/content/1-bit-pack | https://opengameart.org/sites/default/files/1bitpack_kenney_1.1.zip → `Tilesheet/colored_transparent_packed.png` | zip 697,235 (entry 22,927) | 768x352 ct3 | CC0 | No | A big sheet of 16x16 one-colour glyphs with alpha |
| P5 | 16x16 Sidescroller Tileset | Delfos | https://opengameart.org/content/16x16-sidescroller-tileset | https://opengameart.org/sites/default/files/CdH_TILES_2.png | 10,610 | 320x320 ct3 | CC0 (offered with GPL 2/3; we take CC0) | No | Not Kenney, a different hand; single file |
| P6 | 6 Adventure Game Backgrounds: room 4 | Shepardskin | https://opengameart.org/content/6-adventure-game-backgrounds | https://opengameart.org/sites/default/files/5DragonsBkgds.zip → `5DragonsBkgds/room4.png` | zip 122,629 (entry 13,033) | 320x200 ct3 | CC0 | No | A full pixel-art scene, not tiles. The zip also has 2x copies (`room4x2.png`). |
| P7 | hello-grid tiles (ours) | Shuyi Engine | repository | `examples/hello-grid/files/tiles.png` | 415 | 192x24 ct6 | MIT OR Apache-2.0 | n/a | 9 colours; the engine's own glyph tiles |
| P8 | Shore corner sheet (ours) | Shuyi Engine (made by the corner tool, ticket 2259) | repository | `crates/cli/tests/fixtures/corners/shore.png` | 1,515 | 192x160 ct6 | MIT OR Apache-2.0 | n/a | 6 colours; water/grass autotile with hatching |

Pixel-art spares:
- Kenney Tiny Town, `Tilemap/tilemap_packed.png` 192x176, from https://opengameart.org/sites/default/files/kenney_tiny-town.zip (182,243).
- Kenney Monochrome RPG, `Sample.png` 918x515, a Game Boy-style scene, from https://opengameart.org/sites/default/files/kenney_monochromerpg.zip (387,165). Check whether it is upscaled before using it.
- RottingPixels 2D Castle Platformer Tileset, https://opengameart.org/sites/default/files/castle-tileset.png (4,901; 128x256 RGBA; CC0; page https://opengameart.org/content/2d-castle-platformer-tileset-16x16).
- Ours: `examples/trails/files/tile.png` (82 B, 12x6) and `crates/assets/tests/fixtures/parts/faces.png` (207 B, 56x8).

## Group 2: painted backdrops (8)

| # | Title | Author | Page | File to download | Bytes | Pixels | Licence | AI/ML | Notes |
|---|---|---|---|---|---|---|---|---|---|
| B1 | Foggy Scene | zonked | https://opengameart.org/content/foggy-scene | https://opengameart.org/sites/default/files/scene02b.png | 8,313,801 | 1920x1080 | CC0 | No | Digital painting at exactly 1080p |
| B2 | Background with ruins | Kutejnikov | https://opengameart.org/content/background-with-ruins | https://opengameart.org/sites/default/files/background_43.png | 1,096,998 | 1920x1080 | CC0 | No | Hand-painted monochrome with fog and smoke (2024) |
| B3 | breeze witch: background layer | zonked | https://opengameart.org/content/breeze-witch | https://opengameart.org/sites/default/files/breeze-witch-cc0-bg.png | 5,139,239 | 5000x2755 | CC0 | No | Beach and sea painting without the characters. Downscale to about 1920x1058, then crop. |
| B4 | City In A Canyon | zonked | https://opengameart.org/content/city-in-a-canyon | https://opengameart.org/sites/default/files/scene_05_v2.png | 10,820,842 | 2500x1080 | CC0 | No | **Slightly over 10 MB.** Crop to 1920x1080. Swap in the spare Bakery shot if size matters. |
| B5 | 3 Halloween Game Backgrounds: #3 | Code Inferno Games | https://opengameart.org/content/3-halloween-game-backgrounds | https://opengameart.org/sites/default/files/HalloweenBackgrounds.zip → `3.png` | zip 3,256,877 (entry 1,472,585) | 2160x1440 ct6 | CC0 (Readme: "No credit necessary") | No | Cartoon-painted casual style. Crop to 16:9; `1.png` and `2.png` are spares in the same zip. |
| B6 | View from Mount Holyoke ... The Oxbow (1836) | Thomas Cole | https://www.metmuseum.org/art/collection/search/10497 | https://images.metmuseum.org/CRDImages/ad/original/DP-12550-001.jpg | 3,053,431 | 4000x2733 JPEG | CC0 (Met OA; isPublicDomain true) | No | Oil landscape. The source is a JPEG, so downscale it at least 2x before testing. |
| B7 | Driving Rain at Shōno (Tōkaidō series) | Utagawa Hiroshige | https://clevelandart.org/art/1948.306 | https://openaccess-cdn.clevelandart.org/1948.306/1948.306_print.jpg | 3,601,604 | 3400x2270 JPEG | CC0 (CMA) | No (no restriction) | Woodblock print with flat colours and outlines, close to 2D game art. Crop off the paper margin, seals and text. |
| B8 | Vale of Kashmir | Robert S. Duncanson | https://clevelandart.org/art/2014.12 | https://openaccess-cdn.clevelandart.org/2014.12/2014.12_print.jpg | 1,681,360 | 3400x1857 JPEG | CC0 (CMA) | No (no restriction) | Wide oil landscape (1.83:1); a JPEG source, so downscale it |

Backdrop spares:
- Met, Hokusai, *Under the Wave off Kanagawa*: https://images.metmuseum.org/CRDImages/as/original/DP130155.jpg (2,355,754; 3859x2594; page https://www.metmuseum.org/art/collection/search/45434).
- Met, Bierstadt, *The Rocky Mountains, Lander's Peak*: https://images.metmuseum.org/CRDImages/ad/original/DT82.jpg (1,676,016; 3811x2284; older "DT" scan; page https://www.metmuseum.org/art/collection/search/10154).
- zonked, Bakery Environment: https://opengameart.org/sites/default/files/shot1_2.png (3,000,554; 6000x3021; an interior painted over a SketchUp block-out; page https://opengameart.org/content/bakery-environment-0).
- Kenney Background Elements Redux, `Backgrounds/backgroundColorForest.png` 1024x1024 ct3, from https://opengameart.org/sites/default/files/Background%20Elements%20Redux.zip (1,011,608). This is flat vector, not painted; it is useful only as a contrast case.

## Group 3: portraits (7)

| # | Title | Author | Page | File to download | Bytes | Pixels | Licence | AI/ML | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R1 | Character Portrait | zonked | https://opengameart.org/content/character-portrait | https://opengameart.org/sites/default/files/character%20potrait%2000.png | 4,013,833 | 1250x1800 ct6 | CC0 | No | Painted girl's face (2018). The PNG has an alpha channel; check whether it is actually transparent. |
| R2 | Miscellaneous Wesnoth Portraits: Gwiti | fmunoz.geo (Francisco Muñoz) | https://opengameart.org/content/miscelaneous-wesnoth-portraits | https://opengameart.org/sites/default/files/Gwiti.png | 1,022,749 | 1760x2156 ct6 | CC0 (offered with GPL 2/3; we take CC0) | No | Digital-painted bust with alpha. Unused Wesnoth art by its own artist; the page asks users to rename the characters. Spare: `Li%27Sar_a.png` (2,018,185; 2000x2500 ct6). |
| R3 | Demon Portrait (human skin) | pauliuw | https://opengameart.org/content/demon-portrait | https://opengameart.org/sites/default/files/demon_portrait_full_-_human_skin.png | 1,805,488 | 2968x3888 ct6 | CC0 | No | Painted RPG bust with alpha; large, so downscale |
| R4 | Cyberpunk Portraits: faces 1 | Hyptosis | https://opengameart.org/content/cyberpunk-portraits | https://opengameart.org/sites/default/files/cyber_copperhill.zip → `Cyber_Faces_001.png` | zip 418,406 (entry 129,501) | 384x192 ct6 | CC0 | No | Dialogue-sized talking heads from a shipped Flash game |
| R5 | Study of a Young Woman (ca. 1665–67) | Johannes Vermeer | https://www.metmuseum.org/art/collection/search/437879 | https://images.metmuseum.org/CRDImages/ep/original/DP353256.jpg | 3,111,487 | 3454x3866 JPEG | CC0 (Met OA) | No | Oil bust on a dark background, with craquelure. JPEG source, so downscale. |
| R6 | Head of a Young Woman | François Boucher | https://clevelandart.org/art/2012.95 | https://openaccess-cdn.clevelandart.org/2012.95/2012.95_print.jpg | 3,879,864 | 2895x3400 JPEG | CC0 (CMA) | No (no restriction) | Loose oil head study, the most "VN-painterly" of the old works |
| R7 | Ōtani Oniji III as Yakko Edobei (1794) | Tōshūsai Sharaku | https://www.metmuseum.org/art/collection/search/37358 | https://images.metmuseum.org/CRDImages/as/original/DP130228.jpg | 2,707,559 | 2538x3799 JPEG | CC0 (Met OA) | No | Woodblock bust with line art and flat colour, the closest old-art match to anime-style busts. Paper texture, mica ground and a seal. |

Portrait spares:
- Met, Rembrandt, *Self-Portrait* (1660): https://images.metmuseum.org/CRDImages/ep/original/DP-16323-001.jpg (3,745,892; 3298x4000; page https://www.metmuseum.org/art/collection/search/437397).
- pauliuw, Orc Portrait: https://opengameart.org/sites/default/files/orc_portrait_full_-_green_0.png (749,455; 1349x1585 ct6; page https://opengameart.org/content/orc-portrait).
- Cawfeecrow, Nekomimi girl portrait, a pixel-art portrait: https://opengameart.org/sites/default/files/nekoportrait-expression1.png (4,483; 144x144 ct6; page https://opengameart.org/content/nekomimi-girl-portrait).
- CMA, Bronzino, *Portrait of a Woman*: https://openaccess-cdn.clevelandart.org/1972.121/1972.121_print.jpg (2,942,986; 2647x3400; page https://clevelandart.org/art/1972.121).

## Group 4: UI (7)

| # | Title | Author | Page | File to download | Bytes | Pixels | Licence | AI/ML | Notes |
|---|---|---|---|---|---|---|---|---|---|
| U1 | UI Pack (2024): sample screen | Kenney | https://kenney.nl/assets/ui-pack | https://kenney.nl/media/pages/assets/ui-pack/249266460a-1718203984/sample.png | 30,629 | 918x515 ct3 | CC0 | No | Flat panels, buttons and sliders. Same size as `Sample.png` in https://opengameart.org/sites/default/files/kenney_ui-pack.zip (1,229,750). |
| U2 | UI Pack: RPG Expansion: sample screen | Kenney | https://kenney.nl/assets/ui-pack-rpg-expansion | https://kenney.nl/media/pages/assets/ui-pack-rpg-expansion/3cbd16d800-1677661820/sample.png | 47,800 | 1100x700 ct6 | CC0 | No | Textured RGBA UI with soft edges. Same as `sample.png` in the zip below. |
| U3 | UI Pack: RPG Expansion: sprite sheet | Kenney | https://opengameart.org/content/ui-pack-rpg-extension | https://opengameart.org/sites/default/files/UIpack_RPG.zip → `Spritesheet/uipack_rpg_sheet.png` | zip 214,394 (entry 32,558) | 512x512 ct6 | CC0 | No | Packed UI atlas: frames, bars, buttons |
| U4 | Game icons: white, 2x sheet | Kenney | https://opengameart.org/content/game-icons | https://opengameart.org/sites/default/files/Kenney_gameIcons.zip → `Spritesheet/sheet_white2x.png` | zip 1,045,980 (entry 58,358) | 1024x2048 ct6 | CC0 | No | White glyph icons on transparency |
| U5 | hello-grid key bindings screen (ours) | Shuyi Engine | repository | `examples/hello-grid/shots/options.png` | 4,171 | 384x384 ct6 | MIT OR Apache-2.0 | n/a | Text-heavy menu at 1x, 8 colours |
| U6 | Tutorial key bindings, 2x (ours) | Shuyi Engine | repository | `site/static/tutorial-tries/key-bindings/before.png` | 7,553 | 768x768 ct6 | MIT OR Apache-2.0 | n/a | The same kind of screen at 2x, 7 colours |
| U7 | Default font atlas (ours) | Shuyi Engine | repository | `examples/hello-grid/files/font/atlas.png` | 6,673 | 256x288 ct6 | MIT OR Apache-2.0 | n/a | White glyphs on transparency (2 RGBA values); identical copies sit in the templates and tutorial |

UI spares:
- Kenney Fantasy UI Borders, sample: https://kenney.nl/media/pages/assets/fantasy-ui-borders/ac36214d33-1701602364/sample.png (213,610; 918x515 ct3).
- Kenney UI Pack Adventure, sample: https://kenney.nl/media/pages/assets/ui-pack-adventure/6ee19514ca-1723597272/sample.png (30,718; 918x515 ct3), or `Spritesheet/spritesheet-double.png` (1184x1200) from https://opengameart.org/sites/default/files/kenney_ui-pack-adventure.zip (577,463).
- Ours:
  - `examples/hello-grid/shots/dialogue.png` (4,223; 384x384), a dialogue box.
  - `docs/targets/playdate-stage.png` (1,397; 400x240, greyscale, 2 levels), 1-bit.
  - `examples/hello-grid/tests/it/snapshots/it__snapshot__walk_sheet.snap.png` (17,997; 1546x802), a large text and grid sheet.
  - `examples/hello-grid/preview.png` (149,967; 384x384, only 10 colours). It is 35 times the size of the equivalent shot because it is badly compressed, which makes it a ready-made test of PNG optimisers.

Our own images are all very low-colour (2 to 10 colours). That is true of the engine's current look, and it is why the CC0 painted groups matter.

## Download list (main set; owner to approve before anything is fetched)

Repository images need no download. 24 files:

```
https://opengameart.org/sites/default/files/kenney_pixel-platformer.zip            260,312  CC0 (Kenney)   -> Tilemap/tilemap_packed.png, Tilemap/tilemap-characters_packed.png
https://opengameart.org/sites/default/files/kenney_tinydungeon.zip                  98,530  CC0 (Kenney)   -> Tilemap/tilemap_packed.png
https://opengameart.org/sites/default/files/1bitpack_kenney_1.1.zip                697,235  CC0 (Kenney)   -> Tilesheet/colored_transparent_packed.png
https://opengameart.org/sites/default/files/CdH_TILES_2.png                         10,610  CC0 (Delfos)
https://opengameart.org/sites/default/files/5DragonsBkgds.zip                      122,629  CC0 (Shepardskin) -> 5DragonsBkgds/room4.png
https://opengameart.org/sites/default/files/scene02b.png                         8,313,801  CC0 (zonked)
https://opengameart.org/sites/default/files/background_43.png                    1,096,998  CC0 (Kutejnikov)
https://opengameart.org/sites/default/files/breeze-witch-cc0-bg.png              5,139,239  CC0 (zonked)
https://opengameart.org/sites/default/files/scene_05_v2.png                     10,820,842  CC0 (zonked)
https://opengameart.org/sites/default/files/HalloweenBackgrounds.zip             3,256,877  CC0 (Code Inferno Games) -> 3.png
https://images.metmuseum.org/CRDImages/ad/original/DP-12550-001.jpg              3,053,431  CC0 (Met Open Access)
https://openaccess-cdn.clevelandart.org/1948.306/1948.306_print.jpg              3,601,604  CC0 (Cleveland Museum of Art)
https://openaccess-cdn.clevelandart.org/2014.12/2014.12_print.jpg                1,681,360  CC0 (Cleveland Museum of Art)
https://opengameart.org/sites/default/files/character%20potrait%2000.png         4,013,833  CC0 (zonked)
https://opengameart.org/sites/default/files/Gwiti.png                            1,022,749  CC0 (fmunoz.geo)
https://opengameart.org/sites/default/files/demon_portrait_full_-_human_skin.png 1,805,488  CC0 (pauliuw)
https://opengameart.org/sites/default/files/cyber_copperhill.zip                   418,406  CC0 (Hyptosis) -> Cyber_Faces_001.png
https://images.metmuseum.org/CRDImages/ep/original/DP353256.jpg                  3,111,487  CC0 (Met Open Access)
https://openaccess-cdn.clevelandart.org/2012.95/2012.95_print.jpg                3,879,864  CC0 (Cleveland Museum of Art)
https://images.metmuseum.org/CRDImages/as/original/DP130228.jpg                  2,707,559  CC0 (Met Open Access)
https://kenney.nl/media/pages/assets/ui-pack/249266460a-1718203984/sample.png       30,629  CC0 (Kenney)
https://kenney.nl/media/pages/assets/ui-pack-rpg-expansion/3cbd16d800-1677661820/sample.png 47,800  CC0 (Kenney)
https://opengameart.org/sites/default/files/UIpack_RPG.zip                         214,394  CC0 (Kenney)   -> Spritesheet/uipack_rpg_sheet.png
https://opengameart.org/sites/default/files/Kenney_gameIcons.zip                 1,045,980  CC0 (Kenney)   -> Spritesheet/sheet_white2x.png
TOTAL                                                                           56,451,657 bytes (24 files)
```

Spares (12 files, 13,362,399 bytes): kenney_tiny-town.zip 182,243; kenney_monochromerpg.zip 387,165;
castle-tileset.png 4,901; nekoportrait-expression1.png 4,483; Met DP130155.jpg 2,355,754; Met DT82.jpg
1,676,016; shot1_2.png 3,000,554; Met DP-16323-001.jpg 3,745,892; orc_portrait_full_-_green_0.png 749,455;
Kenney fantasy-ui-borders sample.png 213,610; Kenney ui-pack-adventure sample.png 30,718; Background
Elements Redux.zip 1,011,608. All are CC0; the URLs are in the spare lists above. Two more spares are not
in that total: the Bronzino (2,942,986) and the Wesnoth `Li%27Sar_a.png` (2,018,185). The Halloween zip's
`1.png` and `2.png` come with B5 at no extra cost.

## Sources and items rejected

- **Art Institute of Chicago**: artic.edu and api.artic.edu answer with a Cloudflare challenge page, so I could not read their terms today. Not used. I did not try to get past the challenge.
- **National Gallery of Art** (nga.gov open-access policy) and **Smithsonian** (si.edu/openaccess, si.edu/termsofuse): both return 403 to automated fetches, so I could not verify them today. Not used.
- **Rijksmuseum** (https://data.rijksmuseum.nl/policy): images are marked "Public Domain or CC0", and some are CC BY. Not needed; I kept to sources that give an explicit CC0.
- **Poly Haven** (https://polyhaven.com/license): CC0 with no AI clause, but its content is photo textures, HDRIs and 3D models, not 2D game art. Not used.
- **Kenney's own download button**: it hands out a signed, expiring link (`kenney.nl/download-link/...`), so it cannot be a fixed URL in a list. I used Kenney's own uploads of the same packs on OpenGameArt (same version: Pixel Platformer 1.2, 2023-10-07) and the single sample PNGs on kenney.nl.
- **OGA items rejected for licence**:
  - CC-BY or CC-BY-SA: "3 Visual Novel Character Portraits", "Portrait Pack" (Calciumtrice), "See Who I Am Art Pack".
  - Mixed licences in 45–83 MB zips: "Lemmasoft Assets: Portraits".
  - "30 Painted Portraits": crops of Velázquez paintings that the uploader calls "Public Domain". Neither the uploader nor the photographs' rights holders gave a dedication.
- **OGA items rejected for content or provenance**:
  - "Fantasy RPG Background" (AliHamieh) is painted from an Unsplash photo, a derivative.
  - "Autumn Backgrounds" are Unsplash photos labelled "Public Domain", and not paintings.
  - "40 game backgrounds #1" are filtered photographs in 15–35 MB zips.
- **OGA items rejected for size**: zonked's Cascade (22 MB), Psychokinetic Girl (16.6 MB) and Psychic prisoner girl (38 MB). "African-inspired colour art" is an 80 MB zip. "VN Characters" is 58 MB. Hyptosis's 200 portraits sheet is 29 MB.
- **Visions of Shuyi**: nothing from the game is used.

## Processing notes for the next phase

- JPEG museum sources (B6–B8, R5–R7): downscale by 2x or more to the target size before a codec sees them, so their JPEG artefacts are not counted as content. Crop away paper margins, seals and text on the prints.
- Backdrops larger than 1920x1080 (B3, B4, B5): downscale or crop to 1920x1080, landscape.
- Pixel art: keep it at native resolution (no scaling). Several sheets are palette PNGs with transparency; keep them, since they are the case the codecs must handle.
