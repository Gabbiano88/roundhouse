//! Sprite atlas with a one-off upscaling bake.
//!
//! The original sprites are 8-bit palette images drawn at a single scale (`sprite-catalog.md`
//! section 2.3). To look good at 2-4x on high-DPI screens every sprite is baked once, at load:
//!
//! 1. recoloured to RGBA with a binary alpha (palette index 0 is the key),
//! 2. enlarged 2x with Scale2x/EPX ([`scale2x`]), which rounds the staircase of the silhouette and
//!    of flat colour areas without touching dithered shading,
//! 3. packed into one atlas with a transparent gutter, premultiplied, with a few mip levels.
//!
//! The GPU then samples it with a "sharp bilinear" filter (see `sprite.wgsl`): texels stay crisp
//! but transitions between them are exactly one screen pixel wide at any scale.
//!
//! Replacement vehicle art ([`crate::overrides`]) is not baked: each vehicle's pictures are packed
//! as they are into a sheet of their own ([`pack_frames`]).

use crate::assets::RgbaImage;
use crate::textures::{downsample, premultiply};

/// Upscale factor of the bake.
pub const BAKE_SCALE: usize = 2;
/// Transparent border around each baked sprite, in baked texels (covers 2 mip levels).
pub const GUTTER: usize = 4;
pub const ATLAS_WIDTH: usize = 4096;
/// Largest side of a texture (wgpu's default limit).
pub const MAX_SHEET_SIDE: usize = 8192;
pub const ATLAS_MIPS: usize = 4;

/// Half the size, each pixel the premultiplied mean of a 2x2 block (a 1-pixel image stays).
pub fn halve(src: &RgbaImage) -> RgbaImage {
    let (w, h) = (src.width.div_ceil(2).max(1), src.height.div_ceil(2).max(1));
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (mut acc, mut a_sum, mut n) = ([0u32; 3], 0u32, 0u32);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (sx, sy) = (2 * x + dx, 2 * y + dy);
                if sx >= src.width || sy >= src.height {
                    continue;
                }
                let p = &src.rgba[(sy * src.width + sx) * 4..][..4];
                let a = p[3] as u32;
                for c in 0..3 {
                    acc[c] += p[c] as u32 * a;
                }
                a_sum += a;
                n += 1;
            }
            let o = &mut rgba[(y * w + x) * 4..][..4];
            for (out, sum) in o[..3].iter_mut().zip(acc) {
                if let Some(v) = sum.checked_div(a_sum) {
                    *out = v as u8;
                }
            }
            o[3] = (a_sum / n.max(1)) as u8;
        }
    }
    RgbaImage {
        width: w,
        height: h,
        x: src.x,
        y: src.y,
        rgba,
    }
}

/// Scale2x (AdvMAME2x / EPX) on an RGBA image. All fully transparent pixels count as equal.
pub fn scale2x(src: &RgbaImage) -> RgbaImage {
    let (w, h) = (src.width, src.height);
    let px = |x: isize, y: isize| -> [u8; 4] {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            return [0; 4];
        }
        let i = (y as usize * w + x as usize) * 4;
        let p = [
            src.rgba[i],
            src.rgba[i + 1],
            src.rgba[i + 2],
            src.rgba[i + 3],
        ];
        if p[3] == 0 { [0; 4] } else { p }
    };
    let mut out = vec![0u8; w * h * 4 * 4];
    for y in 0..h as isize {
        for x in 0..w as isize {
            let p = px(x, y);
            let (a, b, c, d) = (px(x, y - 1), px(x + 1, y), px(x - 1, y), px(x, y + 1));
            let e0 = if c == a && c != d && a != b { a } else { p };
            let e1 = if a == b && a != c && b != d { b } else { p };
            let e2 = if d == c && d != b && c != a { c } else { p };
            let e3 = if b == d && b != a && d != c { d } else { p };
            let ow = w * 2;
            let (ox, oy) = (x as usize * 2, y as usize * 2);
            for (dx, dy, e) in [(0, 0, e0), (1, 0, e1), (0, 1, e2), (1, 1, e3)] {
                let o = ((oy + dy) * ow + ox + dx) * 4;
                out[o..o + 4].copy_from_slice(&e);
            }
        }
    }
    RgbaImage {
        width: w * 2,
        height: h * 2,
        x: src.x,
        y: src.y,
        rgba: out,
    }
}

