//! Sounds we make in code rather than take from the install: the key click of the 1980s monitor
//! look (the game's `terminal` look). Nothing here comes from the original.
//!
//! The click is modelled on the buckling-spring keyboards of the time: pressing a key snaps a
//! spring against its barrel (a sharp, bright click with a plastic body under it), the spring
//! rings for a moment (a faint metallic ping), and the key bottoms out a few milliseconds later
//! (a low thock). Letting go gives a lighter click and the keycap knocking back up.

use std::f32::consts::PI;

use kira::{
    Frame,
    sound::static_sound::{StaticSoundData, StaticSoundSettings},
};

/// Sample rate of the sounds made here.
pub const RATE: u32 = 44_100;
/// Length of a click, in seconds.
const LENGTH: f32 = 0.12;

/// A two-pole band-pass resonator around `freq` with bandwidth `freq / q`.
struct Resonator {
    a1: f32,
    a2: f32,
    gain: f32,
    y1: f32,
    y2: f32,
}

impl Resonator {
    fn new(freq: f32, q: f32) -> Self {
        let w = 2.0 * PI * freq / RATE as f32;
        let r = (-PI * (freq / q) / RATE as f32).exp();
        Self {
            a1: 2.0 * r * w.cos(),
            a2: -r * r,
            gain: 1.0 - r,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn step(&mut self, x: f32) -> f32 {
        let y = self.gain * x + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// White noise in -1..1 from a xorshift generator (the seed only varies the texture).
struct Noise(u64);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }
}

/// The samples (mono, at [`RATE`], peak 0.7) of a key going down (`press`) or coming back up.
/// Different seeds give slightly different clicks, so a run of key presses does not sound
/// mechanical in the wrong way.
pub fn key_click_samples(press: bool, seed: u64) -> Vec<f32> {
    let n = (LENGTH * RATE as f32) as usize;
    let mut noise = Noise(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    // (click centre, click level, ping pitch, ping level, thock delay, thock pitch, thock level)
    let (fc, ac, fp, ap, td, ft, at) = if press {
        (3200.0, 1.0, 4100.0, 0.10, 0.006, 170.0, 0.55)
    } else {
        (2600.0, 0.55, 4700.0, 0.07, 0.0, 240.0, 0.18)
    };
    let mut click = Resonator::new(fc, 3.0);
    let mut body = Resonator::new(1200.0, 2.0);
    let mut knock = Resonator::new(500.0, 1.5);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let burst = noise.next() * (-t / 0.0015).exp();
        let mut s = ac * (click.step(burst) * 6.0 + body.step(burst) * 3.0);
        s += ap
            * (-t / 0.035).exp()
            * ((2.0 * PI * fp * t).sin() + 0.4 * (2.0 * PI * fp * 1.53 * t).sin());
        if t >= td {
            let u = t - td;
            let env = (-u / 0.014).exp();
            s += at * env * ((2.0 * PI * ft * u).sin() + 0.3 * (2.0 * PI * 2.0 * ft * u).sin());
            s += at * 2.5 * knock.step(noise.next() * (-u / 0.002).exp());
        }
        out.push(s);
    }
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    let fade = (0.005 * RATE as f32) as usize;
    for (i, s) in out.iter_mut().enumerate() {
        *s *= 0.7 / peak;
        // The last 5 ms fade to exactly nothing.
        if i + fade >= n {
            *s *= (n - 1 - i) as f32 / fade as f32;
        }
    }
    out
}

/// [`key_click_samples`] as a kira sound.
pub fn key_click(press: bool, seed: u64) -> StaticSoundData {
    StaticSoundData {
        sample_rate: RATE,
        frames: key_click_samples(press, seed)
            .into_iter()
            .map(Frame::from_mono)
            .collect(),
        settings: StaticSoundSettings::new(),
        slice: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(s: &[f32]) -> f32 {
        (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt()
    }

    #[test]
    fn clicks_are_short_loud_enough_and_never_clip() {
        for press in [true, false] {
            let s = key_click_samples(press, 3);
            assert_eq!(s.len(), (LENGTH * RATE as f32) as usize);
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!((peak - 0.7).abs() < 1e-3, "peak {peak}");
            // Most of the energy is in the first 40 ms; the tail dies away to silence.
            let head = rms(&s[..(0.04 * RATE as f32) as usize]);
            let tail = rms(&s[s.len() - 200..]);
            assert!(head > 10.0 * tail, "head {head} tail {tail}");
            assert_eq!(*s.last().unwrap(), 0.0);
        }
    }

    #[test]
    fn a_seed_gives_the_same_click_and_seeds_differ() {
        assert_eq!(key_click_samples(true, 1), key_click_samples(true, 1));
        assert_ne!(key_click_samples(true, 1), key_click_samples(true, 2));
    }

    #[test]
    fn the_press_has_a_heavier_bottom_than_the_release() {
        // Energy after the click (8..40 ms): the press's thock against the release's knock.
        let part =
            |s: &[f32]| rms(&s[(0.008 * RATE as f32) as usize..(0.04 * RATE as f32) as usize]);
        assert!(part(&key_click_samples(true, 5)) > part(&key_click_samples(false, 5)));
    }
}
