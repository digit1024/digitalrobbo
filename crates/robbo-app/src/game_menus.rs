//! In-game modal menus: pause, level complete (victory), game over.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::app_state::AppState;
use crate::bridge::{GameSession, LoadLevelEvent};
use crate::input::{begin_playing, InputCooldown};
use crate::levels::{LevelRegistry, LevelSelection};
use crate::persistence::{GameFont, GameSave};
use crate::ui::SpeedrunTimer;
use crate::ui_theme::{self, AMBER, DANGER, TEXT};
use crate::viewport;

const PANEL_W: f32 = 460.0;

#[derive(Component)]
pub struct GameMenuRoot;

#[derive(Component, Clone, Copy)]
pub enum GameMenuAction {
    Resume,
    Restart,
    MainMenu,
    NextLevel,
    Retry,
    LevelSelect,
    Share,
    PackPrev,
    PackNext,
    LevelPrev,
    LevelNext,
    Play,
}

#[derive(Component)]
pub struct LevelSelectPackValue;

#[derive(Component)]
pub struct LevelSelectLevelValue;

#[derive(Component)]
pub struct LevelSelectStatus;

pub fn spawn_game_menu(
    mut commands: Commands,
    state: Res<State<AppState>>,
    existing: Query<Entity, With<GameMenuRoot>>,
    asset_server: Res<AssetServer>,
    font: Res<GameFont>,
    save: Res<GameSave>,
    session: Res<GameSession>,
    timer: Res<SpeedrunTimer>,
    registry: Res<LevelRegistry>,
    selection: Res<LevelSelection>,
    window: Query<&Window, With<PrimaryWindow>>,
) {
    dismiss_game_menu(&mut commands, &existing);

    let Ok(window) = window.single() else {
        return;
    };
    match state.get() {
        AppState::Paused => spawn_pause_menu(&mut commands, &font, window),
        AppState::LevelComplete => {
            spawn_victory_menu(&mut commands, &font, window, &save, &session, &timer)
        }
        AppState::GameOver => {
            spawn_defeat_menu(&mut commands, &font, window, &session, &timer)
        }
        AppState::LevelSelect => spawn_level_select_menu(
            &mut commands,
            &asset_server,
            &font,
            window,
            &registry,
            &selection,
            &save,
        ),
        _ => {}
    }
}

fn menu_scale(window: &Window) -> f32 {
    let scale = viewport::ui_scale(window);
    let max_w = window.width() * 0.88;
    (max_w / PANEL_W).min(1.0) * scale
}

fn modal_root<'a>(commands: &'a mut Commands) -> bevy::ecs::system::EntityCommands<'a> {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        ZIndex(150),
        GameMenuRoot,
    ))
}

fn spawn_pause_menu(commands: &mut Commands, font: &GameFont, window: &Window) {
    let scale = menu_scale(window);
    let title_size = 30.0 * scale;
    let item_size = 20.0 * scale;

    modal_root(commands).with_children(|root| {
        ui_theme::spawn_backdrop(root);
        ui_theme::with_center_panel(root, scale, PANEL_W * scale, |panel| {
            ui_theme::spawn_title(panel, font, title_size, scale, "PAUSED", TEXT);
            ui_theme::spawn_button(
                panel,
                font,
                item_size,
                scale,
                "RESUME",
                true,
                true,
                GameMenuAction::Resume,
            );
            ui_theme::spawn_button_row(panel, scale, |row| {
                ui_theme::spawn_button(row, font, item_size, scale, "RESTART", false, false, GameMenuAction::Restart);
                ui_theme::spawn_button(row, font, item_size, scale, "MAIN MENU", false, false, GameMenuAction::MainMenu);
            });
        });
    });
}

