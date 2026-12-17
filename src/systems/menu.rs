// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Symtropy Nexus — extensible engine launcher with a living background.
//!
//! The launcher is intentionally a thin shell over ExperienceRegistry. It
//! offers keyboard and pointer navigation without taking ownership of the
//! rendering pipeline or any individual experience's settings.

use bevy::app::AppExit;
use bevy::prelude::*;

use crate::experience::ExperienceRegistry;
use crate::resources::{DungeonSeed, GamePhase};
use crate::systems::nexus_settings::LauncherSettings;

/// Marker for Nexus UI entities (despawned on transition).
#[derive(Component)]
pub struct MenuUi;

/// Marker for loading screen entities.
#[derive(Component)]
pub struct LoadingUi;

/// Current Nexus page.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NexusPage {
    #[default]
    Home,
    Settings,
}

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct NexusPageRoot(NexusPage);

#[derive(Component, Debug, Clone, Copy)]
pub(crate) enum NexusAction {
    Launch(usize),
    OpenSettings,
    BackToHome,
    Quit,
}

#[derive(Component, Debug, Clone, Copy)]
pub(crate) enum SettingsAction {
    ToggleFullscreen,
    ToggleVsync,
    ToggleReduceMotion,
    ResetDefaults,
}

#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct ExperienceButton(usize);

#[derive(Component, Debug, Clone, Copy)]
pub(crate) enum SettingsValueLabel {
    Fullscreen,
    Vsync,
    ReduceMotion,
}

/// Nexus transition state — retained for the optional cinematic transition.
#[derive(Resource, Default)]
pub struct NexusTransition {
    pub active: bool,
    pub target_phase: Option<GamePhase>,
    pub progress: f32,
}

/// Fade overlay for Nexus transitions.
#[derive(Component)]
pub struct NexusFade;

/// Move the selected experience by one item while remaining in bounds.
///
/// An empty registry always selects index zero; launch handlers separately
/// refuse to launch when the registry has no available experience.
pub fn move_selection(selected: usize, direction: i8, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let current = selected.min(count - 1);
    match direction {
        -1 => current.saturating_sub(1),
        1 => current.saturating_add(1).min(count - 1),
        _ => current,
    }
}

/// Return the available replayable experience, if one is registered.
fn replay_experience_index(registry: &ExperienceRegistry) -> Option<usize> {
    registry
        .experiences
        .iter()
        .position(|experience| experience.id == "the-room" && experience.available)
}

