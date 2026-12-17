// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Persistent, user-facing settings for the Symtropy Nexus launcher.
//!
//! This module intentionally contains only application/window preferences.
//! Simulation, physics, and scientific solver configuration belongs to the
//! project/workbench layer and must not be silently changed by launcher UI.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};
use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};

/// Settings persisted independently from any individual game/world project.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherSettings {
    /// Use borderless fullscreen on the current monitor.
    pub fullscreen: bool,
    /// Request the platform's automatic VSync presentation mode.
    pub vsync: bool,
    /// Stop decorative Nexus background motion.
    pub reduce_motion: bool,
}

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            fullscreen: false,
            vsync: true,
            reduce_motion: false,
        }
    }
}

impl LauncherSettings {
    /// Resolve the platform-appropriate per-user settings path.
    ///
    /// XDG_CONFIG_HOME takes precedence on all platforms so portable test
    /// environments can isolate settings without touching a real home folder.
    pub fn config_path() -> Option<PathBuf> {
        if let Some(path) = env::var_os("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(path).join("symtropy").join("settings.json"));
        }

        if cfg!(windows) {
            return env::var_os("APPDATA")
                .map(PathBuf::from)
                .map(|path| path.join("Symtropy").join("settings.json"));
        }

        if cfg!(target_os = "macos") {
            return env::var_os("HOME")
                .map(PathBuf::from)
                .map(|path| {
                    path.join("Library")
                        .join("Application Support")
                        .join("Symtropy")
                        .join("settings.json")
                });
        }

        env::var_os("HOME")
            .map(PathBuf::from)
            .map(|path| path.join(".config").join("symtropy").join("settings.json"))
    }

    /// Load settings, falling back safely when no valid settings file exists.
    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };

        match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Self>(&bytes) {
                Ok(settings) => settings,
                Err(error) => {
                    warn!(
                        "Ignoring invalid launcher settings at {}: {error}",
                        path.display()
                    );
                    Self::default()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                warn!(
                    "Could not read launcher settings at {}: {error}",
                    path.display()
                );
                Self::default()
            }
        }
    }

    /// Persist settings as human-readable JSON.
    ///
    /// These are preferences, not authoritative simulation state. A failed
    /// write is reported to the user log but never blocks launching a game.
    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path()
            .ok_or_else(|| "no per-user configuration directory is available".to_owned())?;
        let parent = path
            .parent()
            .ok_or_else(|| "settings path has no parent directory".to_owned())?;

        fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;

        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|error| format!("could not serialize launcher settings: {error}"))?;

        fs::write(&path, bytes)
            .map_err(|error| format!("could not write {}: {error}", path.display()))
    }
}

/// Load persisted preferences during application startup.
pub fn load_launcher_settings(mut settings: ResMut<LauncherSettings>) {
    *settings = LauncherSettings::load();
}

/// Apply window-facing preferences when the resource changes.
pub fn apply_launcher_settings(
    settings: Res<LauncherSettings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !settings.is_changed() {
        return;
    }

    let Ok(mut window) = windows.single_mut() else {
        // Headless applications and tests may not create a primary window.
        return;
    };

    window.mode = if settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    window.present_mode = if settings.vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe_and_desktop_friendly() {
        let settings = LauncherSettings::default();
        assert!(!settings.fullscreen);
        assert!(settings.vsync);
        assert!(!settings.reduce_motion);
    }

    #[test]
    fn settings_round_trip_through_json() {
        let settings = LauncherSettings {
            fullscreen: true,
            vsync: false,
            reduce_motion: true,
        };
        let encoded = serde_json::to_vec(&settings).expect("serialize settings");
        let decoded: LauncherSettings =
            serde_json::from_slice(&encoded).expect("deserialize settings");
        assert_eq!(decoded, settings);
    }

    #[test]
    fn older_settings_files_receive_defaults_for_new_fields() {
        let decoded: LauncherSettings =
            serde_json::from_str(r#"{"fullscreen":true}"#).expect("load partial settings");
        assert!(decoded.fullscreen);
        assert!(decoded.vsync);
        assert!(!decoded.reduce_motion);
    }
}