fn spawn_victory_menu(
    commands: &mut Commands,
    font: &GameFont,
    window: &Window,
    save: &GameSave,
    session: &GameSession,
    timer: &SpeedrunTimer,
) {
    let scale = menu_scale(window);
    let title_size = 30.0 * scale;
    let row_size = 19.0 * scale;
    let item_size = 20.0 * scale;

    let key = (session.level_index + 1).to_string();
    let progress = save
        .0
        .packs
        .get(&session.pack_name)
        .and_then(|p| p.levels.get(&key));
    let best_time_secs = progress.map(|p| p.best_time_ms / 1000).unwrap_or(0);
    let best_tries = progress.map(|p| p.best_tries).unwrap_or(session.tries);
    let time_secs = timer.elapsed_ms / 1000;
    let best_time = format!("{best_time_secs}s");
    let best_tries_str = format!("{best_tries}");
    let time_str = format!("{time_secs}s");
    let tries_str = format!("{}", session.tries);

    modal_root(commands).with_children(|root| {
        ui_theme::spawn_backdrop(root);
        ui_theme::with_center_panel(root, scale, PANEL_W * scale, |panel| {
            ui_theme::spawn_title(panel, font, title_size, scale, "LEVEL COMPLETE!", AMBER);
            ui_theme::spawn_stats(
                panel,
                font,
                row_size,
                scale,
                &[
                    ("TIME", time_str.as_str()),
                    ("BEST TIME", best_time.as_str()),
                    ("TRIES", tries_str.as_str()),
                    ("MIN TRIES", best_tries_str.as_str()),
                ],
            );
            ui_theme::spawn_button(
                panel,
                font,
                item_size,
                scale,
                "NEXT LEVEL",
                true,
                true,
                GameMenuAction::NextLevel,
            );
            ui_theme::spawn_button_row(panel, scale, |row| {
                ui_theme::spawn_button(row, font, item_size, scale, "REPLAY", false, false, GameMenuAction::Restart);
                ui_theme::spawn_button(row, font, item_size, scale, "SHARE", false, false, GameMenuAction::Share);
                ui_theme::spawn_button(row, font, item_size, scale, "MENU", false, false, GameMenuAction::MainMenu);
            });
        });
    });
}

fn spawn_defeat_menu(
    commands: &mut Commands,
    font: &GameFont,
    window: &Window,
    session: &GameSession,
    timer: &SpeedrunTimer,
) {
    let scale = menu_scale(window);
    let title_size = 30.0 * scale;
    let row_size = 19.0 * scale;
    let item_size = 20.0 * scale;
    let time_secs = timer.elapsed_ms / 1000;
    let time_str = format!("{time_secs}s");
    let tries_str = format!("{}", session.tries);

    modal_root(commands).with_children(|root| {
        ui_theme::spawn_backdrop(root);
        ui_theme::with_center_panel(root, scale, PANEL_W * scale, |panel| {
            ui_theme::spawn_title(panel, font, title_size, scale, "GAME OVER", DANGER);
            ui_theme::spawn_stats(
                panel,
                font,
                row_size,
                scale,
                &[("TIME", time_str.as_str()), ("TRIES", tries_str.as_str())],
            );
            ui_theme::spawn_button(
                panel,
                font,
                item_size,
                scale,
                "RETRY",
                true,
                true,
                GameMenuAction::Retry,
            );
            ui_theme::spawn_button_row(panel, scale, |row| {
                ui_theme::spawn_button(row, font, item_size, scale, "LEVEL SELECT", false, false, GameMenuAction::LevelSelect);
                ui_theme::spawn_button(row, font, item_size, scale, "MAIN MENU", false, false, GameMenuAction::MainMenu);
            });
        });
    });
}

fn level_select_info(
    registry: &LevelRegistry,
    selection: &LevelSelection,
    save: &GameSave,
) -> (String, String, bool) {
    let pack = registry.pack_by_index(selection.pack_index);
    let pack_name = pack.map(|p| p.name.as_str()).unwrap_or("?");
    let level_count = pack.map(|p| p.levels.len()).unwrap_or(0);
    let completed = pack
        .and_then(|p| p.levels.get(selection.level_index))
        .map(|lvl| {
            save.0
                .packs
                .get(pack_name)
                .and_then(|pp| pp.levels.get(&(selection.level_index + 1).to_string()))
                .map(|lp| lp.completed)
                .unwrap_or(false)
                && lvl.index > 0
        })
        .unwrap_or(false);
    let pack_value = format!(
        "{}  ({}/{})",
        pack_name,
        selection.pack_index + 1,
        registry.packs.len()
    );
    let level_value = format!("{} / {}", selection.level_index + 1, level_count);
    (pack_value, level_value, completed)
}