/// Spawn the Symtropy Nexus launcher.
pub fn setup_menu(
    mut commands: Commands,
    registry: Res<ExperienceRegistry>,
    settings: Res<LauncherSettings>,
    mut page: ResMut<NexusPage>,
) {
    *page = NexusPage::Home;
    commands.insert_resource(ClearColor(Color::srgb(0.018, 0.025, 0.035)));
    commands.spawn((Camera2d, MenuUi));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(24.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.018, 0.025, 0.035, 1.0)),
            MenuUi,
        ))
        .with_children(|root| {
            // Home page.
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Visibility::Visible,
                NexusPageRoot(NexusPage::Home),
                MenuUi,
            ))
            .with_children(|home| {
                home.spawn((
                    Text::new("SYMTROPY"),
                    TextFont {
                        font_size: FontSize::Px(54.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.34, 0.91, 0.84)),
                ));

                home.spawn((
                    Text::new("NEXUS  /  INTERACTIVE WORLDS"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.58, 0.76, 0.76, 0.9)),
                    Node {
                        margin: UiRect {
                            top: Val::Px(8.0),
                            bottom: Val::Px(28.0),
                            ..default()
                        },
                        ..default()
                    },
                ));

                for (index, experience) in registry.experiences.iter().enumerate() {
                    let selected = index == registry.selected;
                    let available = experience.available;
                    let tint = if available {
                        Color::srgba(
                            experience.icon_color[0],
                            experience.icon_color[1],
                            experience.icon_color[2],
                            if selected { 0.22 } else { 0.10 },
                        )
                    } else {
                        Color::srgba(0.22, 0.24, 0.27, 0.16)
                    };

                    home.spawn((
                        Button,
                        Node {
                            width: Val::Px(560.0),
                            min_height: Val::Px(68.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                            margin: UiRect::bottom(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(tint),
                        NexusAction::Launch(index),
                        ExperienceButton(index),
                        MenuUi,
                    ))
                    .with_children(|button| {
                        button.spawn((
                            Text::new(format!("{}\n{}", experience.name, experience.subtitle)),
                            TextFont {
                                font_size: FontSize::Px(17.0),
                                ..default()
                            },
                            TextColor(if available {
                                Color::srgb(0.84, 0.90, 0.91)
                            } else {
                                Color::srgb(0.47, 0.50, 0.53)
                            }),
                        ));
                        button.spawn((
                            Text::new(if available { "READY" } else { "UNAVAILABLE" }),
                            TextFont {
                                font_size: FontSize::Px(10.0),
                                ..default()
                            },
                            TextColor(if available {
                                Color::srgb(0.37, 0.82, 0.72)
                            } else {
                                Color::srgb(0.65, 0.52, 0.48)
                            }),
                        ));
                    });
                }

                home.spawn((
                    Button,
                    Node {
                        width: Val::Px(560.0),
                        min_height: Val::Px(44.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(16.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.15, 0.32, 0.36, 0.55)),
                    NexusAction::OpenSettings,
                    MenuUi,
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("OPTIONS  ·  SETTINGS"),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.88, 0.88)),
                    ));
                });

                home.spawn((
                    Button,
                    Node {
                        width: Val::Px(560.0),
                        min_height: Val::Px(38.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.16, 0.19, 0.23, 0.35)),
                    NexusAction::Quit,
                    MenuUi,
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("QUIT  ·  ESC"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgba(0.65, 0.72, 0.75, 0.75)),
                    ));
                });

                home.spawn((
                    Text::new("↑ / ↓ SELECT     ENTER PLAY     R REPLAY     S SETTINGS"),
                    TextFont {
                        font_size: FontSize::Px(10.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.45, 0.57, 0.61, 0.68)),
                    Node {
                        margin: UiRect::top(Val::Px(26.0)),
                        ..default()
                    },
                ));
            });

            // Settings page exists alongside Home; page changes only toggle
            // Visibility, avoiding a despawn/rebuild on every preference edit.
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Visibility::Hidden,
                NexusPageRoot(NexusPage::Settings),
                MenuUi,
            ))
            .with_children(|settings_root| {
                settings_root.spawn((
                    Text::new("SETTINGS"),
                    TextFont {
                        font_size: FontSize::Px(40.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.34, 0.91, 0.84)),
                    Node {
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                ));
                settings_root.spawn((
                    Text::new("Launcher preferences · saved per user"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.58, 0.76, 0.76, 0.8)),
                    Node {
                        margin: UiRect::bottom(Val::Px(24.0)),
                        ..default()
                    },
                ));

                let setting_rows = [
                    (
                        "Fullscreen",
                        SettingsAction::ToggleFullscreen,
                        SettingsValueLabel::Fullscreen,
                        if settings.fullscreen { "ON" } else { "OFF" },
                    ),
                    (
                        "Vertical sync",
                        SettingsAction::ToggleVsync,
                        SettingsValueLabel::Vsync,
                        if settings.vsync { "ON" } else { "OFF" },
                    ),
                    (
                        "Reduce motion",
                        SettingsAction::ToggleReduceMotion,
                        SettingsValueLabel::ReduceMotion,
                        if settings.reduce_motion { "ON" } else { "OFF" },
                    ),
                ];

                for (label, action, value_label, value) in setting_rows {
                    settings_root
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(520.0),
                                min_height: Val::Px(56.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                                margin: UiRect::bottom(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.12, 0.22, 0.27, 0.72)),
                            action,
                            MenuUi,
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new(label),
                                TextFont {
                                    font_size: FontSize::Px(17.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.84, 0.90, 0.91)),
                            ));
                            button.spawn((
                                Text::new(value),
                                TextFont {
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.37, 0.88, 0.77)),
                                value_label,
                            ));
                        });
                }

                settings_root
                    .spawn((
                        Button,
                        Node {
                            width: Val::Px(520.0),
                            min_height: Val::Px(42.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            margin: UiRect::top(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.25, 0.22, 0.18, 0.55)),
                        SettingsAction::ResetDefaults,
                        MenuUi,
                    ))
                    .with_children(|button| {
                        button.spawn((
                            Text::new("RESET TO DEFAULTS"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.90, 0.82, 0.69)),
                        ));
                    });

                settings_root
                    .spawn((
                        Button,
                        Node {
                            width: Val::Px(520.0),
                            min_height: Val::Px(42.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            margin: UiRect::top(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.15, 0.32, 0.36, 0.65)),
                        NexusAction::BackToHome,
                        MenuUi,
                    ))
                    .with_children(|button| {
                        button.spawn((
                            Text::new("BACK TO NEXUS  ·  ESC"),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.82, 0.91, 0.90)),
                        ));
                    });

                settings_root.spawn((
                    Text::new("F FULLSCREEN     V VSYNC     M REDUCE MOTION"),
                    TextFont {
                        font_size: FontSize::Px(10.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.45, 0.57, 0.61, 0.68)),
                    Node {
                        margin: UiRect::top(Val::Px(24.0)),
                        ..default()
                    },
                ));
            });
        });

    // The background is deliberately independent of the page content.
    commands.insert_resource(NexusTransition::default());

    info!(
        "[symtropy] Nexus displayed — {} experiences available",
        registry.experiences.len()
    );
}

