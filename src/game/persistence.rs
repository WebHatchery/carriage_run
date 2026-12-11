//! Save slot reads/writes and campaign (re)initialisation.

use super::Game;
use crate::state::{migrate_save_value, GameSession, SaveData};
use macroquad_toolkit::persistence::{
    decode_slot_with_migration, delete_slot, encode_slot, get_save_slots, slot_exists, BackupChain,
    SlotSaveStore,
};

impl Game {
    pub(super) fn flush_for_shutdown(&mut self) -> Result<(), String> {
        if should_flush_on_shutdown(self.save_dirty, self.session.campaign.auto_save_enabled) {
            self.write_save()?;
        }
        Ok(())
    }

    pub(super) fn start_new_campaign(&mut self) {
        let previous = &self.session.campaign;
        let mut session = GameSession::new(&self.data.config, self.data.first_mission_id());
        session
            .campaign
            .active_save_slot
            .clone_from(&previous.active_save_slot);
        session.campaign.route_motion_enabled = previous.route_motion_enabled;
        session.campaign.alerts_enabled = previous.alerts_enabled;
        session.campaign.auto_save_enabled = previous.auto_save_enabled;
        session.campaign.difficulty_preset = previous.difficulty_preset;
        session.campaign.generous_timers = previous.generous_timers;
        session.campaign.slower_waves = previous.slower_waves;
        session.campaign.sturdy_carriage = previous.sturdy_carriage;
        session.sync_chassis(&self.data);
        session.open_map();
        self.session = session;
        self.notifications.info("New caravan charter started");
        self.auto_save();
    }

    pub(super) fn restore_title_campaign(&mut self) {
        self.refresh_save_state();
        if !self.save_exists {
            return;
        }
        let slot = self.session.campaign.active_save_slot.clone();
        if let Ok(save) = self.try_load_save_from_slot(&slot) {
            // Title Options edits the same campaign the Continue button loads.
            self.session = GameSession::from_save(save, self.data.first_mission_id());
            self.session.campaign.active_save_slot = slot;
            self.session.sync_chassis(&self.data);
            self.session.return_title();
            return;
        }

        if let Ok(quarantined) =
            macroquad_toolkit::persistence::quarantine_slot(&self.data.config.game_name, &slot)
        {
            self.notifications
                .warning(format!("Damaged save moved aside as {quarantined}"));
        }
        let recovered = (1..=3).find_map(|index| {
            self.try_load_save_from_slot(&format!("{slot}_backup_{index}"))
                .ok()
        });
        if let Some(save) = recovered {
            self.session = GameSession::from_save(save, self.data.first_mission_id());
            self.session.sync_chassis(&self.data);
            self.save_dirty = true;
            self.notifications
                .warning("Primary save was damaged — restored the newest backup");
        } else {
            self.save_exists = false;
            self.notifications
                .warning("Saved campaign is unreadable — starting fresh");
        }
    }

    pub(super) fn save_game(&mut self) {
        match self.write_save() {
            Ok(()) => self.notifications.success("Campaign saved"),
            Err(err) => self.notifications.danger(format!("Save failed: {}", err)),
        }
    }

    pub(super) fn auto_save(&mut self) {
        self.save_dirty = true;
    }

    pub(super) fn write_save(&mut self) -> Result<(), String> {
        let save = self.session.to_save(&self.data.config.version);
        let slot = self.session.campaign.active_save_slot.clone();
        let raw = encode_slot(&slot, &save, &self.data.config.version)?;
        let mut store = SlotSaveStore {
            game_name: &self.data.config.game_name,
        };
        backup_chain(&slot).save(&mut store, &raw, |raw| self.decode_save(raw).map(|_| ()))?;
        self.save_dirty = false;
        self.autosave.reset_timer();
        self.refresh_save_state();
        Ok(())
    }

    /// Read and migrate the save slot without applying it — used both to load
    /// and to check up front whether a save is actually usable.
    pub(super) fn try_load_save(&self) -> Result<SaveData, String> {
        self.try_load_save_from_slot(&self.session.campaign.active_save_slot)
    }

    pub(super) fn try_load_save_from_slot(&self, slot: &str) -> Result<SaveData, String> {
        let store = SlotSaveStore {
            game_name: &self.data.config.game_name,
        };
        backup_chain(slot)
            .recover(&store, |raw| self.decode_save(raw))
            .map(|recovered| recovered.value)
            .map_err(|issues| {
                issues
                    .into_iter()
                    .map(|issue| format!("{}: {}", issue.key, issue.error))
                    .collect::<Vec<_>>()
                    .join("; ")
            })
    }

