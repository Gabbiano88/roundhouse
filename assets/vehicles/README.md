# Roundhouse vehicle art

Our own art for the game's trains: freight and passenger cars, steam engines and their tenders, modelled in 3D
(Blender) and rendered at four times the original's size. Nothing here is traced from or based on the original
game's art; only each vehicle's size and its place on the track follow the original's sprites.

## Using it

Point the game at this folder:

```bash
RT2_VEHICLE_ART=assets/vehicles cargo run --release
```

A vehicle with a folder here is drawn with our art; every other vehicle keeps the game's own sprite.

## What's here

Each folder is named after the vehicle's sprite bank (for example `s440_` for the 4-4-0 engine, `t440_` for its
tender, `fcoal` for the coal car). It holds one PNG per heading (`f000.png` …) and `frames.txt`, which says where
each image is drawn relative to the vehicle's anchor, in the original's pixels:

```text
# record file x y w h
0 f000.png -25.425 -36.725 38.850 59.200
```

So far: all 69 freight and passenger cars, and 99 of the 101 engines, tenders and second units: every steam engine
with its tender, every diesel and electric, and four of the six high-speed trains. The last two are in review.

## Licence

The art in this folder is © 2026 the Roundhouse contributors and is licensed under the
[Creative Commons Attribution-ShareAlike 4.0 International licence](https://creativecommons.org/licenses/by-sa/4.0/)
(CC BY-SA 4.0). You may share and change it, also commercially, as long as you credit "Roundhouse"
(https://github.com/Gabbiano88/roundhouse) and share your changes under the same licence. See `LICENSE`.

The rest of the repository (the code) stays under the GPL v3 or later.