/// Pointer actions for Home and Settings navigation.
pub(crate) fn menu_button_system(
    interactions: Query<
        (&Interaction, &NexusAction),
        (Changed<Interaction>, With<Button>, With<MenuUi>),
    >,
    mut page: ResMut<NexusPage>,
    mut registry: ResMut<ExperienceRegistry>,
    mut seed: ResMut<DungeonSeed>,
    mut next_state: ResMut<NextState<GamePhase>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    for (interaction, action) in &interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }

        match *action {
            NexusAction::Launch(index) => {
                launch_experience(index, &mut registry, &mut seed, &mut next_state);
            }
            NexusAction::OpenSettings => *page = NexusPage::Settings,
            NexusAction::BackToHome => *page = NexusPage::Home,
            NexusAction::Quit => app_exit.write(AppExit::Success),
        }
    }
}

/// Pointer actions for application-level settings.
pub(crate) fn settings_button_system(
    interactions: Query<
        (&Interaction, &SettingsAction),
        (Changed<Interaction>, With<Button>, With<MenuUi>),
    >,
    mut settings: ResMut<LauncherSettings>,
) {
    for (interaction, action) in &interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }

        match action {
            SettingsAction::ToggleFullscreen => settings.fullscreen = !settings.fullscreen,
            SettingsAction::ToggleVsync => settings.vsync = !settings.vsync,
            SettingsAction::ToggleReduceMotion => {
                settings.reduce_motion = !settings.reduce_motion;
            }
            SettingsAction::ResetDefaults => *settings = LauncherSettings::default(),
        }

        if let Err(error) = settings.save() {
            warn!("Could not persist launcher settings: {error}");
        }
    }
}

