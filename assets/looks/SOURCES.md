# Where the office looks come from

Everything here was made for Roundhouse. Nothing is taken, traced or sampled from the original game. The
rooms, monitors, keyboards and furniture are modelled by us in Blender from scratch (no downloaded models,
textures or HDRIs). Licence: CC BY-SA 4.0, see `LICENSE`.

| Files | How they were made |
|---|---|
| `terminal/plate.png`, `pc/plate.png` (the monitor bezels), `*/button_*.png`, `*/tab_*.png`, `*/smoke.png` | Our Blender scenes rendered in a "paint mode" (ambient occlusion, grime, a painter's palette), then brushed over by our own `paint.py` filter. No AI tools. |
| `terminal/backdrop.png`, `pc/backdrop.png` (the office around the monitor) | Our Blender render, repainted as an oil painting with AI image-to-image: **DreamShaper XL Lightning** (an SDXL model, CreativeML Open RAIL++-M) guided by **ControlNet Canny SDXL 1.0** (same licence) on the render's outlines, so the layout is the render's. Then our `recolour.py` puts the render's own colours back, and the sides are darkened. |
| `terminal/news.png`, `pc/news.png` (the newspaper photos) | A still of the same Blender office, repainted the same way (DreamShaper XL Lightning + ControlNet Canny), recoloured, then turned into a halftone by our `halftone.py`. |
| `terminal/keys/*.wav` (key clicks) | Generated with **Stable Audio Open 1.0** (Stability AI Community License; outputs belong to their maker), then cut into single strokes and picked by ear. |
| `office.toml` | Our own layout data. |

The AI models' licences claim no rights in what they generate. Parts of an AI-generated picture or sound may
not be protected by copyright in some countries; the CC BY-SA licence covers what is ours in these files (the
scenes, layout, colour work and editing).
