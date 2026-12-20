//! Replacement vehicle art from a folder on the player's machine (`RT2_VEHICLE_ART`).
//!
//! For a vehicle bank `cr{view}{stem}.imb`, the folder `$RT2_VEHICLE_ART/{stem}/` (the stem in
//! lower case, as the bank's file name, e.g. `s440_`; the executable's table has it in capitals) may hold
//! `frames.txt` and the PNGs it names, one line per record (the eight headings):
//!
//! ```text
//! # record file x y w h
//! 0 f000.png -9.5 -32.25 19.0 47.5
//! ```
//!
//! `x y w h` is where the image is drawn, relative to the vehicle's anchor at native scale (as
//! [`crate::atlas::AtlasEntry::rect`]); the PNG (8-bit RGBA, straight alpha) can be at any
//! resolution, typically 4x. The same frames serve every view rotation. Records the file does not
//! name keep the game's own sprite. The repository's `assets/vehicles/` is such a folder: Roundhouse's
//! own vehicle art (CC BY-SA 4.0), used with `RT2_VEHICLE_ART=assets/vehicles`.
//!
//! The renderer reads a vehicle's frames when the first car of its kind is on the map and keeps
//! them in a texture of their own, at full resolution: a game shows a few dozen kinds at a time,
//! and all of them in the sprite atlas would leave each a quarter of its detail.

use std::path::{Path, PathBuf};

use crate::assets::RgbaImage;
use crate::atlas::Prebaked;

/// The override folder, when `RT2_VEHICLE_ART` names one.
pub fn vehicle_art_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("RT2_VEHICLE_ART")?);
    dir.is_dir().then_some(dir)
}

/// The replacement frames for vehicle `stem` in `dir`, by record.
pub fn vehicle_frames(dir: &Path, stem: &str) -> Vec<(usize, Prebaked)> {
    let folder = dir.join(stem.to_ascii_lowercase());
    let Ok(list) = std::fs::read_to_string(folder.join("frames.txt")) else {
        return Vec::new();
    };
    parse_frames(&list)
        .into_iter()
        .filter_map(|(record, file, rect)| {
            let image = read_png(&folder.join(file))?;
            Some((record, Prebaked { image, rect }))
        })
        .collect()
}

/// `record file x y w h` lines; blank lines and `#` comments are skipped, as are malformed lines.
fn parse_frames(text: &str) -> Vec<(usize, String, [f32; 4])> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            let [rec, file, x, y, w, h] = f.as_slice() else {
                return None;
            };
            let n = |s: &str| s.parse::<f32>().ok();
            Some((
                rec.parse().ok()?,
                file.to_string(),
                [n(x)?, n(y)?, n(w)?, n(h)?],
            ))
        })
        .collect()
}

fn read_png(path: &Path) -> Option<RgbaImage> {
    let file = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new(std::io::BufReader::new(file));
    dec.set_transformations(png::Transformations::EXPAND);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.bit_depth != png::BitDepth::Eight || info.color_type != png::ColorType::Rgba {
        return None;
    }
    Some(RgbaImage {
        width: info.width as usize,
        height: info.height as usize,
        x: 0,
        y: 0,
        rgba: buf[..info.buffer_size()].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_lines_are_read_and_bad_ones_skipped() {
        let got = parse_frames(
            "# record file x y w h\n0 f000.png -9.5 -32.25 19 47.5\n\n1 f001.png nope 0 1 1\n7 f007.png 1 2 3 4\n",
        );
        assert_eq!(
            got,
            vec![
                (0, "f000.png".to_string(), [-9.5, -32.25, 19.0, 47.5]),
                (7, "f007.png".to_string(), [1.0, 2.0, 3.0, 4.0]),
            ]
        );
    }
}