/// Keyboard navigation remains available for keyboard-only users.
pub fn menu_input_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GamePhase>>,
    mut seed: ResMut<DungeonSeed>,
    mut registry: ResMut<ExperienceRegistry>,
    mut page: ResMut<NexusPage>,
    mut settings: ResMut<LauncherSettings>,
    mut app_exit: MessageWriter<AppExit>,
) {
    match *page {
        NexusPage::Home => {
            let count = registry.experiences.len();
            if keyboard.just_pressed(KeyCode::ArrowUp) {
                registry.selected = move_selection(registry.selected, -1, count);
            }
            if keyboard.just_pressed(KeyCode::ArrowDown) {
                registry.selected = move_selection(registry.selected, 1, count);
            }

            for (index, key) in [
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
                KeyCode::Digit7,
                KeyCode::Digit8,
                KeyCode::Digit9,
            ]
            .into_iter()
            .enumerate()
            {
                if keyboard.just_pressed(key) && index < count {
                    registry.selected = index;
                }
            }

            if keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::KeyN) {
                launch_experience(registry.selected, &mut registry, &mut seed, &mut next_state);
            }
            // Preserve the original The Room replay shortcut and its current seed.
            if keyboard.just_pressed(KeyCode::KeyR) {
                if let Some(index) = replay_experience_index(&registry) {
                    registry.selected = index;
                    next_state.set(GamePhase::Loading);
                } else {
                    warn!("Nexus replay ignored: The Room is not available");
                }
            }
            if keyboard.just_pressed(KeyCode::KeyS) {
                *page = NexusPage::Settings;
            }
            if keyboard.just_pressed(KeyCode::Escape) {
                app_exit.write(AppExit::Success);
            }
        }
        NexusPage::Settings => {
            if keyboard.just_pressed(KeyCode::Escape) || keyboard.just_pressed(KeyCode::Backspace) {
                *page = NexusPage::Home;
            }

            let mut changed = false;
            if keyboard.just_pressed(KeyCode::KeyF) {
                settings.fullscreen = !settings.fullscreen;
                changed = true;
            }
            if keyboard.just_pressed(KeyCode::KeyV) {
                settings.vsync = !settings.vsync;
                changed = true;
            }
            if keyboard.just_pressed(KeyCode::KeyM) {
                settings.reduce_motion = !settings.reduce_motion;
                changed = true;
            }
            if changed {
                if let Err(error) = settings.save() {
                    warn!("Could not persist launcher settings: {error}");
                }
            }
        }
    }
}

fn launch_experience(
    index: usize,
    registry: &mut ExperienceRegistry,
    seed: &mut DungeonSeed,
    next_state: &mut NextState<GamePhase>,
) -> bool {
    let Some(experience) = registry.experiences.get(index) else {
        warn!("Nexus launch ignored: no experience at index {index}");
        return false;
    };
    if !experience.available {
        warn!(
            "Nexus launch ignored: experience '{}' is unavailable",
            experience.id
        );
        return false;
    }

    let phase = experience.phase;
    let id = experience.id;
    registry.selected = index;

    if phase == GamePhase::Loading {
        seed.0 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(42);
    }

    info!("[nexus] Launching {id} with seed {}", seed.0);
    next_state.set(phase);
    true
}

