//! Sound design: every effect, the travel music loop, and the road ambience
//! are synthesized at startup so the game ships no audio files.
//!
//! The toolkit synth sums enveloped oscillators; this module adds a one-pole
//! low-pass per layer so noise reads as hooves, wood and wind rather than hiss.

use super::AudioCue;
use macroquad_toolkit::synth::{render_unclamped, wav_bytes, SynthConfig, Voice, Wave};

pub(super) const SAMPLE_RATE: u32 = 22_050;

/// One group of voices sharing a low-pass cutoff (`None` = unfiltered).
struct Layer {
    voices: Vec<Voice>,
    cutoff: Option<f32>,
}

fn layer(cutoff: Option<f32>, voices: Vec<Voice>) -> Layer {
    Layer { voices, cutoff }
}

fn config(master_gain: f32) -> SynthConfig {
    SynthConfig {
        sample_rate: SAMPLE_RATE,
        master_gain,
    }
}

/// Render layers, filter each, and sum them into one buffer.
fn mix_layers(layers: &[Layer], master_gain: f32, seed: u64) -> Vec<f32> {
    let cfg = config(master_gain);
    let mut out: Vec<f32> = Vec::new();
    for (index, layer) in layers.iter().enumerate() {
        if layer.voices.is_empty() {
            continue;
        }
        let mut samples =
            render_unclamped(&layer.voices, &cfg, seed.wrapping_add(index as u64 * 7919));
        if let Some(cutoff) = layer.cutoff {
            low_pass(&mut samples, cutoff);
        }
        if samples.len() > out.len() {
            out.resize(samples.len(), 0.0);
        }
        for (dst, src) in out.iter_mut().zip(samples) {
            *dst += src;
        }
    }
    out
}

pub(super) fn low_pass(samples: &mut [f32], cutoff: f32) {
    let dt = 1.0 / SAMPLE_RATE as f32;
    let rc = 1.0 / (std::f32::consts::TAU * cutoff.max(1.0));
    let alpha = dt / (rc + dt);
    let mut state = 0.0f32;
    for sample in samples.iter_mut() {
        state += alpha * (*sample - state);
        *sample = state;
    }
}

/// Peak level per effect: interface ticks sit under combat, and the big
/// moments (boss, carriage hits, results) sit on top.
fn effect_peak(cue: AudioCue) -> f32 {
    match cue {
        AudioCue::UiConfirm | AudioCue::UiCancel => 0.32,
        AudioCue::Shot | AudioCue::Spell | AudioCue::Swing | AudioCue::GuardHurt => 0.38,
        AudioCue::EnemyDown | AudioCue::Hazard | AudioCue::Repair | AudioCue::GuardDown => 0.48,
        AudioCue::WaveHorn | AudioCue::Victory | AudioCue::Defeat => 0.55,
        AudioCue::CarriageImpact
        | AudioCue::BossTelegraph
        | AudioCue::BossSlam
        | AudioCue::BossPhase => 0.70,
        AudioCue::Music | AudioCue::RoadAmbience => 0.5,
    }
}

/// Scale so the loudest sample reaches `peak`.
fn normalize(samples: &mut [f32], peak: f32) {
    let loudest = samples.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if loudest > f32::EPSILON {
        let scale = peak / loudest;
        for sample in samples.iter_mut() {
            *sample *= scale;
        }
    }
}