    fn decode_save(&self, raw: &str) -> Result<SaveData, String> {
        let value: serde_json::Value =
            serde_json::from_str(raw).map_err(|error| error.to_string())?;
        for version in [
            value.pointer("/slot/version"),
            value.pointer("/data/version"),
        ] {
            if let Some(version) = version.and_then(|value| value.as_str()) {
                check_supported_version(version, &self.data.config.version)?;
            }
        }
        decode_slot_with_migration(raw, &self.data.config.version, |version, value| {
            migrate_save_value(
                version,
                value,
                &self.data.config,
                self.data.first_mission_id(),
            )
        })
    }
    pub(super) fn load_game(&mut self) {
        match self.try_load_save() {
            Ok(save) => {
                self.session = GameSession::from_save(save, self.data.first_mission_id());
                self.session.sync_chassis(&self.data);
                self.notifications.success("Campaign loaded");
                self.refresh_save_state();
            }
            Err(err) => self.notifications.warning(format!("Load failed: {}", err)),
        }
    }

    pub(super) fn select_save_slot(&mut self, slot: &str) -> Result<(), String> {
        let slot = clean_slot_name(slot)?;
        if slot_exists(&self.data.config.game_name, &slot) {
            let save = self.try_load_save_from_slot(&slot)?;
            self.session = GameSession::from_save(save, self.data.first_mission_id());
            self.session.sync_chassis(&self.data);
        } else {
            self.session.campaign.active_save_slot = slot;
        }
        self.refresh_save_state();
        Ok(())
    }

    pub(super) fn create_save_slot(&mut self, slot: &str) -> Result<(), String> {
        let slot = clean_slot_name(slot)?;
        if slot_exists(&self.data.config.game_name, &slot) {
            return Err("save slot already exists".to_owned());
        }
        self.session.campaign.active_save_slot = slot;
        self.write_save()
    }

    pub(super) fn rename_active_save_slot(&mut self, slot: &str) -> Result<(), String> {
        let new_slot = clean_slot_name(slot)?;
        let old_slot = self.session.campaign.active_save_slot.clone();
        if new_slot == old_slot || slot_exists(&self.data.config.game_name, &new_slot) {
            return Err("save slot name is unavailable".to_owned());
        }
        self.session.campaign.active_save_slot = new_slot.clone();
        self.write_save()?;
        delete_slot(&self.data.config.game_name, &old_slot)?;
        for suffix in ["_backup_1", "_backup_2", "_backup_3"] {
            let _ = delete_slot(&self.data.config.game_name, &format!("{old_slot}{suffix}"));
        }
        Ok(())
    }

    pub(super) fn delete_active_save_slot(&mut self) -> Result<(), String> {
        let old_slot = self.session.campaign.active_save_slot.clone();
        delete_slot(&self.data.config.game_name, &old_slot)?;
        for suffix in ["_backup_1", "_backup_2", "_backup_3"] {
            let _ = delete_slot(&self.data.config.game_name, &format!("{old_slot}{suffix}"));
        }
        self.session.campaign.active_save_slot = self.data.config.save_slot.clone();
        self.save_exists = false;
        Ok(())
    }

    pub(super) fn refresh_save_state(&mut self) {
        self.save_exists = slot_exists(
            &self.data.config.game_name,
            &self.session.campaign.active_save_slot,
        );
        self.save_slots = self.available_save_slots();
    }

    pub(super) fn available_save_slots(&self) -> Vec<String> {
        let mut slots: Vec<_> = get_save_slots(&self.data.config.game_name)
            .into_iter()
            .filter(|slot| !slot.contains("_backup_") && !slot.ends_with("_corrupt"))
            .collect();
        if !slots
            .iter()
            .any(|slot| slot == &self.session.campaign.active_save_slot)
        {
            slots.push(self.session.campaign.active_save_slot.clone());
        }
        slots.sort();
        slots.dedup();
        slots
    }
}

fn should_flush_on_shutdown(save_dirty: bool, auto_save_enabled: bool) -> bool {
    save_dirty && auto_save_enabled
}

fn clean_slot_name(slot: &str) -> Result<String, String> {
    let cleaned: String = slot
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || *character == '-' || *character == '_'
        })
        .take(24)
        .collect();
    if cleaned.is_empty() || cleaned.contains("backup") || cleaned.ends_with("corrupt") {
        Err("save slot names use letters, numbers, '-' or '_'".to_owned())
    } else {
        Ok(cleaned)
    }
}

#[cfg(test)]
mod tests;

fn backup_chain(slot: &str) -> BackupChain {
    BackupChain::new(
        slot,
        (1..=3)
            .map(|index| format!("{slot}_backup_{index}"))
            .collect(),
    )
}

fn check_supported_version(version: &str, current: &str) -> Result<(), String> {
    let numbers = |text: &str| {
        text.split('.')
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()
    };
    match (numbers(version), numbers(current)) {
        (Ok(found), Ok(expected))
            if found.len() == 3 && expected.len() == 3 && found <= expected =>
        {
            Ok(())
        }
        _ => Err(format!(
            "Unsupported save version {version}; current version is {current}"
        )),
    }
}