/// Show exactly one Nexus page when the page resource changes.
pub(crate) fn sync_menu_page(
    page: Res<NexusPage>,
    mut pages: Query<(&NexusPageRoot, &mut Visibility)>,
) {
    if !page.is_changed() {
        return;
    }

    for (root, mut visibility) in &mut pages {
        *visibility = if root.0 == *page {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// Keep selected, hovered, and unavailable experience cards visually distinct.
pub(crate) fn update_experience_button_styles(
    registry: Res<ExperienceRegistry>,
    mut buttons: Query<(&ExperienceButton, &Interaction, &mut BackgroundColor)>,
) {
    for (experience_button, interaction, mut background) in &mut buttons {
        let Some(experience) = registry.experiences.get(experience_button.0) else {
            *background = BackgroundColor(Color::srgba(0.12, 0.13, 0.15, 0.25));
            continue;
        };

        let color = if !experience.available {
            Color::srgba(0.20, 0.22, 0.24, 0.18)
        } else {
            match *interaction {
                Interaction::Pressed => Color::srgba(0.16, 0.52, 0.48, 0.48),
                Interaction::Hovered => Color::srgba(0.14, 0.38, 0.40, 0.35),
                Interaction::None if experience_button.0 == registry.selected => {
                    Color::srgba(0.12, 0.34, 0.37, 0.34)
                }
                Interaction::None => Color::srgba(0.10, 0.17, 0.21, 0.72),
            }
        };
        *background = BackgroundColor(color);
    }
}

/// Update setting values in place rather than rebuilding the page.
pub(crate) fn update_settings_value_labels(
    settings: Res<LauncherSettings>,
    mut labels: Query<(&SettingsValueLabel, &mut Text)>,
) {
    if !settings.is_changed() {
        return;
    }

    for (label, mut text) in &mut labels {
        let value = match label {
            SettingsValueLabel::Fullscreen => {
                if settings.fullscreen {
                    "ON"
                } else {
                    "OFF"
                }
            }
            SettingsValueLabel::Vsync => {
                if settings.vsync {
                    "ON"
                } else {
                    "OFF"
                }
            }
            SettingsValueLabel::ReduceMotion => {
                if settings.reduce_motion {
                    "ON"
                } else {
                    "OFF"
                }
            }
        };
        *text = Text::new(value);
    }
}

/// Living mycelial background — breathing network of nodes and connections.
/// Reduce Motion freezes the decorative field without affecting game clocks.
pub fn nexus_background_system(
    mut gizmos: Gizmos,
    time: Res<Time>,
    settings: Res<LauncherSettings>,
) {
    let t = if settings.reduce_motion {
        0.0
    } else {
        time.elapsed_secs()
    };
    let node_count = 60;

    for i in 0..node_count {
        let seed = i as f32 * 1.618;
        let base_x = (seed * 7.3).sin() * 400.0;
        let base_y = (seed * 3.7).cos() * 280.0;
        let drift_x = (t * 0.05 + seed * 2.1).sin() * 30.0;
        let drift_y = (t * 0.07 + seed * 1.3).cos() * 20.0;
        let x = base_x + drift_x;
        let y = base_y + drift_y;

        let flicker = if settings.reduce_motion {
            0.35
        } else {
            (t * 2.0 + seed).sin().abs() * 0.3 + 0.2
        };
        let node_color = Color::linear_rgba(0.0, 0.4 * flicker, 0.5 * flicker, flicker * 0.4);
        gizmos.circle_2d(Vec2::new(x, y), 2.0, node_color);

        for j in (i + 1)..node_count {
            let seed_j = j as f32 * 1.618;
            let jx = (seed_j * 7.3).sin() * 400.0 + (t * 0.05 + seed_j * 2.1).sin() * 30.0;
            let jy = (seed_j * 3.7).cos() * 280.0 + (t * 0.07 + seed_j * 1.3).cos() * 20.0;
            let distance = ((x - jx).powi(2) + (y - jy).powi(2)).sqrt();

            if distance < 120.0 && (i + j) % 3 == 0 {
                let pulse = if settings.reduce_motion {
                    0.08
                } else {
                    (t * 0.3 + (i + j) as f32 * 0.5).sin().abs() * 0.15 + 0.05
                };
                let edge_color = Color::linear_rgba(0.0, 0.3 * pulse, 0.4 * pulse, pulse);
                gizmos.line_2d(Vec2::new(x, y), Vec2::new(jx, jy), edge_color);
            }
        }
    }
}

/// Despawn Nexus UI when leaving MainMenu state.
pub fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<MenuUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

/// Spawn loading screen.
pub fn setup_loading(mut commands: Commands, seed: Res<DungeonSeed>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            LoadingUi,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Generating dungeon..."),
                TextFont {
                    font_size: FontSize::Px(28.0),
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.8, 0.7)),
            ));
            parent.spawn((
                Text::new(format!("Seed: {}", seed.0)),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(0.4, 0.6, 0.5)),
                Node {
                    margin: UiRect::top(Val::Px(12.0)),
                    ..default()
                },
            ));
        });
}

/// Cleanup loading screen.
pub fn cleanup_loading(mut commands: Commands, query: Query<Entity, With<LoadingUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_registry_selection_is_safe() {
        assert_eq!(move_selection(0, -1, 0), 0);
        assert_eq!(move_selection(99, 1, 0), 0);
    }

    #[test]
    fn selection_stays_within_registry_bounds() {
        assert_eq!(move_selection(0, -1, 3), 0);
        assert_eq!(move_selection(0, 1, 3), 1);
        assert_eq!(move_selection(2, 1, 3), 2);
        assert_eq!(move_selection(99, 0, 3), 2);
    }

    #[test]
    fn selection_does_not_wrap_unexpectedly() {
        assert_eq!(move_selection(2, 1, 3), 2);
        assert_eq!(move_selection(0, -1, 3), 0);
    }

    #[test]
    fn replay_target_is_the_available_room_experience() {
        let registry = ExperienceRegistry::default();
        assert_eq!(replay_experience_index(&registry), Some(0));
    }

    #[test]
    fn replay_target_rejects_unavailable_room() {
        let mut registry = ExperienceRegistry::default();
        registry.experiences[0].available = false;
        assert_eq!(replay_experience_index(&registry), None);
    }
}