/// Where a sprite sits in the atlas and how it is placed relative to its anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasEntry {
    /// `[u0, v0, u1, v1]` of the baked image (gutter excluded).
    pub uv: [f32; 4],
    /// Box relative to the anchor at native scale: `[x, y, w, h]` (y down, negative = above).
    pub rect: [f32; 4],
}

/// The packed atlas: premultiplied RGBA8, level 0 first.
pub struct Atlas {
    pub width: usize,
    pub height: usize,
    pub mips: Vec<Vec<u8>>,
    pub entries: Vec<Option<AtlasEntry>>,
}

/// Bake and pack `images` (index-stable: `entries[i]` is for `images[i]`; images that do not fit
/// or are empty get `None`).
pub fn bake_atlas(images: &[RgbaImage]) -> Atlas {
    let baked: Vec<RgbaImage> = images.iter().map(scale2x).collect();
    let rects: Vec<[f32; 4]> = images
        .iter()
        .map(|i| [i.x as f32, i.y as f32, i.width as f32, i.height as f32])
        .collect();
    let shelves = Shelves::pack(&baked, ATLAS_WIDTH, GUTTER);
    compose(&baked, &rects, &shelves, ATLAS_MIPS)
}

/// A sprite that is already at the resolution it is drawn from (a high-resolution replacement, see
/// [`crate::overrides`]): not enlarged, drawn over `rect` (native scale, relative to the anchor, as
/// [`AtlasEntry::rect`]).
#[derive(Debug, Clone)]
pub struct Prebaked {
    pub image: RgbaImage,
    pub rect: [f32; 4],
}

/// Transparent border and mip levels of a vehicle's own sheet. Its pictures are typically 4x where
/// the baked sprites are 2x: twice the border and a level more make both look alike far away.
const SHEET_GUTTER: usize = 2 * GUTTER;
const SHEET_MIPS: usize = ATLAS_MIPS + 1;

/// Pack the replacement `frames` of one vehicle into a sheet of their own, at full resolution
/// (`entries[i]` is for `frames[i]`). Only frames that no texture can hold are halved.
pub fn pack_frames(frames: Vec<Prebaked>) -> Atlas {
    let rects: Vec<[f32; 4]> = frames.iter().map(|f| f.rect).collect();
    let mut images: Vec<RgbaImage> = frames.into_iter().map(|f| f.image).collect();
    loop {
        let boxes = || images.iter().map(|i| i.width + 2 * SHEET_GUTTER);
        let (widest, row) = (boxes().max().unwrap_or(0), boxes().sum::<usize>());
        // The width that wastes least, from one frame a shelf to all in a row.
        let best = (widest..=row.min(MAX_SHEET_SIDE))
            .step_by(1 << SHEET_MIPS)
            .map(|width| Shelves::pack(&images, width, SHEET_GUTTER))
            .filter(|s| s.placed.iter().all(Option::is_some))
            .min_by_key(|s| s.width * s.height);
        if let Some(shelves) = best {
            return compose(&images, &rects, &shelves, SHEET_MIPS);
        }
        images = images.iter().map(halve).collect();
    }
}

/// Where a set of images goes in a sheet `width` wide: in shelves, tallest first.
struct Shelves {
    width: usize,
    /// Height used, gutters included.
    height: usize,
    /// Top left corner of each image, gutter excluded (`None` = does not fit).
    placed: Vec<Option<(usize, usize)>>,
}