fn spawn_level_select_menu(
    commands: &mut Commands,
    asset_server: &AssetServer,
    font: &GameFont,
    window: &Window,
    registry: &LevelRegistry,
    selection: &LevelSelection,
    save: &GameSave,
) {
    let scale = menu_scale(window);
    let title_size = 30.0 * scale;
    let row_size = 18.0 * scale;
    let item_size = 20.0 * scale;
    let (pack_value, level_value, completed) = level_select_info(registry, selection, save);

    modal_root(commands).with_children(|root| {
        ui_theme::spawn_backdrop(root);
        ui_theme::with_center_panel(root, scale, PANEL_W * scale, |panel| {
            ui_theme::spawn_title(panel, font, title_size, scale, "LEVEL SELECT", TEXT);
            ui_theme::spawn_icon_stepper_row(
                panel,
                font,
                asset_server,
                row_size,
                scale,
                "PACK",
                &pack_value,
                LevelSelectPackValue,
                GameMenuAction::PackPrev,
                GameMenuAction::PackNext,
            );
            ui_theme::spawn_icon_stepper_row(
                panel,
                font,
                asset_server,
                row_size,
                scale,
                "LEVEL",
                &level_value,
                LevelSelectLevelValue,
                GameMenuAction::LevelPrev,
                GameMenuAction::LevelNext,
            );
            panel.spawn((
                Text::new(if completed { "COMPLETED" } else { "" }),
                TextFont {
                    font: font.0.clone(),
                    font_size: row_size,
                    ..default()
                },
                TextLayout::new_with_justify(Justify::Center),
                TextColor(if completed {
                    ui_theme::AMBER
                } else {
                    ui_theme::TEXT_DIM
                }),
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
                LevelSelectStatus,
            ));
            ui_theme::spawn_button(
                panel,
                font,
                item_size,
                scale,
                "PLAY",
                true,
                true,
                GameMenuAction::Play,
            );
            ui_theme::spawn_button_row(panel, scale, |row| {
                ui_theme::spawn_button(row, font, item_size, scale, "MAIN MENU", false, false, GameMenuAction::MainMenu);
            });
            panel.spawn((
                Text::new("[Arrows] browse   [Enter] play   [Esc] back"),
                TextFont {
                    font: font.0.clone(),
                    font_size: 14.0 * scale,
                    ..default()
                },
                TextLayout::new_with_justify(Justify::Center),
                TextColor(ui_theme::TEXT_DIM),
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
            ));
        });
    });
}

pub fn update_level_select_menu(
    state: Res<State<AppState>>,
    registry: Res<LevelRegistry>,
    selection: Res<LevelSelection>,
    save: Res<GameSave>,
    mut pack_value: Query<
        &mut Text,
        (
            With<LevelSelectPackValue>,
            Without<LevelSelectLevelValue>,
            Without<LevelSelectStatus>,
        ),
    >,
    mut level_value: Query<
        &mut Text,
        (
            With<LevelSelectLevelValue>,
            Without<LevelSelectPackValue>,
            Without<LevelSelectStatus>,
        ),
    >,
    mut status: Query<
        (&mut Text, &mut TextColor),
        (
            With<LevelSelectStatus>,
            Without<LevelSelectPackValue>,
            Without<LevelSelectLevelValue>,
        ),
    >,
) {
    if *state.get() != AppState::LevelSelect {
        return;
    }
    let (pack_str, level_str, completed) = level_select_info(&registry, &selection, &save);
    for mut text in &mut pack_value {
        if *text.as_str() != pack_str {
            *text = Text::new(pack_str.clone());
        }
    }
    for mut text in &mut level_value {
        if *text.as_str() != level_str {
            *text = Text::new(level_str.clone());
        }
    }
    for (mut text, mut color) in &mut status {
        let wanted = if completed { "COMPLETED" } else { "" };
        if text.as_str() != wanted {
            *text = Text::new(wanted);
        }
        *color = TextColor(if completed {
            ui_theme::AMBER
        } else {
            ui_theme::TEXT_DIM
        });
    }
}

pub fn dismiss_game_menu(commands: &mut Commands, roots: &Query<Entity, With<GameMenuRoot>>) {
    for entity in roots.iter().collect::<Vec<_>>() {
        commands.entity(entity).despawn();
    }
}

