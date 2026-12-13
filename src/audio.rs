//! Event-driven audio boundary. Every sound is synthesized at startup (see
//! [`sounds`]) so a missing audio pack never prevents the game from booting.
//!
//! Two loops run underneath the effects: the travel music on the title, map,
//! camp and road, and a road ambience (hooves, wheels, wind) while driving.

#[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
mod movie;
mod observer;
mod sounds;

use crate::settings::RuntimeSettings;
use crate::state::{MissionRun, Screen};
use macroquad::audio::PlaySoundParams;
use macroquad_toolkit::audio::SoundManager;
pub use observer::MissionSoundObserver;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioCue {
    UiConfirm,
    UiCancel,
    Shot,
    Spell,
    Swing,
    EnemyDown,
    CarriageImpact,
    GuardHurt,
    GuardDown,
    Hazard,
    WaveHorn,
    BossTelegraph,
    BossSlam,
    BossPhase,
    Repair,
    Victory,
    Defeat,
    Music,
    RoadAmbience,
}

/// A looping bed whose volume follows the music slider.
#[derive(Debug, Clone, Copy)]
struct LoopTrack {
    cue: AudioCue,
    gain: f32,
    playing: bool,
}

impl LoopTrack {
    const fn new(cue: AudioCue, gain: f32) -> Self {
        Self {
            cue,
            gain,
            playing: false,
        }
    }
}

pub struct GameAudio {
    pub manager: SoundManager<AudioCue>,
    page_focused: bool,
    music: LoopTrack,
    ambience: LoopTrack,
    #[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
    movie: Option<movie::Mixer>,
    observer: MissionSoundObserver,
}

impl GameAudio {
    pub fn new() -> Self {
        Self {
            manager: SoundManager::new(),
            page_focused: true,
            music: LoopTrack::new(AudioCue::Music, 0.30),
            ambience: LoopTrack::new(AudioCue::RoadAmbience, 0.38),
            #[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
            movie: crate::game::recording().then(movie::Mixer::default),
            observer: MissionSoundObserver::default(),
        }
    }

    pub async fn load_generated(&mut self) {
        for cue in AudioCue::all_effects() {
            let bytes = sounds::encode(&sounds::effect_samples(cue));
            let _ = self.manager.load_sound_bytes(cue, &bytes).await;
        }
        let music = sounds::encode(&sounds::music_samples());
        let _ = self.manager.load_sound_bytes(AudioCue::Music, &music).await;
        let road = sounds::encode(&sounds::ambience_samples());
        let _ = self
            .manager
            .load_sound_bytes(AudioCue::RoadAmbience, &road)
            .await;
    }

    pub fn set_screen(&mut self, screen: Screen) {
        let music = screen_wants_music(screen);
        let road = screen_wants_road(screen);
        #[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
        if self.movie.is_some() {
            self.music.playing = music;
            self.ambience.playing = road;
            return;
        }
        let volume = self.bed_volume();
        Self::sync_loop(&self.manager, &mut self.music, music, volume);
        Self::sync_loop(&self.manager, &mut self.ambience, road, volume);
    }

    /// Play cues for whatever changed on the road since last frame.
    pub fn observe_mission(
        &mut self,
        run: Option<&MissionRun>,
        dt: f32,
        settings: &RuntimeSettings,
    ) {
        for (cue, gain) in self.observer.observe(run, dt) {
            self.combat(cue, gain, settings);
        }
    }

    pub fn set_page_focused(&mut self, focused: bool, settings: &RuntimeSettings) {
        self.page_focused = focused;
        self.manager.visible = settings.audio_visible(focused);
        self.sync_volumes();
    }

    pub fn apply_settings(&mut self, settings: &RuntimeSettings) {
        self.manager.sfx_volume = settings.display.effective_sfx_volume();
        self.manager.music_volume = settings.display.effective_music_volume();
        self.manager.visible = settings.audio_visible(self.page_focused);
        self.sync_volumes();
    }

    /// The manager already scales effects by the effects slider.
    pub fn ui(&self, cue: AudioCue, _settings: &RuntimeSettings) {
        self.combat(cue, 1.0, _settings);
    }

    pub fn combat(&self, cue: AudioCue, intensity: f32, _settings: &RuntimeSettings) {
        #[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
        if let Some(movie) = &self.movie {
            movie.queue(cue, intensity.clamp(0.0, 1.0) * self.manager.sfx_volume);
            return;
        }
        self.manager.play_sfx(cue, intensity.clamp(0.0, 1.0));
    }

    fn bed_volume(&self) -> f32 {
        if self.manager.visible {
            self.manager.music_volume
        } else {
            0.0
        }
    }

    fn sync_loop(manager: &SoundManager<AudioCue>, track: &mut LoopTrack, wanted: bool, bed: f32) {
        if !wanted && track.playing {
            manager.stop_raw(track.cue);
            track.playing = false;
        }
        if wanted && !track.playing {
            manager.play_raw(
                track.cue,
                PlaySoundParams {
                    looped: true,
                    volume: bed * track.gain,
                },
            );
            track.playing = true;
        }
    }

    fn sync_volumes(&self) {
        let bed = self.bed_volume();
        for track in [self.music, self.ambience] {
            if track.playing {
                self.manager.set_raw_volume(track.cue, bed * track.gain);
            }
        }
    }
}

fn screen_wants_music(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Title | Screen::MissionMap | Screen::Playing | Screen::Paused | Screen::Journey
    )
}

/// The road ambience plays only while actually driving.
fn screen_wants_road(screen: Screen) -> bool {
    screen == Screen::Playing
}

impl AudioCue {
    fn all_effects() -> [Self; 17] {
        [
            Self::UiConfirm,
            Self::UiCancel,
            Self::Shot,
            Self::Spell,
            Self::Swing,
            Self::EnemyDown,
            Self::CarriageImpact,
            Self::GuardHurt,
            Self::GuardDown,
            Self::Hazard,
            Self::WaveHorn,
            Self::BossTelegraph,
            Self::BossSlam,
            Self::BossPhase,
            Self::Repair,
            Self::Victory,
            Self::Defeat,
        ]
    }
}

impl Default for GameAudio {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
