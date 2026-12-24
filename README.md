<div align="center">

# Roundhouse

**A fork of [pedryvo/rrt2-decomp](https://github.com/pedryvo/rrt2-decomp), the Rust remake of _Railroad Tycoon II_,
with two aims of its own: the original look kept exactly, and a new art set made from scratch.**

_A roundhouse is where a railway keeps its engines, restores them and gives them a fresh coat of paint._

[![Upstream](https://img.shields.io/badge/upstream-pedryvo%2Frrt2--decomp-blue)](https://github.com/pedryvo/rrt2-decomp)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
[![Art: CC BY-SA 4.0](https://img.shields.io/badge/art-CC%20BY--SA%204.0-lightgrey)](https://creativecommons.org/licenses/by-sa/4.0/)

</div>

---

## About Roundhouse

[rrt2-decomp](https://github.com/pedryvo/rrt2-decomp) is pedryvo's reverse engineering and reimplementation of
_Railroad Tycoon II Platinum_ in Rust: the whole simulation (checked field by field against the original's saves),
every screen, multiplayer, the editor, and packaging for Linux, Windows and macOS. All of that is their work, and
this fork builds on it. Their README is the place for building, installing and the project's history:
**[read it here](https://github.com/pedryvo/rrt2-decomp#readme)**.

Roundhouse adds two things the original project doesn't aim for:

1. **Original mode, exact.** The game drawn the way the 1998 original draws it, pixel for pixel, and checked
   against screenshots of the real game, not only against its saves.
2. **Our own art set.** New, high-resolution art, made by us and free to ship (not pixel art): trains modelled in
   3D, buildings and stations, and menus whose look changes with the era your company lives in.

## A first look

Our own trains, rendered from 3D models. A passenger train behind a 4-4-0, and a freight train behind a 2-8-0:

![A 4-4-0 steam engine and tender pulling a mail car and three coaches](docs/showcase/train_passenger.png)

![A 2-8-0 steam engine and tender pulling coal, log, tank, cattle, grain and auto-carrier cars](docs/showcase/train_freight.png)

The engines by era, each with its tender or second unit, in the order they come into the game. Every engine in the
game is modelled.

### Early steam, to 1847

![The five earliest steam engines, each with its tender](docs/showcase/engines_early.png)

### Steam, 1848 to 1901

![Ten steam engines from 1848 to 1901, among them a 4-4-0 with a red cab, a geared logging engine and a tank engine](docs/showcase/engines_steam.png)

### Steam from 1902

![Eighteen steam engines from 1902 on, among them streamlined ones and an articulated 4-8-8-4](docs/showcase/engines_late.png)

### Diesel

![Thirteen diesel engines from 1945 on, one with its booster unit](docs/showcase/engines_diesel.png)

### Electric

![Fourteen electric engines from 1895 on, two of them running as pairs](docs/showcase/engines_electric.png)

### High-speed

![Six high-speed trains from 1966 on, the last a maglev](docs/showcase/engines_fast.png)

All 69 freight and passenger cars:

![All 69 freight and passenger cars](docs/showcase/cars.png)

The art is on the [`feat/vehicle-art-set`](https://github.com/Gabbiano88/roundhouse/tree/feat/vehicle-art-set/assets/vehicles)
branch, in `assets/vehicles/`, with the loader that draws it in the game.

### Buildings and stations

The [building collection](https://github.com/Gabbiano88/roundhouse/tree/feat/vehicle-art-set/assets/buildings) now has **66 models and 13 variants**. Each has four views. The examples below show the range from a small depot to an airport terminal.

<table>
<tr>
<td align="center"><img src="docs/showcase/depot_s5.png" alt="Depot with timber latticework" width="320"><br>Depot with timber latticework</td>
<td align="center"><img src="docs/showcase/terminal_s0.png" alt="Large passenger terminal" width="320"><br>Large passenger terminal</td>
</tr>
<tr>
<td align="center"><img src="docs/showcase/house_26.png" alt="House with a shingled roof" width="320"><br>House with a shingled roof</td>
<td align="center"><img src="docs/showcase/town_90_garden.png" alt="Townhouse with a roof garden" width="320"><br>Townhouse with a roof garden</td>
</tr>
<tr>
<td align="center"><img src="docs/showcase/mills_38.png" alt="Textile mill with rooftop tank" width="320"><br>Textile mill with rooftop tank</td>
<td align="center"><img src="docs/showcase/airport_119.png" alt="Airport terminal" width="320"><br>Airport terminal</td>
</tr>
</table>

The renders are available on the art branch. In-game building loading and animation playback are still in development.

### Office screens

The company's office changes with the era. In the 1980s the books come up on a green-screen terminal at dusk:

![The company's finances on a green-screen terminal in a painted 1980s office at dusk](docs/showcase/office_1980s.png)

In the 1990s, on a beige desktop PC:

![The same finances in a window on a beige 1990s PC, in a painted office by day](docs/showcase/office_1990s.png)

And the newspaper marks the day the company moves to the next era, in 1980 and in 1990:

<p align="center">
  <a href="docs/showcase/office_news_1980.png"><img src="docs/showcase/office_news_1980.png" width="48%" alt="The Junction Times, January 1, 1980: Roundhouse Rail puts terminals on its desks, with a halftone photo of a manager's new terminal"></a>
  <a href="docs/showcase/office_news_1990.png"><img src="docs/showcase/office_news_1990.png" width="48%" alt="The Junction Times, January 1, 1990: Personal computers arrive at Roundhouse Rail, with a halftone photo of the new office"></a>
</p>

The office looks are on the [`feat/era-themes`](https://github.com/Gabbiano88/roundhouse/tree/feat/era-themes/assets/looks)
branch, in `assets/looks/`; `SOURCES.md` there says how each picture and sound was made, including the parts
painted with AI image tools.

## How it differs from the original project

| | pedryvo/rrt2-decomp | Roundhouse |
|---|---|---|
| **Aim** | The 1998 game, modernised: any resolution, smooth zoom, quality-of-life tools | The same game, plus an exact Original mode and a new art set to choose from |
| **Art** | The original game's sprites, upscaled for big screens | Original mode: the original pixel art, drawn exactly as the original draws it. Our own art set: new high-resolution art, smooth and detailed rather than pixelated (see below) |
| **How faithfulness is checked** | The simulation: the same save advanced in the original and in the remake, compared field by field | The same, plus the picture: the map and every screen compared with screenshots of the real game, frame by frame |
| **Menus** | The original's screens, plus some modern panels of its own | The original's screen flow everywhere; in the new art set, the office screens change look with the game year |
| **Main machine** | Linux | Apple Silicon Mac, with a Linux machine for rendering |

## The new art set

This is not the original's pixel art, and it doesn't try to look like it. It is made at high resolution, with
smooth edges and fine detail, so it stays sharp on 4K screens and when you zoom in. What it keeps from the original
is the game itself: the same isometric view, and things the same size and in the same places.

Our own designs only: nothing traced from the original's art, no original names or logos, and only fonts licensed
for shipping. Every asset records where it came from.

- **Trains modelled in 3D** (Blender) and rendered at four times the original's size, with real detail: spoked
  wheels, rods, domes, cab windows, weathering. Only their size and their place on the track follow the original's
  sprites, so a train of our cars is spaced along the track just like the original's. The vehicle collection covers all 170 entries, including 69 freight
  and passenger cars and 101 engines, tenders and second units.
- **Office screens by era.** The company's books, stock market and reports change look as the years pass:
  a quill ledger, printed forms, typewriter, manila folders, green-bar printout, a green-screen terminal, a beige
  desktop PC and a modern dashboard. The terminal (1980s) and PC (1990s) looks are built, each in a painted office,
  with a newspaper headline when your company moves to the next era.
- **Train cabs.** The train screen shows a cab from the generation of the engine pulling it: one good, typical cab
  for each of early, later and late steam, diesel, electric and high-speed, not a separate cab for every engine.
  (Planned.)
- **The map.** The first building collection includes five station styles, homes, shops, mills, ports
  and an airport. More buildings, station directions, terrain and trees are planned.

Original mode stays available: you choose which art to play with.

## Roadmap

1. **The new art set** (now): the trains, then the remaining office eras and the cabs, then the map.
2. **Original mode, exact:** the map drawing (plants, ground shading, track, labels, company signs), then the
   screens, batch by batch, each checked against frames of the real game.
3. **Simulation checks:** run the remake on our own saves of the real game and compare the rules that don't depend
   on chance (cargo pay, production, monthly costs, the year end). Fix only what disagrees.

## Working with upstream

- `main` follows pedryvo's `main`. Our changes live on their own branches (`feat/…`, `fix/…`, `docs/…`), so
  each can be offered upstream on its own.
- Fixes found by checking against the real game (bond list, finance dialogs, money rounding, track corner pieces,
  the train and player lists, and more) are kept as small branches for that reason.

## Playing

As with the original project, you need your own copy of _Railroad Tycoon II_: the remake reads the game's data
from your install, and still does with the new art set (the rules, maps and scenarios come from it). Building and
running are the same as upstream; see [their README](https://github.com/pedryvo/rrt2-decomp#readme).

## Legal

_Railroad Tycoon_ is a trademark of its respective owners. This is a non-profit fan project with no affiliation to
PopTop Software, Take-Two Interactive or any rights holder. No original code or assets are distributed here.
The two office pictures above are screenshots of the remake running on the original game's data, so they show a
little of the original's interface (the toolbar at the bottom and the company logo).

The source code is licensed under the [GNU General Public License v3.0 or later](LICENSE), like the project it is
forked from. The new art set is our own work, licensed under
[Creative Commons Attribution-ShareAlike 4.0](https://creativecommons.org/licenses/by-sa/4.0/) (CC BY-SA 4.0):
the vehicle art in `assets/vehicles/`, the office looks in `assets/looks/` and the pictures in `docs/showcase/`
(the fonts keep their own SIL Open Font License).
