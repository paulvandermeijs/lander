//! # Synth
//!
//! Computes all sounds as WAV files in memory.

use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng, rngs::SmallRng};

const SAMPLE_RATE: u32 = 44_100;

/// Engine rumble as heard through the structure, looping without a seam.
pub fn engine_loop() -> Vec<u8> {
    let noise = looping_noise(3.0, 90.0, 1);
    let growl = looping_noise(3.0, 320.0, 2);
    let samples = noise
        .iter()
        .zip(&growl)
        .map(|(low, high)| low * 0.75 + high * 0.2)
        .collect();
    encode(normalise(samples, 0.8))
}

/// Hiss of the attitude thrusters, looping without a seam.
pub fn thruster_loop() -> Vec<u8> {
    let dull = looping_noise(1.5, 900.0, 3);
    let bright = looping_noise(1.5, 4_200.0, 4);
    let samples = bright
        .iter()
        .zip(&dull)
        .map(|(bright, dull)| bright - dull * 0.8)
        .collect();
    encode(normalise(samples, 0.5))
}

/// The beep that marked the end of transmissions in the Apollo recordings.
pub fn radio_beep() -> Vec<u8> {
    encode(tone(&[(2_525.0, 0.25)], 0.22))
}

/// A short rising signal for cargo and bonuses.
pub fn chime() -> Vec<u8> {
    encode(tone(&[(660.0, 0.09), (880.0, 0.09), (1_320.0, 0.2)], 0.22))
}

/// Two alternating tones, like the master alarm.
pub fn alarm() -> Vec<u8> {
    let pattern = [(750.0, 0.14), (1_100.0, 0.14)].repeat(3);
    encode(tone(&pattern, 0.2))
}

/// Thump of feet meeting the ground: a drum-like note that drops in pitch. The
/// dull knock keeps it audible on small speakers, which can't play the note.
pub fn thump() -> Vec<u8> {
    let note = drop_in_pitch(0.45, (135.0, 48.0), 11.0);
    let soil = burst(0.45, 220.0, 14.0, 5);
    let knock = burst(0.45, 420.0, 45.0, 8);
    let samples = note
        .iter()
        .zip(&soil)
        .zip(&knock)
        .map(|((note, soil), knock)| (note * 1.3 + soil * 0.35 + knock * 0.4).tanh())
        .collect();
    encode(normalise(samples, 0.9))
}

/// The end of a lander.
pub fn explosion() -> Vec<u8> {
    let boom = burst(2.6, 140.0, 1.9, 6);
    let crack = burst(2.6, 1_800.0, 7.0, 7);
    let samples = boom
        .iter()
        .zip(&crack)
        .map(|(boom, crack)| (boom * 1.4 + crack * 0.7).tanh())
        .collect();
    encode(normalise(samples, 0.95))
}

// Helper functions

/// Low-pass filtered noise whose end blends into its beginning.
fn looping_noise(seconds: f32, cutoff: f32, seed: u64) -> Vec<f32> {
    let length = (seconds * SAMPLE_RATE as f32) as usize;
    let overlap = length / 4;
    let noise = filtered_noise(length + overlap, cutoff, seed);
    let noise = normalise(noise, 1.0);

    (0..length)
        .map(|index| {
            if index >= overlap {
                return noise[index];
            }
            let t = index as f32 / overlap as f32;
            noise[index] * t.sqrt() + noise[length + index] * (1.0 - t).sqrt()
        })
        .collect()
}

fn filtered_noise(length: usize, cutoff: f32, seed: u64) -> Vec<f32> {
    let mut rng = SmallRng::seed_from_u64(seed);
    let smoothing = 1.0 - (-TAU * cutoff / SAMPLE_RATE as f32).exp();
    let mut first = 0.0;
    let mut second = 0.0;
    (0..length)
        .map(|_| {
            let white: f32 = rng.random_range(-1.0..1.0);
            first += (white - first) * smoothing;
            second += (first - second) * smoothing;
            second
        })
        .collect()
}

/// Filtered noise that dies out; a higher `decay` is shorter.
fn burst(seconds: f32, cutoff: f32, decay: f32, seed: u64) -> Vec<f32> {
    let length = (seconds * SAMPLE_RATE as f32) as usize;
    let noise = normalise(filtered_noise(length, cutoff, seed), 1.0);
    noise
        .into_iter()
        .enumerate()
        .map(|(index, sample)| {
            let time = index as f32 / SAMPLE_RATE as f32;
            let attack = (time * 400.0).min(1.0);
            sample * attack * (-decay * time).exp()
        })
        .collect()
}

/// A note that falls from the first to the second frequency and dies out.
fn drop_in_pitch(seconds: f32, (from, to): (f32, f32), decay: f32) -> Vec<f32> {
    let length = (seconds * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0;
    (0..length)
        .map(|index| {
            let time = index as f32 / SAMPLE_RATE as f32;
            let frequency = to + (from - to) * (-28.0 * time).exp();
            phase += frequency / SAMPLE_RATE as f32;
            (phase * TAU).sin() * (-decay * time).exp()
        })
        .collect()
}

/// Plays `(frequency, seconds)` notes one after the other.
fn tone(notes: &[(f32, f32)], volume: f32) -> Vec<f32> {
    let mut samples = Vec::new();
    for &(frequency, seconds) in notes {
        let length = (seconds * SAMPLE_RATE as f32) as usize;
        for index in 0..length {
            let time = index as f32 / SAMPLE_RATE as f32;
            // Short ramps keep the notes from clicking.
            let edge = time.min(seconds - time) * 200.0;
            samples.push((time * frequency * TAU).sin() * edge.clamp(0.0, 1.0) * volume);
        }
    }
    samples
}

fn normalise(samples: Vec<f32>, peak: f32) -> Vec<f32> {
    let loudest = samples
        .iter()
        .fold(1e-6_f32, |loudest, sample| loudest.max(sample.abs()));
    samples
        .into_iter()
        .map(|sample| sample / loudest * peak)
        .collect()
}

/// Wraps mono samples in a 16-bit WAV file.
fn encode(samples: Vec<f32>) -> Vec<u8> {
    let data_size = samples.len() as u32 * 2;
    let mut bytes = Vec::with_capacity(44 + data_size as usize);
    bytes.extend(b"RIFF");
    bytes.extend((36 + data_size).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(SAMPLE_RATE.to_le_bytes());
    bytes.extend((SAMPLE_RATE * 2).to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data_size.to_le_bytes());
    for sample in samples {
        let sample = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        bytes.extend(sample.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoded_size_matches_the_header() {
        let bytes = encode(vec![0.0; 100]);

        assert_eq!(bytes.len(), 244);
        assert_eq!(bytes[4..8], 236_u32.to_le_bytes());
    }

    #[test]
    fn loops_have_no_jump_at_the_seam() {
        let samples = looping_noise(0.5, 200.0, 1);
        let seam = (samples[0] - samples[samples.len() - 1]).abs();

        assert!(seam < 0.1);
    }

    #[test]
    fn thump_is_loudest_right_at_the_contact() {
        let bytes = thump();
        let samples = bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair).unsigned_abs());

        let (loudest, _) = samples
            .enumerate()
            .max_by_key(|(_, sample)| *sample)
            .expect("the thump has samples");

        assert!(loudest < SAMPLE_RATE as usize / 40, "sample {loudest}");
    }
}
