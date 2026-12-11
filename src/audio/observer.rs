//! Derives gameplay sound cues by comparing route state between frames.
//!
//! The simulation stays silent and deterministic; this observer reads only the
//! public state of a [`MissionRun`] and turns changes (health lost, kills,
//! guard attacks, wave and boss telegraphs) into cues with a gain.

use super::AudioCue;
use crate::state::{BossPhase, MissionRun};

#[derive(Debug, Clone, PartialEq)]
struct Snapshot {
    mission_id: String,
    elapsed: f32,
    carriage_health: f32,
    max_health: f32,
    guards: Vec<GuardSnapshot>,
    enemies_defeated: u32,
    hazards_encountered: u32,
    wave_telegraph: bool,
    boss: Option<BossSnapshot>,
    repair_used: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct GuardSnapshot {
    id: u32,
    health: f32,
    attack_flash: f32,
    ranged: bool,
    mage: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct BossSnapshot {
    phase: BossPhase,
    attack_timer: f32,
    attacks_landed: u32,
}

impl Snapshot {
    fn of(run: &MissionRun) -> Self {
        Self {
            mission_id: run.mission_id.clone(),
            elapsed: run.elapsed,
            carriage_health: run.carriage.health,
            max_health: run.carriage.max_health.max(1.0),
            guards: run
                .guards
                .iter()
                .map(|guard| GuardSnapshot {
                    id: guard.id,
                    health: guard.health,
                    attack_flash: guard.attack_flash,
                    ranged: guard.kind.is_ranged(),
                    mage: guard.kind == crate::state::GuardKind::Mage,
                })
                .collect(),
            enemies_defeated: run.enemies_defeated,
            hazards_encountered: run.hazards_encountered,
            wave_telegraph: run.wave_telegraph().is_some(),
            boss: run.boss.as_ref().map(|boss| BossSnapshot {
                phase: boss.phase,
                attack_timer: boss.attack_timer,
                attacks_landed: boss.attacks_landed,
            }),
            repair_used: run.repair_used,
        }
    }
}

/// Minimum seconds between repeats of a cue, so a busy fight stays readable.
fn min_interval(cue: AudioCue) -> f32 {
    match cue {
        AudioCue::Shot | AudioCue::Swing | AudioCue::Spell => 0.07,
        AudioCue::EnemyDown => 0.06,
        AudioCue::CarriageImpact => 0.14,
        AudioCue::GuardHurt => 0.18,
        AudioCue::Hazard => 0.4,
        _ => 0.25,
    }
}

#[derive(Debug, Default)]
pub struct MissionSoundObserver {
    previous: Option<Snapshot>,
    clock: f32,
    last_played: Vec<(AudioCue, f32)>,
}

impl MissionSoundObserver {
    /// Advance one frame. Returns the cues to play, each with a 0..1 gain.
    pub fn observe(&mut self, run: Option<&MissionRun>, dt: f32) -> Vec<(AudioCue, f32)> {
        self.clock += dt.max(0.0);
        let Some(run) = run else {
            self.previous = None;
            return Vec::new();
        };
        let current = Snapshot::of(run);
        let cues = match &self.previous {
            Some(previous)
                if previous.mission_id == current.mission_id
                    && current.elapsed >= previous.elapsed =>
            {
                diff(previous, &current)
            }
            // A new route (or a restart): take a baseline, play nothing.
            _ => Vec::new(),
        };
        self.previous = Some(current);
        cues.into_iter()
            .filter(|(cue, _)| self.allow(*cue))
            .collect()
    }

    fn allow(&mut self, cue: AudioCue) -> bool {
        let now = self.clock;
        match self.last_played.iter_mut().find(|(id, _)| *id == cue) {
            Some((_, at)) if now - *at < min_interval(cue) => false,
            Some((_, at)) => {
                *at = now;
                true
            }
            None => {
                self.last_played.push((cue, now));
                true
            }
        }
    }
}

fn diff(previous: &Snapshot, current: &Snapshot) -> Vec<(AudioCue, f32)> {
    let mut cues = Vec::new();

    let lost = previous.carriage_health - current.carriage_health;
    if lost > 0.05 {
        let gain = 0.55 + (lost / current.max_health * 6.0).min(0.45);
        cues.push((AudioCue::CarriageImpact, gain));
    }
    if current.repair_used && !previous.repair_used {
        cues.push((AudioCue::Repair, 1.0));
    }
    if current.enemies_defeated > previous.enemies_defeated {
        cues.push((AudioCue::EnemyDown, 0.85));
    }
    if current.hazards_encountered > previous.hazards_encountered {
        cues.push((AudioCue::Hazard, 0.7));
    }
    if current.wave_telegraph && !previous.wave_telegraph {
        cues.push((AudioCue::WaveHorn, 0.9));
    }

    let mut shot = None;
    let mut swing = false;
    let mut hurt = false;
    for guard in &current.guards {
        let Some(before) = previous.guards.iter().find(|g| g.id == guard.id) else {
            continue;
        };
        if guard.attack_flash > before.attack_flash + 0.01 {
            if guard.ranged {
                shot = Some(if guard.mage {
                    AudioCue::Spell
                } else {
                    AudioCue::Shot
                });
            } else {
                swing = true;
            }
        }
        if guard.health < before.health - 0.05 && guard.health > 0.0 {
            hurt = true;
        }
    }
    if let Some(cue) = shot {
        cues.push((cue, 0.55));
    }
    if swing {
        cues.push((AudioCue::Swing, 0.6));
    }
    if hurt {
        cues.push((AudioCue::GuardHurt, 0.6));
    }
    let fallen = previous.guards.iter().any(|before| {
        match current.guards.iter().find(|g| g.id == before.id) {
            Some(now) => before.health > 0.0 && now.health <= 0.0,
            None => true,
        }
    });
    if fallen {
        cues.push((AudioCue::GuardDown, 0.9));
    }

    match (&previous.boss, &current.boss) {
        (None, Some(_)) => cues.push((AudioCue::BossPhase, 1.0)),
        (Some(before), Some(now)) => {
            if now.phase != before.phase {
                cues.push((AudioCue::BossPhase, 1.0));
            }
            if now.attacks_landed > before.attacks_landed {
                cues.push((AudioCue::BossSlam, 1.0));
            } else if now.phase != BossPhase::Approach
                && now.phase != BossPhase::Defeated
                && before.attack_timer > 0.8
                && now.attack_timer <= 0.8
            {
                cues.push((AudioCue::BossTelegraph, 0.9));
            }
        }
        _ => {}
    }

    cues
}
