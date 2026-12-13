//! Mix the same cues on the movie clock, independent of hardware playback speed.
use super::{sounds, AudioCue, GameAudio, LoopTrack};
use std::cell::RefCell;

const SAMPLES: usize = sounds::SAMPLE_RATE as usize / 30;

pub(super) struct Mixer {
    music: Bed,
    road: Bed,
    effects: RefCell<Vec<f32>>,
}

struct Bed {
    samples: Vec<f32>,
    offset: usize,
}

impl Bed {
    fn mix(&mut self, track: LoopTrack, volume: f32, frame: &mut [f32]) {
        if !track.playing {
            self.offset = 0;
            return;
        }
        for sample in frame {
            *sample += self.samples[self.offset] * track.gain * volume;
            self.offset = (self.offset + 1) % self.samples.len();
        }
    }
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            music: Bed {
                samples: sounds::music_samples(),
                offset: 0,
            },
            road: Bed {
                samples: sounds::ambience_samples(),
                offset: 0,
            },
            effects: RefCell::default(),
        }
    }
}

impl Mixer {
    pub(super) fn queue(&self, cue: AudioCue, gain: f32) {
        let effect = sounds::effect_samples(cue);
        let mut pending = self.effects.borrow_mut();
        if pending.len() < effect.len() {
            pending.resize(effect.len(), 0.0);
        }
        for (sample, add) in pending.iter_mut().zip(effect) {
            *sample += add * gain;
        }
    }
}

impl GameAudio {
    pub(crate) fn movie_frame(&mut self) -> Vec<u8> {
        let volume = self.bed_volume();
        let mixer = self.movie.as_mut().expect("movie mode must be active");
        let mut frame = [0.0; SAMPLES];
        mixer.music.mix(self.music, volume, &mut frame);
        mixer.road.mix(self.ambience, volume, &mut frame);
        let pending = mixer.effects.get_mut();
        for (sample, add) in frame
            .iter_mut()
            .zip(pending.drain(..pending.len().min(SAMPLES)))
        {
            *sample += add;
        }
        frame
            .into_iter()
            .flat_map(|sample| ((sample * 32767.0) as i16).to_le_bytes())
            .collect()
    }
}
