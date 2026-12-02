# Ticket 2901's test set

The 30 pictures [`report.md`](report.md) measures, in four groups:
pixel-art sprites and tiles, painted backdrops, portraits, and UI. Five
are Shuyi Engine's own (MIT OR Apache-2.0), fetched from the engine at
the commit the measurements ran on; the other 25 are CC0. **No bought
art, and nothing of Visions of Shuyi**: one bought pack's terms forbid
generative-AI tools (the game's `THIRD_PARTY_ASSETS.md`), and the game's
files stay in its own repository.

Each source's licence page was read on 2026-12-02:

- Kenney: "all game assets on the asset pages are public domain licensed
  (CC0)" ([support page](https://kenney.nl/support)), and each pack's
  `License.txt`; the packs are Kenney's own uploads to OpenGameArt.
- OpenGameArt: each item's licence field; only items offering CC0 are
  used (where an item offers GPL too, CC0 is the one taken).
- The Metropolitan Museum of Art: Open Access images under CC0
  ([image resources](https://www.metmuseum.org/policies/image-resources)),
  objects with `isPublicDomain: true` only.
- The Cleveland Museum of Art: CC0 ([open access](https://www.clevelandart.org/open-access)).

None of them restricts use with machine-learning tools.

Nothing here is committed: `images set --fetch` (the tool in
[`tool/`](tool/)) fetches each file with `curl`, checks its SHA-256, and
makes the picture in `target/images/set/<id>.png` by the steps in
**Made by**, in order (`crop x y w h`: keep that rectangle; `shrink n`:
each `n × n` square becomes its average). The table is also the set's
list for the tool: its columns and their forms are in
[`tool/src/set.rs`](tool/src/set.rs).

| Id | Group | Picture | Author | Licence | Source | SHA-256 | Made by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| kenney-platformer-tiles | pixel | [Pixel Platformer](https://opengameart.org/content/pixel-platformer-0), its tiles | Kenney | CC0 | <https://opengameart.org/sites/default/files/kenney_pixel-platformer.zip> `Tilemap/tilemap_packed.png` | `d01a196dbe3cc964e00d83ba3b987df62f332dc9260c9f941b4fbcc9047130f4` | as is |
| kenney-platformer-characters | pixel | [Pixel Platformer](https://opengameart.org/content/pixel-platformer-0), its characters | Kenney | CC0 | <https://opengameart.org/sites/default/files/kenney_pixel-platformer.zip> `Tilemap/tilemap-characters_packed.png` | `d01a196dbe3cc964e00d83ba3b987df62f332dc9260c9f941b4fbcc9047130f4` | as is |
| kenney-tiny-dungeon | pixel | [Tiny Dungeon](https://opengameart.org/content/tiny-dungeon) | Kenney | CC0 | <https://opengameart.org/sites/default/files/kenney_tinydungeon.zip> `Tilemap/tilemap_packed.png` | `c109438ab06f65fd80f9b2686a4cf9c7c11dc64444b47333ec71d602f8bb5fc7` | as is |
| kenney-1bit | pixel | [1-Bit Pack](https://opengameart.org/content/1-bit-pack), coloured | Kenney | CC0 | <https://opengameart.org/sites/default/files/1bitpack_kenney_1.1.zip> `Tilesheet/colored_transparent_packed.png` | `7ca44530b7e04ec06c63fcd90a14fe60ce5a1f998a41f33e7408e57226570d8e` | as is |
| delfos-sidescroller | pixel | [16x16 Sidescroller Tileset](https://opengameart.org/content/16x16-sidescroller-tileset) | Delfos | CC0 | <https://opengameart.org/sites/default/files/CdH_TILES_2.png> | `1fa975062581e0739370d1eaaafc19d11d90ba03148ffbf08429f8ceb3769c25` | as is |
| shepardskin-room | pixel | [6 Adventure Game Backgrounds](https://opengameart.org/content/6-adventure-game-backgrounds), room 4 | Shepardskin | CC0 | <https://opengameart.org/sites/default/files/5DragonsBkgds.zip> `5DragonsBkgds/room4.png` | `ee8b3ebd284b03962a31c5f3e460de280d8f830c302b2620f438c931e566a1e7` | as is |
| hello-grid-tiles | pixel | Hello, Grid's tiles | Shuyi Engine | MIT OR Apache-2.0 | <https://raw.githubusercontent.com/ibasho-corp/shuyi-engine/c04c046461edfd974b450415f0b317655e255652/examples/hello-grid/files/tiles.png> | `90816ee0b5f8bf1630cd1fae64f65af62e9f3bd71953a0901422aa6f5b1ccc70` | as is |
| shore-corners | pixel | The corner tool's shore sheet | Shuyi Engine | MIT OR Apache-2.0 | <https://raw.githubusercontent.com/ibasho-corp/shuyi-engine/c04c046461edfd974b450415f0b317655e255652/crates/cli/tests/fixtures/corners/shore.png> | `2e3bca17a7b7483315f0cb21759814666c7fd9054a8eb2380a9f99ec81325927` | as is |
| zonked-foggy | painted | [Foggy Scene](https://opengameart.org/content/foggy-scene) | zonked | CC0 | <https://opengameart.org/sites/default/files/scene02b.png> | `4a73cfa8b4385b20eabd3616a6de4f9cc9be50eb2e7ead29ad0666873c73c3e1` | as is |
| kutejnikov-ruins | painted | [Background with ruins](https://opengameart.org/content/background-with-ruins) | Kutejnikov | CC0 | <https://opengameart.org/sites/default/files/background_43.png> | `2c863227eaac0224a37d5a2b4d19f137bd348ef72698dcb2a2f775bb19ab16c3` | as is |
| zonked-breeze | painted | [breeze witch](https://opengameart.org/content/breeze-witch), its background | zonked | CC0 | <https://opengameart.org/sites/default/files/breeze-witch-cc0-bg.png> | `6d59d25838a27bce7e1043ebe2540a7f993d7f90cf767445a6cd9c4991532c26` | shrink 2, crop 290 148 1920 1080 |
| zonked-canyon | painted | [City In A Canyon](https://opengameart.org/content/city-in-a-canyon) | zonked | CC0 | <https://opengameart.org/sites/default/files/scene_05_v2.png> | `d7503c172ba9964521881851cd5c7e04f625c0b18b430623b697cdbc07590a83` | crop 290 0 1920 1080 |
| codeinferno-halloween | painted | [3 Halloween Game Backgrounds](https://opengameart.org/content/3-halloween-game-backgrounds), the third | Code Inferno Games | CC0 | <https://opengameart.org/sites/default/files/HalloweenBackgrounds.zip> `3.png` | `5bc147ddba429b498ddd5eaf6d2ff6b9212658dbeff52a5b3cbf12e31d1cca74` | crop 120 180 1920 1080 |
| cole-oxbow | painted | [View from Mount Holyoke … The Oxbow](https://www.metmuseum.org/art/collection/search/10497) (1836) | Thomas Cole; The Met | CC0 | <https://images.metmuseum.org/CRDImages/ad/original/DP-12550-001.jpg> | `40c454b6cf712c6ef70cca067fbe551c069d4b9130d06716db05452d16d515c4` | shrink 2, crop 200 233 1600 900 |
| hiroshige-shono | painted | [Driving Rain at Shōno](https://clevelandart.org/art/1948.306) | Utagawa Hiroshige; Cleveland Museum of Art | CC0 | <https://openaccess-cdn.clevelandart.org/1948.306/1948.306_print.jpg> | `c00590f0e73a01bdcd4c48973f03b994649193a5b30c2f7cfe0b8cb51623715d` | shrink 2, crop 512 200 1104 828 |
| duncanson-kashmir | painted | [Vale of Kashmir](https://clevelandart.org/art/2014.12) | Robert S. Duncanson; Cleveland Museum of Art | CC0 | <https://openaccess-cdn.clevelandart.org/2014.12/2014.12_print.jpg> | `a91fa600f6da51b555cd99c8db23d9b295f67eecc8e9fa47868323002730316d` | shrink 2, crop 50 14 1600 900 |
| zonked-portrait | portrait | [Character Portrait](https://opengameart.org/content/character-portrait) | zonked | CC0 | <https://opengameart.org/sites/default/files/character%20potrait%2000.png> | `a20340ed563c45e7dee7c35a952a30a8a0bd4540255008779af30f6d4dd0836b` | shrink 2 |
| wesnoth-gwiti | portrait | [Miscellaneous Wesnoth Portraits](https://opengameart.org/content/miscelaneous-wesnoth-portraits), Gwiti | Francisco Muñoz | CC0 | <https://opengameart.org/sites/default/files/Gwiti.png> | `108a6013adafc672332def38fe5123de3a4c628c7752fbec9f215586bf081121` | shrink 2 |
| pauliuw-demon | portrait | [Demon Portrait](https://opengameart.org/content/demon-portrait), human skin | pauliuw | CC0 | <https://opengameart.org/sites/default/files/demon_portrait_full_-_human_skin.png> | `2093769c7a56989abf1eeb90b1f0001b8f5b9cfd15a00947dc828e2fa0a5ecf9` | shrink 4 |
| hyptosis-faces | portrait | [Cyberpunk Portraits](https://opengameart.org/content/cyberpunk-portraits), faces 1 | Hyptosis | CC0 | <https://opengameart.org/sites/default/files/cyber_copperhill.zip> `Cyber_Faces_001.png` | `40ffb1de5204a45e51679acfdeaa09f30512900642db90ed5f75d39ec4404d38` | as is |
| vermeer-study | portrait | [Study of a Young Woman](https://www.metmuseum.org/art/collection/search/437879) | Johannes Vermeer; The Met | CC0 | <https://images.metmuseum.org/CRDImages/ep/original/DP353256.jpg> | `e36184c22ef6b2719c76185328722899c03d8fba95171962da7d6625898d2fd4` | shrink 4, crop 10 10 843 946 |
| boucher-head | portrait | [Head of a Young Woman](https://clevelandart.org/art/2012.95) | François Boucher; Cleveland Museum of Art | CC0 | <https://openaccess-cdn.clevelandart.org/2012.95/2012.95_print.jpg> | `9e13ecb8eab256c1e4c2b3b2696031755dc9142f16dd2caa7d86dd5f03930fd6` | shrink 4 |
| sharaku-oniji | portrait | [Ōtani Oniji III as Yakko Edobei](https://www.metmuseum.org/art/collection/search/37358) (1794) | Tōshūsai Sharaku; The Met | CC0 | <https://images.metmuseum.org/CRDImages/as/original/DP130228.jpg> | `44499575a18285a625255de4b9120433b069937ea9584fcc8bdf91be9a553b45` | shrink 4, crop 36 36 480 900 |
| kenney-ui-sample | ui | [UI Pack](https://opengameart.org/content/ui-pack), its sample screen | Kenney | CC0 | <https://opengameart.org/sites/default/files/kenney_ui-pack.zip> `Sample.png` | `a8a14a234911eb648c062622915c93e79e94e97cb7f9f375a70f6617f1174318` | as is |
| kenney-rpg-ui-sample | ui | [UI Pack: RPG Expansion](https://opengameart.org/content/ui-pack-rpg-extension), its sample screen | Kenney | CC0 | <https://opengameart.org/sites/default/files/UIpack_RPG.zip> `sample.png` | `c69c30c09d74df542842e4ec811735b6d260cd6c9e2ee261d7b894d259a6adb4` | as is |
| kenney-rpg-ui-sheet | ui | [UI Pack: RPG Expansion](https://opengameart.org/content/ui-pack-rpg-extension), its sheet | Kenney | CC0 | <https://opengameart.org/sites/default/files/UIpack_RPG.zip> `Spritesheet/uipack_rpg_sheet.png` | `c69c30c09d74df542842e4ec811735b6d260cd6c9e2ee261d7b894d259a6adb4` | as is |
| kenney-game-icons | ui | [Game icons](https://opengameart.org/content/game-icons), white, 2x | Kenney | CC0 | <https://opengameart.org/sites/default/files/Kenney_gameIcons.zip> `Spritesheet/sheet_white2x.png` | `7a86d8d58e0b851e22004b3c70bf90b003632bbf9ac633424daa3bb17d9e7e4e` | as is |
| hello-grid-options | ui | Hello, Grid's key bindings screen | Shuyi Engine | MIT OR Apache-2.0 | <https://raw.githubusercontent.com/ibasho-corp/shuyi-engine/c04c046461edfd974b450415f0b317655e255652/examples/hello-grid/shots/options.png> | `20ade4f9f415f27c39f72093af8f1ab975ce744528ba37b9f9c97e9e756caa67` | as is |
| tutorial-key-bindings | ui | The book's key bindings try, at 2x | Shuyi Engine | MIT OR Apache-2.0 | <https://raw.githubusercontent.com/ibasho-corp/shuyi-engine/c04c046461edfd974b450415f0b317655e255652/site/static/tutorial-tries/key-bindings/before.png> | `884a0cd0bdc75f5b1f76c1173157f53d9735d22e239a4d7d819e7559a5c68297` | as is |
| font-atlas | ui | The default font atlas | Shuyi Engine | MIT OR Apache-2.0 | <https://raw.githubusercontent.com/ibasho-corp/shuyi-engine/c04c046461edfd974b450415f0b317655e255652/examples/hello-grid/files/font/atlas.png> | `43fbfc0eab730e70597471d2b191588e5d00e2c964f9396e1839e419c6e35e03` | as is |
