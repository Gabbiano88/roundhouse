//! The key clicks of the 1980s monitor look (the game's `terminal` look): a heavy key going down
//! (a thock) and its spring bringing it back up (a lighter clack). Made with Stable Audio Open 1.0
//! from text prompts, cut and levelled by us (`assets/looks/terminal/keys/`); nothing here comes
//! from the original game.

use kira::{
    Frame,
    sound::static_sound::{StaticSoundData, StaticSoundSettings},
};

/// Presses, then releases: 16-bit mono PCM WAV files.
const DOWN: [&[u8]; 4] = [
    include_bytes!("../../../assets/looks/terminal/keys/down_0.wav"),
    include_bytes!("../../../assets/looks/terminal/keys/down_1.wav"),
    include_bytes!("../../../assets/looks/terminal/keys/down_2.wav"),
    include_bytes!("../../../assets/looks/terminal/keys/down_3.wav"),
];
const UP: [&[u8]; 4] = [
    include_bytes!("../../../assets/looks/terminal/keys/up_0.wav"),
    include_bytes!("../../../assets/looks/terminal/keys/up_1.wav"),
    include_bytes!("../../../assets/looks/terminal/keys/up_2.wav"),
    include_bytes!("../../../assets/looks/terminal/keys/up_3.wav"),
];

/// Sample rate and samples (-1..1) of a 16-bit PCM mono WAV, or `None` if it is anything else.
fn wav_samples(bytes: &[u8]) -> Option<(u32, Vec<f32>)> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(bytes.get(i..i + 2)?.try_into().ok()?));
    let u32_at = |i: usize| Some(u32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
    if bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut at, mut rate, mut fmt_ok) = (12, 0, false);
    while at + 8 <= bytes.len() {
        let len = u32_at(at + 4)? as usize;
        let body = at + 8;
        match bytes.get(at..at + 4)? {
            b"fmt " => {
                // PCM, one channel, 16 bits.
                fmt_ok = u16_at(body)? == 1 && u16_at(body + 2)? == 1 && u16_at(body + 14)? == 16;
                rate = u32_at(body + 4)?;
            }
            b"data" if fmt_ok => {
                let data = bytes.get(body..body + len)?;
                let samples = data
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&c| f32::from(i16::from_le_bytes(c)) / 32768.0)
                    .collect();
                return Some((rate, samples));
            }
            _ => {}
        }
        at = body + len + (len & 1);
    }
    None
}

fn sound(bytes: &[u8]) -> StaticSoundData {
    let (sample_rate, samples) = wav_samples(bytes).expect("key click asset is 16-bit mono PCM");
    StaticSoundData {
        sample_rate,
        frames: samples.into_iter().map(Frame::from_mono).collect(),
        settings: StaticSoundSettings::new(),
        slice: None,
    }
}

/// The variants of a key going down (`press`) or coming back up.
pub fn key_clicks(press: bool) -> Vec<StaticSoundData> {
    (if press { DOWN } else { UP })
        .iter()
        .map(|b| sound(b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_click_decodes_short_and_unclipped() {
        for bytes in DOWN.iter().chain(&UP) {
            let (rate, s) = wav_samples(bytes).unwrap();
            assert_eq!(rate, 44_100);
            let ms = s.len() * 1000 / 44_100;
            assert!((25..=200).contains(&ms), "{ms} ms");
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.1 && peak < 0.75, "peak {peak}");
        }
    }

    #[test]
    fn releases_are_quieter_than_presses() {
        let peak = |b: &&[u8]| {
            wav_samples(b)
                .unwrap()
                .1
                .iter()
                .fold(0.0f32, |m, x| m.max(x.abs()))
        };
        let down = DOWN.iter().map(peak).fold(f32::MAX, f32::min);
        let up = UP.iter().map(peak).fold(0.0, f32::max);
        assert!(up < down, "release {up} press {down}");
    }

    #[test]
    fn other_wav_kinds_are_refused() {
        assert!(wav_samples(b"RIFF\0\0\0\0WAVEjunk").is_none());
        assert!(wav_samples(&[]).is_none());
        let mut stereo = DOWN[0].to_vec();
        stereo[22] = 2;
        assert!(wav_samples(&stereo).is_none());
    }
}