pub(super) fn encode(samples: &[f32]) -> Vec<u8> {
    let pcm: Vec<i16> = samples
        .iter()
        .map(|s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
        .collect();
    wav_bytes(&pcm, &config(1.0))
}

/// Rendered samples for a one-shot effect.
pub(super) fn effect_samples(cue: AudioCue) -> Vec<f32> {
    let seed = cue as u64 + 0x00CA_771E;
    let tone = Voice::tone;
    let layers = match cue {
        AudioCue::UiConfirm => vec![layer(
            Some(4_000.0),
            vec![
                tone(0.0, 0.07, 660.0, 0.38).wave(Wave::Triangle),
                tone(0.045, 0.09, 990.0, 0.32).wave(Wave::Triangle),
            ],
        )],
        AudioCue::UiCancel => vec![layer(
            Some(3_000.0),
            vec![
                tone(0.0, 0.07, 520.0, 0.36).wave(Wave::Triangle),
                tone(0.05, 0.10, 370.0, 0.32).wave(Wave::Triangle),
            ],
        )],
        AudioCue::Shot => vec![
            layer(
                Some(3_200.0),
                vec![tone(0.0, 0.12, 820.0, 0.40)
                    .glide(260.0)
                    .wave(Wave::Triangle)
                    .attack(0.02)],
            ),
            layer(
                Some(5_000.0),
                vec![tone(0.0, 0.05, 1.0, 0.22).wave(Wave::Noise).attack(0.05)],
            ),
        ],
        AudioCue::Spell => vec![
            layer(
                None,
                vec![
                    tone(0.0, 0.22, 520.0, 0.26).glide(1_300.0),
                    tone(0.02, 0.20, 780.0, 0.18).glide(1_900.0),
                ],
            ),
            layer(
                Some(2_400.0),
                vec![tone(0.0, 0.18, 1.0, 0.14).wave(Wave::Noise).attack(0.3)],
            ),
        ],
        AudioCue::Swing => vec![
            layer(
                Some(1_600.0),
                vec![tone(0.0, 0.08, 1.0, 0.55).wave(Wave::Noise).attack(0.35)],
            ),
            layer(None, vec![tone(0.05, 0.07, 180.0, 0.30).glide(95.0)]),
        ],
        AudioCue::EnemyDown => vec![
            layer(
                Some(900.0),
                vec![tone(0.0, 0.16, 1.0, 0.55).wave(Wave::Noise).attack(0.02)],
            ),
            layer(None, vec![tone(0.0, 0.22, 240.0, 0.42).glide(70.0)]),
        ],
        AudioCue::CarriageImpact => vec![
            layer(
                Some(520.0),
                vec![tone(0.0, 0.30, 1.0, 0.95).wave(Wave::Noise).attack(0.01)],
            ),
            layer(
                None,
                vec![
                    tone(0.0, 0.32, 95.0, 0.60).glide(42.0),
                    tone(0.02, 0.16, 310.0, 0.18)
                        .glide(180.0)
                        .wave(Wave::Triangle),
                ],
            ),
        ],
        AudioCue::GuardHurt => vec![
            layer(
                Some(1_800.0),
                vec![tone(0.0, 0.06, 1.0, 0.30).wave(Wave::Noise)],
            ),
            layer(
                None,
                vec![tone(0.0, 0.14, 420.0, 0.28)
                    .glide(280.0)
                    .wave(Wave::Triangle)],
            ),
        ],
        AudioCue::GuardDown => vec![layer(
            Some(2_200.0),
            vec![
                tone(0.0, 0.22, 392.0, 0.34).wave(Wave::Triangle),
                tone(0.18, 0.45, 294.0, 0.34)
                    .glide(196.0)
                    .wave(Wave::Triangle),
            ],
        )],
        AudioCue::Hazard => vec![
            layer(
                Some(380.0),
                vec![tone(0.0, 0.34, 1.0, 0.85).wave(Wave::Noise).attack(0.12)],
            ),
            layer(
                None,
                vec![tone(0.0, 0.30, 150.0, 0.30)
                    .glide(70.0)
                    .wave(Wave::Triangle)],
            ),
        ],
        AudioCue::WaveHorn => vec![layer(
            Some(1_100.0),
            vec![
                tone(0.0, 0.95, 196.0, 0.34).wave(Wave::Square).attack(0.25),
                tone(0.05, 0.90, 294.0, 0.20)
                    .wave(Wave::Square)
                    .attack(0.25),
            ],
        )],
        AudioCue::BossTelegraph => vec![
            layer(
                Some(800.0),
                vec![tone(0.0, 0.55, 110.0, 0.40)
                    .glide(175.0)
                    .wave(Wave::Square)
                    .attack(0.6)],
            ),
            layer(None, vec![tone(0.0, 0.55, 55.0, 0.40).attack(0.6)]),
        ],
        AudioCue::BossSlam => vec![
            layer(
                Some(300.0),
                vec![tone(0.0, 0.50, 1.0, 1.0).wave(Wave::Noise).attack(0.01)],
            ),
            layer(None, vec![tone(0.0, 0.55, 72.0, 0.75).glide(32.0)]),
        ],
        AudioCue::BossPhase => vec![
            layer(
                Some(1_000.0),
                vec![
                    tone(0.0, 0.80, 147.0, 0.30).wave(Wave::Square).attack(0.15),
                    tone(0.0, 0.80, 220.0, 0.22).wave(Wave::Square).attack(0.15),
                    tone(0.0, 0.80, 175.0, 0.18).wave(Wave::Square).attack(0.15),
                ],
            ),
            layer(
                Some(250.0),
                vec![tone(0.0, 0.30, 1.0, 0.8).wave(Wave::Noise).attack(0.01)],
            ),
        ],
        AudioCue::Repair => vec![
            layer(
                Some(5_000.0),
                vec![
                    tone(0.0, 0.05, 2_400.0, 0.20).wave(Wave::Triangle),
                    tone(0.12, 0.05, 2_600.0, 0.20).wave(Wave::Triangle),
                ],
            ),
            layer(
                None,
                vec![
                    tone(0.22, 0.12, 523.0, 0.30),
                    tone(0.30, 0.12, 659.0, 0.30),
                    tone(0.38, 0.22, 784.0, 0.32),
                ],
            ),
        ],
        AudioCue::Victory => vec![layer(
            Some(3_500.0),
            vec![
                tone(0.0, 0.18, 392.0, 0.32).wave(Wave::Triangle),
                tone(0.14, 0.18, 494.0, 0.32).wave(Wave::Triangle),
                tone(0.28, 0.18, 587.0, 0.34).wave(Wave::Triangle),
                tone(0.42, 0.70, 784.0, 0.36).wave(Wave::Triangle),
                tone(0.42, 0.70, 494.0, 0.20).wave(Wave::Triangle),
                tone(0.42, 0.70, 196.0, 0.26),
            ],
        )],
        AudioCue::Defeat => vec![layer(
            Some(1_800.0),
            vec![
                tone(0.0, 0.30, 330.0, 0.32).wave(Wave::Triangle),
                tone(0.26, 0.30, 294.0, 0.32).wave(Wave::Triangle),
                tone(0.52, 0.80, 247.0, 0.32)
                    .glide(220.0)
                    .wave(Wave::Triangle),
                tone(0.52, 0.80, 110.0, 0.28),
            ],
        )],
        AudioCue::Music | AudioCue::RoadAmbience => Vec::new(),
    };
    let mut samples = mix_layers(&layers, 0.24, seed);
    normalize(&mut samples, effect_peak(cue));
    samples
}

// ---------------------------------------------------------------- music ----

/// Beats per minute of the travel tune.
const BPM: f32 = 100.0;
const BEAT: f32 = 60.0 / BPM;
const BAR: f32 = BEAT * 4.0;
const BARS: usize = 8;

pub(super) fn music_length() -> f32 {
    BAR * BARS as f32
}

/// Frequency of a MIDI note number.
fn midi(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

/// An eight-bar D-dorian road tune: bass, soft chord pad, a fiddle-like lead
/// and a light hand-drum, rendered as one seamless loop.
pub(super) fn music_samples() -> Vec<f32> {
    // (root, chord tones) per bar. D-C-Bb-A, then D-F-C-A.
    let chords: [(i32, [i32; 3]); BARS] = [
        (38, [62, 65, 69]),
        (36, [60, 64, 67]),
        (34, [58, 62, 65]),
        (33, [57, 61, 64]),
        (38, [62, 65, 69]),
        (41, [60, 65, 69]),
        (36, [60, 64, 67]),
        (33, [57, 61, 64]),
    ];
    // Melody as (beat offset within bar, length in beats, midi note); one
    // phrase per bar, 0 = rest.
    let melody: [&[(f32, f32, i32)]; BARS] = [
        &[
            (0.0, 1.0, 74),
            (1.0, 0.5, 72),
            (1.5, 0.5, 74),
            (2.0, 1.5, 77),
            (3.5, 0.5, 76),
        ],
        &[
            (0.0, 1.0, 76),
            (1.0, 0.5, 74),
            (1.5, 0.5, 72),
            (2.0, 2.0, 67),
        ],
        &[
            (0.0, 0.5, 70),
            (0.5, 0.5, 72),
            (1.0, 1.0, 74),
            (2.0, 1.0, 77),
            (3.0, 1.0, 74),
        ],
        &[(0.0, 1.5, 73), (1.5, 0.5, 74), (2.0, 2.0, 76)],
        &[
            (0.0, 1.0, 81),
            (1.0, 0.5, 79),
            (1.5, 0.5, 77),
            (2.0, 1.0, 76),
            (3.0, 1.0, 74),
        ],
        &[
            (0.0, 1.0, 72),
            (1.0, 1.0, 77),
            (2.0, 1.5, 81),
            (3.5, 0.5, 79),
        ],
        &[
            (0.0, 1.0, 79),
            (1.0, 0.5, 77),
            (1.5, 0.5, 76),
            (2.0, 2.0, 72),
        ],
        &[
            (0.0, 1.0, 73),
            (1.0, 1.0, 76),
            (2.0, 1.5, 74),
            (3.5, 0.5, 0),
        ],
    ];

    let mut bass = Vec::new();
    let mut pad = Vec::new();
    let mut lead = Vec::new();
    let mut drum_body = Vec::new();
    let mut drum_skin = Vec::new();

    for (bar, ((root, tones), phrase)) in chords.iter().zip(melody).enumerate() {
        let start = bar as f32 * BAR;
        // Bass: root on 1, fifth on 3.
        bass.push(Voice::tone(start, BEAT * 1.9, midi(*root), 0.55).attack(0.03));
        bass.push(Voice::tone(start + BEAT * 2.0, BEAT * 1.9, midi(root + 7), 0.45).attack(0.03));
        // Pad swells across the bar.
        for tone in tones {
            pad.push(Voice::tone(start, BAR * 0.98, midi(*tone), 0.10).attack(0.45));
        }
        for &(offset, length, note) in phrase {
            if note == 0 {
                continue;
            }
            lead.push(
                Voice::tone(
                    start + offset * BEAT,
                    length * BEAT * 0.95,
                    midi(note),
                    0.20,
                )
                .wave(Wave::Triangle)
                .attack(0.12),
            );
        }
        // Hand drum: low on 1 and 3, light taps on the off-beats.
        for beat in 0..4 {
            let at = start + beat as f32 * BEAT;
            if beat % 2 == 0 {
                drum_body.push(Voice::tone(at, 0.20, 110.0, 0.50).glide(60.0).attack(0.01));
            }
            drum_skin.push(
                Voice::tone(at + BEAT * 0.5, 0.05, 1.0, 0.16)
                    .wave(Wave::Noise)
                    .attack(0.05),
            );
        }
    }

    let layers = [
        layer(Some(400.0), bass),
        layer(Some(1_400.0), pad),
        layer(Some(2_600.0), lead),
        layer(None, drum_body),
        layer(Some(2_000.0), drum_skin),
    ];
    let mut samples = mix_layers(&layers, 0.30, 0xCA77_1A6E);
    fit_loop(&mut samples, music_length());
    normalize(&mut samples, 0.70);
    samples
}

// ------------------------------------------------------------- ambience ----

const AMBIENCE_SECONDS: f32 = 4.8;

/// The sound of the road: a galloping team, wheel rumble with a periodic
/// joint knock, and wind that swells once per loop.
pub(super) fn ambience_samples() -> Vec<f32> {
    let total = (AMBIENCE_SECONDS * SAMPLE_RATE as f32) as usize;
    let mut rng = 0x0A3B_1E5Eu32;
    let mut noise = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        (rng as f32 / u32::MAX as f32) * 2.0 - 1.0
    };

    // Rumble and wind are continuous filtered noise. Render a little extra
    // before the loop so the filters have settled by the first sample.
    let warmup = SAMPLE_RATE as usize / 2;
    let raw: Vec<f32> = (0..total + warmup).map(|_| noise()).collect();
    let mut rumble = raw.clone();
    low_pass(&mut rumble, 90.0);
    low_pass(&mut rumble, 90.0);
    let mut wind = raw;
    low_pass(&mut wind, 700.0);
    let mut wind_low = wind.clone();
    low_pass(&mut wind_low, 220.0);

    let mut out = vec![0.0f32; total];
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let phase = t / AMBIENCE_SECONDS * std::f32::consts::TAU;
        let swell = 0.55 + 0.45 * (phase.sin() * 0.5 + 0.5);
        let band = wind[i + warmup] - wind_low[i + warmup];
        *sample = rumble[i + warmup] * 2.6 + band * 0.22 * swell;
    }

    // Hooves: a three-beat gallop per stride, eight strides per loop.
    let stride = AMBIENCE_SECONDS / 8.0;
    let mut hoof_body = Vec::new();
    let mut hoof_click = Vec::new();
    let mut knock = Vec::new();
    for s in 0..8 {
        let base = s as f32 * stride;
        for (offset, gain) in [(0.0, 0.55), (0.11, 0.42), (0.22, 0.62)] {
            let at = base + offset;
            hoof_body.push(Voice::tone(at, 0.07, 150.0, gain).glide(85.0).attack(0.02));
            hoof_click.push(
                Voice::tone(at, 0.03, 1.0, gain * 0.5)
                    .wave(Wave::Noise)
                    .attack(0.02),
            );
        }
        if s % 2 == 1 {
            knock.push(
                Voice::tone(base + 0.42, 0.05, 260.0, 0.18)
                    .wave(Wave::Triangle)
                    .attack(0.02),
            );
        }
    }
    let hooves = mix_layers(
        &[
            layer(None, hoof_body),
            layer(Some(1_600.0), hoof_click),
            layer(Some(1_200.0), knock),
        ],
        0.5,
        0x0A3B_0F00,
    );
    for (dst, src) in out.iter_mut().zip(hooves) {
        *dst += src;
    }
    for sample in &mut out {
        *sample *= 0.45;
    }
    fit_loop(&mut out, AMBIENCE_SECONDS);
    normalize(&mut out, 0.60);
    out
}

/// Trim or pad to an exact loop length, folding any tail that rings past the
/// end back onto the start so the seam does not click.
fn fit_loop(samples: &mut Vec<f32>, seconds: f32) {
    let length = (seconds * SAMPLE_RATE as f32).round() as usize;
    if samples.len() > length {
        let tail: Vec<f32> = samples.drain(length..).collect();
        for (dst, src) in samples.iter_mut().zip(tail) {
            *dst += src;
        }
    } else {
        samples.resize(length, 0.0);
    }
    // Short crossfade to zero-mean at the seam.
    let fade = (SAMPLE_RATE as usize / 200).min(length / 4);
    let first = samples[0];
    let last = samples[length - 1];
    let mid = (first + last) * 0.5;
    for i in 0..fade {
        let w = 1.0 - i as f32 / fade as f32;
        samples[i] += (mid - first) * w;
        samples[length - 1 - i] += (mid - last) * w;
    }
}