pub fn game_menu_button_input(
    mut commands: Commands,
    state: Res<State<AppState>>,
    menu_roots: Query<Entity, With<GameMenuRoot>>,
    mut interactions: Query<(&Interaction, &GameMenuAction), Changed<Interaction>>,
    mut next: ResMut<NextState<AppState>>,
    mut load_events: MessageWriter<LoadLevelEvent>,
    mut cooldown: ResMut<InputCooldown>,
    mut selection: ResMut<LevelSelection>,
    registry: Res<LevelRegistry>,
) {
    for (interaction, action) in &mut interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let dismiss = match (state.get(), *action) {
            (AppState::Paused, GameMenuAction::Resume) => {
                next.set(AppState::Playing);
                true
            }
            (AppState::Paused, GameMenuAction::Restart) => {
                load_events.write(LoadLevelEvent { restart: true });
                next.set(AppState::Playing);
                cooldown.frames_remaining = 0;
                true
            }
            (AppState::Paused, GameMenuAction::MainMenu) => {
                next.set(AppState::MainMenu);
                true
            }

            (AppState::LevelComplete, GameMenuAction::Restart) => {
                load_events.write(LoadLevelEvent { restart: true });
                begin_playing(&mut cooldown);
                next.set(AppState::Playing);
                true
            }
            (AppState::LevelComplete, GameMenuAction::NextLevel) => {
                if let Some(pack) = registry.pack_by_index(selection.pack_index) {
                    if selection.level_index + 1 < pack.levels.len() {
                        selection.level_index += 1;
                        load_events.write(LoadLevelEvent { restart: false });
                        begin_playing(&mut cooldown);
                        next.set(AppState::Playing);
                        true
                    } else {
                        next.set(AppState::LevelSelect);
                        true
                    }
                } else {
                    next.set(AppState::LevelSelect);
                    true
                }
            }
            (AppState::LevelComplete, GameMenuAction::Share) => {
                bevy::log::info!("Share not wired on desktop yet");
                false
            }
            (AppState::LevelComplete, GameMenuAction::MainMenu) => {
                next.set(AppState::MainMenu);
                true
            }

            (AppState::GameOver, GameMenuAction::Retry) => {
                load_events.write(LoadLevelEvent { restart: true });
                begin_playing(&mut cooldown);
                next.set(AppState::Playing);
                true
            }
            (AppState::GameOver, GameMenuAction::MainMenu) => {
                next.set(AppState::MainMenu);
                true
            }
            (AppState::GameOver, GameMenuAction::LevelSelect) => {
                next.set(AppState::LevelSelect);
                true
            }

            (AppState::LevelSelect, GameMenuAction::PackPrev) => {
                let count = registry.packs.len().max(1);
                selection.pack_index = (selection.pack_index + count - 1) % count;
                selection.level_index = 0;
                false
            }
            (AppState::LevelSelect, GameMenuAction::PackNext) => {
                let count = registry.packs.len().max(1);
                selection.pack_index = (selection.pack_index + 1) % count;
                selection.level_index = 0;
                false
            }
            (AppState::LevelSelect, GameMenuAction::LevelPrev) => {
                if let Some(pack) = registry.pack_by_index(selection.pack_index) {
                    let count = pack.levels.len().max(1);
                    selection.level_index = (selection.level_index + count - 1) % count;
                }
                false
            }
            (AppState::LevelSelect, GameMenuAction::LevelNext) => {
                if let Some(pack) = registry.pack_by_index(selection.pack_index) {
                    let count = pack.levels.len().max(1);
                    selection.level_index = (selection.level_index + 1) % count;
                }
                false
            }
            (AppState::LevelSelect, GameMenuAction::Play) => {
                load_events.write(LoadLevelEvent { restart: false });
                begin_playing(&mut cooldown);
                next.set(AppState::Playing);
                true
            }
            (AppState::LevelSelect, GameMenuAction::MainMenu) => {
                next.set(AppState::MainMenu);
                true
            }

            _ => false,
        };
        if dismiss {
            dismiss_game_menu(&mut commands, &menu_roots);
        }
    }
}

pub fn cleanup_game_menu(mut commands: Commands, roots: Query<Entity, With<GameMenuRoot>>) {
    dismiss_game_menu(&mut commands, &roots);
}