impl Shelves {
    fn pack(images: &[RgbaImage], width: usize, gutter: usize) -> Shelves {
        let mut order: Vec<usize> = (0..images.len()).collect();
        order.sort_by_key(|&i| (std::cmp::Reverse(images[i].height), i));
        let mut placed: Vec<Option<(usize, usize)>> = vec![None; images.len()];
        let (mut cx, mut cy, mut shelf_h) = (0usize, 0usize, 0usize);
        for &i in &order {
            let (w, h) = (images[i].width + 2 * gutter, images[i].height + 2 * gutter);
            if w > width {
                continue;
            }
            if cx + w > width {
                cx = 0;
                cy += shelf_h;
                shelf_h = 0;
            }
            if cy + h > MAX_SHEET_SIDE {
                continue;
            }
            placed[i] = Some((cx + gutter, cy + gutter));
            cx += w;
            shelf_h = shelf_h.max(h);
        }
        Shelves {
            width,
            height: cy + shelf_h,
            placed,
        }
    }
}

/// Draw the placed `images` into one premultiplied sheet with `levels` mip levels.
fn compose(images: &[RgbaImage], rects: &[[f32; 4]], shelves: &Shelves, levels: usize) -> Atlas {
    let side = |n: usize| n.next_multiple_of(1 << levels).max(1 << levels);
    let (width, height) = (side(shelves.width), side(shelves.height));
    let mut base = vec![0u8; width * height * 4];
    let mut entries = vec![None; images.len()];
    for (i, img) in images.iter().enumerate() {
        let Some((px, py)) = shelves.placed[i] else {
            continue;
        };
        if img.width == 0 {
            continue;
        }
        let mut rgba = img.rgba.clone();
        premultiply(&mut rgba);
        for row in 0..img.height {
            let dst = ((py + row) * width + px) * 4;
            base[dst..dst + img.width * 4]
                .copy_from_slice(&rgba[row * img.width * 4..(row + 1) * img.width * 4]);
        }
        let (fw, fh) = (width as f32, height as f32);
        entries[i] = Some(AtlasEntry {
            uv: [
                px as f32 / fw,
                py as f32 / fh,
                (px + img.width) as f32 / fw,
                (py + img.height) as f32 / fh,
            ],
            rect: rects[i],
        });
    }

    let mut mips = vec![base];
    let (mut mw, mut mh) = (width, height);
    for _ in 1..levels {
        let (next, nw, nh) = downsample(mips.last().unwrap(), mw, mh);
        mips.push(next);
        (mw, mh) = (nw, nh);
    }
    Atlas {
        width,
        height,
        mips,
        entries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; 4]) -> RgbaImage {
        let mut rgba = Vec::new();
        for y in 0..h {
            for x in 0..w {
                rgba.extend(f(x, y));
            }
        }
        RgbaImage {
            width: w,
            height: h,
            x: -1,
            y: -2,
            rgba,
        }
    }

    const R: [u8; 4] = [255, 0, 0, 255];
    const N: [u8; 4] = [0; 4];

    #[test]
    fn halve_averages_blocks_by_coverage() {
        // A 3x2 image: a red pixel beside a transparent one averages to red at half alpha;
        // the odd last column stands alone.
        let src = img(3, 2, |x, y| if (x, y) == (0, 0) || x == 2 { R } else { N });
        let half = halve(&src);
        assert_eq!((half.width, half.height), (2, 1));
        assert_eq!(&half.rgba[0..4], &[255, 0, 0, 63]);
        assert_eq!(&half.rgba[4..8], &[255, 0, 0, 255]);
    }

    #[test]
    fn scale2x_doubles_size_and_keeps_flat_areas() {
        let flat = img(3, 3, |_, _| R);
        let big = scale2x(&flat);
        assert_eq!((big.width, big.height), (6, 6));
        // The interior stays solid, only the outer transparent neighbours could round corners.
        let at = |x: usize, y: usize| &big.rgba[(y * 6 + x) * 4..][..4];
        assert_eq!(at(2, 2), R);
        assert_eq!(at(3, 3), R);
        assert_eq!((big.x, big.y), (-1, -2));
    }

    #[test]
    fn scale2x_rounds_a_diagonal_staircase() {
        // A solid lower-left triangle: the diagonal staircase gets half-steps.
        let tri = img(8, 4, |x, y| if x <= 2 * y + 1 { R } else { N });
        let big = scale2x(&tri);
        let solid = big
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .count();
        let nearest: usize = tri
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .count()
            * 4;
        assert!(solid != nearest, "solid = {solid}");
    }

    #[test]
    fn scale2x_leaves_isolated_pixels_alone() {
        // Checkerboard: the centre pixel's four neighbours are all equal, so nothing changes.
        let dots = img(3, 3, |x, y| {
            if (x + y) % 2 == 0 {
                R
            } else {
                [0, 255, 0, 255]
            }
        });
        let big = scale2x(&dots);
        for (x, y) in [(2, 2), (3, 2), (2, 3), (3, 3)] {
            assert_eq!(&big.rgba[(y * 6 + x) * 4..][..4], R);
        }
    }

    #[test]
    fn atlas_packs_without_overlap_and_maps_uvs_inside() {
        let imgs: Vec<RgbaImage> = (0..40)
            .map(|i| img(20 + i % 7, 30 + i % 5, |_, _| R))
            .collect();
        let atlas = bake_atlas(&imgs);
        assert_eq!(atlas.mips.len(), ATLAS_MIPS);
        check_layout(&atlas, GUTTER);
    }

    /// Every image is in the atlas, inside it and at least `gutter` away from the others.
    fn check_layout(atlas: &Atlas, gutter: usize) {
        assert_eq!(atlas.mips[0].len(), atlas.width * atlas.height * 4);
        let mut rects = Vec::new();
        for e in &atlas.entries {
            let e = e.expect("everything fits");
            assert!(e.uv[0] >= 0.0 && e.uv[2] <= 1.0 && e.uv[1] >= 0.0 && e.uv[3] <= 1.0);
            let (w, h) = (atlas.width as f32, atlas.height as f32);
            rects.push((e.uv[0] * w, e.uv[1] * h, e.uv[2] * w, e.uv[3] * h));
        }
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                let apart = a.2 + gutter as f32 <= b.0
                    || b.2 + gutter as f32 <= a.0
                    || a.3 + gutter as f32 <= b.1
                    || b.3 + gutter as f32 <= a.1;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
    }

    fn frame(w: usize, h: usize) -> Prebaked {
        Prebaked {
            image: img(w, h, |_, _| R),
            rect: [-1.5, -2.5, w as f32 / 4.0, h as f32 / 4.0],
        }
    }

    /// Texels an entry covers in its sheet.
    fn covered(atlas: &Atlas, e: &AtlasEntry) -> (usize, usize) {
        let (w, h) = (atlas.width as f32, atlas.height as f32);
        let side = |a: f32, b: f32, n: f32| ((b - a) * n).round() as usize;
        (side(e.uv[0], e.uv[2], w), side(e.uv[1], e.uv[3], h))
    }

    #[test]
    fn a_vehicles_frames_keep_their_resolution_and_waste_little() {
        // The eight headings of a long engine: end-on, side-on and the diagonals.
        let sizes = [(90, 330), (560, 360), (740, 190), (570, 370)];
        let frames: Vec<Prebaked> = (0..8)
            .map(|i| frame(sizes[i % 4].0, sizes[i % 4].1))
            .collect();
        let atlas = pack_frames(frames.clone());
        check_layout(&atlas, SHEET_GUTTER);
        for (f, e) in frames.iter().zip(&atlas.entries) {
            let e = e.expect("everything fits");
            assert_eq!(covered(&atlas, &e), (f.image.width, f.image.height));
            assert_eq!(e.rect, f.rect);
        }
        let used: usize = frames.iter().map(|f| f.image.width * f.image.height).sum();
        assert!(atlas.width * atlas.height < used * 3 / 2);
    }

    #[test]
    fn frames_no_texture_can_hold_are_halved() {
        let atlas = pack_frames(vec![frame(MAX_SHEET_SIDE + 2, 8), frame(40, 8)]);
        let of = |i: usize| covered(&atlas, &atlas.entries[i].expect("fits when halved"));
        assert_eq!(of(0), (MAX_SHEET_SIDE / 2 + 1, 4));
        assert_eq!(of(1), (20, 4));
    }

    #[test]
    fn oversized_sprites_are_dropped_not_fatal() {
        let huge = img(ATLAS_WIDTH, 2, |_, _| R); // baked width 2 * 4096 > atlas
        let atlas = bake_atlas(&[huge]);
        assert!(atlas.entries[0].is_none());
    }
}
