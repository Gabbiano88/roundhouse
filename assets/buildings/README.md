# Roundhouse buildings

This collection contains **66 building models and 13 variants** rendered from original Blender geometry. Each entry has four isometric views with transparent backgrounds and shadows. The collection is an art preview. The game still needs a building loader and animation support.

| Family | Models | Coverage |
| --- | ---: | --- |
| Stations | 15 | Depots, medium stations and terminals in five styles, one track orientation each |
| Homes and businesses | 32 | Eight houses, eight townhouses, eight commercial buildings and eight shops |
| Grain elevators | 4 | Four finishes for the field layouts |
| Mills and industry | 8 | Auto plant, textile mill, paper mill, distillery and four military buildings |
| Ports | 4 | Four pier approaches with a shared crane |
| Airport | 3 | Terminal, tower and apron, hangar and runway |

## Reading the exports

[The catalog](catalog.json) gives the relative directory for each entry. Under [models](models), each folder contains `v0.png` through `v3.png` and a `frames.txt` manifest. Each row lists the view, filename, horizontal and vertical offsets from the building anchor, width and height. The last four values use map pixels at the standard zoom. The PNGs have four image pixels per map pixel along each axis. For example, a width of 100 in the manifest corresponds to a 400-pixel image.

The four views rotate the camera around the same site. Station track directions, field placement and multi-part site alignment still need in-game checks.

## Variants and motion

The [variants](variants) directory contains complete alternative views. The catalog links them to their base models.

- Houses 26, 27, 30 and 32 have optional roof turbines from 1970 onward.
- Townhouse 90 has five options including fire escapes, a garden, a water tank and two air conditioning configurations.
- Commercial building 98 has four rooftop equipment layouts.

For moving roof equipment, the catalog lists close-up frames in each variant’s `motion` directory. The first number after `roof` is the view and the last is the frame. Additional window fans have separate sequences. These are detail renders for inspecting motion and do not replace full building views.

The [crane sheet](motion/port_crane.png) contains 48 rendered poses, six columns by eight rows. Each cell is 752 × 512 pixels. The pier exports contain the stationary supports. The crane, cable and load need separate playback. Smoke, radar and production-line effects also require runtime support.

## Source and licence

The Roundhouse contributors made the geometry, materials and renders for these assets. The package includes no original game sprites, comparison sheets or game data.

Building artwork © 2026 Roundhouse contributors. [CC BY-SA 4.0](LICENSE). Credit [Roundhouse](https://github.com/Gabbiano88/roundhouse) and share adaptations under the same licence. Repository code remains under GPL v3 or later.
