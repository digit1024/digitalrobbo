//! Shared visual theme for modal and main menus: palette, panels, buttons, stats.

use bevy::prelude::*;

use crate::persistence::GameFont;

pub const PANEL_BG: Color = Color::srgba(0.05, 0.07, 0.13, 0.97);
pub const PANEL_BORDER: Color = Color::srgba(0.36, 0.78, 0.92, 0.50);
pub const ACCENT: Color = Color::srgb(0.33, 0.85, 0.95);
pub const ACCENT_DIM: Color = Color::srgba(0.33, 0.85, 0.95, 0.35);
pub const DANGER: Color = Color::srgb(1.0, 0.42, 0.40);
pub const AMBER: Color = Color::srgb(1.0, 0.78, 0.30);
pub const TEXT: Color = Color::srgb(0.93, 0.96, 1.0);
pub const TEXT_DIM: Color = Color::srgba(0.72, 0.80, 0.92, 0.85);
pub const BTN_BG: Color = Color::srgba(0.10, 0.15, 0.24, 0.90);
pub const BTN_BG_HOVER: Color = Color::srgba(0.17, 0.26, 0.38, 0.95);
pub const BTN_BG_ACTIVE: Color = Color::srgba(0.12, 0.42, 0.52, 0.95);
pub const BTN_BORDER: Color = Color::srgba(0.45, 0.60, 0.80, 0.35);
pub const PRIMARY_BG: Color = Color::srgba(0.13, 0.48, 0.60, 0.95);
pub const PRIMARY_BG_HOVER: Color = Color::srgba(0.18, 0.58, 0.72, 0.98);
pub const BACKDROP: Color = Color::srgba(0.0, 0.0, 0.02, 0.62);

#[derive(Component, Clone, Copy)]
pub struct ThemedButton {
    pub primary: bool,
}

fn border_px(scale: f32) -> UiRect {
    UiRect::all(Val::Px(2.0 * scale.max(0.5)))
}

pub fn spawn_backdrop(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(BACKDROP),
        ZIndex(0),
    ));
}

pub fn with_center_panel(
    parent: &mut ChildSpawnerCommands,
    scale: f32,
    panel_w: f32,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(1),
        ))
        .with_children(|center| {
            center
                .spawn((
                    Node {
                        width: Val::Px(panel_w),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        padding: UiRect::all(Val::Px(26.0 * scale)),
                        row_gap: Val::Px(14.0 * scale),
                        border: border_px(scale),
                        border_radius: BorderRadius::all(Val::Px(18.0 * scale)),
                        ..default()
                    },
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(PANEL_BORDER),
                    BoxShadow::new(
                        Color::srgba(0.0, 0.0, 0.0, 0.55),
                        Val::Px(0.0),
                        Val::Px(8.0 * scale),
                        Val::Px(28.0 * scale),
                        Val::Px(0.0),
                    ),
                ))
                .with_children(content);
        });
}

pub fn spawn_title(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    font_size: f32,
    scale: f32,
    text: &str,
    color: Color,
) {
    parent.spawn((
        Text::new(text),
        TextFont {
            font: font.0.clone(),
            font_size,
            ..default()
        },
        TextLayout::new_with_justify(Justify::Center),
        TextColor(color),
    ));
    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(2.0 * scale.max(0.5)),
            margin: UiRect::vertical(Val::Px(4.0 * scale)),
            ..default()
        },
        BackgroundColor(ACCENT_DIM),
    ));
}

pub fn spawn_stats(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    font_size: f32,
    scale: f32,
    rows: &[(&str, &str)],
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0 * scale),
                padding: UiRect::all(Val::Px(14.0 * scale)),
                border_radius: BorderRadius::all(Val::Px(12.0 * scale)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.28)),
        ))
        .with_children(|box_| {
            for (label, value) in rows {
                box_
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(*label),
                            TextFont {
                                font: font.0.clone(),
                                font_size,
                                ..default()
                            },
                            TextColor(TEXT_DIM),
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                        ));
                        row.spawn((
                            Text::new(*value),
                            TextFont {
                                font: font.0.clone(),
                                font_size,
                                ..default()
                            },
                            TextColor(TEXT),
                        ));
                    });
            }
        });
}

pub fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    font_size: f32,
    scale: f32,
    label: &str,
    primary: bool,
    wide: bool,
    action: impl Bundle,
) {
    let mut node = Node {
        height: Val::Px(46.0 * scale),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(Val::Px(18.0 * scale)),
        border: border_px(scale),
        border_radius: BorderRadius::all(Val::Px(12.0 * scale)),
        ..default()
    };
    if wide {
        node.width = Val::Percent(100.0);
    } else {
        node.flex_grow = 1.0;
        node.flex_basis = Val::Px(0.0);
    }
    parent
        .spawn((
            Button,
            node,
            BackgroundColor(if primary { PRIMARY_BG } else { BTN_BG }),
            BorderColor::all(if primary { ACCENT } else { BTN_BORDER }),
            ThemedButton { primary },
            action,
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font: font.0.clone(),
                    font_size,
                    ..default()
                },
                TextColor(TEXT),
            ));
        });
}

pub fn spawn_button_row(
    parent: &mut ChildSpawnerCommands,
    scale: f32,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(12.0 * scale),
                ..default()
            },
        ))
        .with_children(content);
}

pub fn spawn_small_button(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    font_size: f32,
    scale: f32,
    label: &str,
    action: impl Bundle,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(36.0 * scale),
                height: Val::Px(36.0 * scale),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: border_px(scale),
                border_radius: BorderRadius::all(Val::Px(10.0 * scale)),
                ..default()
            },
            BackgroundColor(BTN_BG),
            BorderColor::all(BTN_BORDER),
            ThemedButton { primary: false },
            action,
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font: font.0.clone(),
                    font_size,
                    ..default()
                },
                TextColor(TEXT),
            ));
        });
}

pub fn spawn_stepper_row(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    font_size: f32,
    scale: f32,
    label: &str,
    value: &str,
    marker: impl Bundle,
    prev: impl Bundle,
    next: impl Bundle,
) {
    spawn_stepper_row_inner(parent, font, None, font_size, scale, label, value, marker, prev, next);
}

pub fn spawn_icon_stepper_row(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    asset_server: &AssetServer,
    font_size: f32,
    scale: f32,
    label: &str,
    value: &str,
    marker: impl Bundle,
    prev: impl Bundle,
    next: impl Bundle,
) {
    spawn_stepper_row_inner(
        parent,
        font,
        Some(asset_server),
        font_size,
        scale,
        label,
        value,
        marker,
        prev,
        next,
    );
}

fn spawn_stepper_row_inner(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    asset_server: Option<&AssetServer>,
    font_size: f32,
    scale: f32,
    label: &str,
    value: &str,
    marker: impl Bundle,
    prev: impl Bundle,
    next: impl Bundle,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0 * scale),
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont {
                    font: font.0.clone(),
                    font_size,
                    ..default()
                },
                TextColor(TEXT_DIM),
                Node {
                    width: Val::Px(64.0 * scale),
                    ..default()
                },
            ));
            if let Some(asset_server) = asset_server {
                spawn_small_icon_button(row, asset_server, 36.0 * scale, scale, "ui/next.png", true, prev);
            } else {
                spawn_small_button(row, font, font_size, scale, "<", prev);
            }
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(36.0 * scale),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|center| {
                center.spawn((
                    Text::new(value),
                    TextFont {
                        font: font.0.clone(),
                        font_size,
                        ..default()
                    },
                    TextColor(TEXT),
                    marker,
                ));
            });
            if let Some(asset_server) = asset_server {
                spawn_small_icon_button(row, asset_server, 36.0 * scale, scale, "ui/next.png", false, next);
            } else {
                spawn_small_button(row, font, font_size, scale, ">", next);
            }
        });
}

pub fn spawn_small_icon_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    size: f32,
    scale: f32,
    image: &str,
    flip_x: bool,
    action: impl Bundle,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: border_px(scale),
                border_radius: BorderRadius::all(Val::Px(10.0 * scale)),
                ..default()
            },
            BackgroundColor(BTN_BG),
            BorderColor::all(BTN_BORDER),
            ThemedButton { primary: false },
            action,
        ))
        .with_children(|btn| {
            btn.spawn((
                ImageNode {
                    image: asset_server.load(image.to_string()),
                    flip_x,
                    ..default()
                },
                Node {
                    width: Val::Px(size * 0.8),
                    height: Val::Px(size * 0.8),
                    ..default()
                },
            ));
        });
}

pub fn update_themed_buttons(
    mut buttons: Query<(&Interaction, &ThemedButton, &mut BackgroundColor, &mut BorderColor)>,
) {
    for (interaction, themed, mut bg, mut border) in &mut buttons {
        let (base, hover) = if themed.primary {
            (PRIMARY_BG, PRIMARY_BG_HOVER)
        } else {
            (BTN_BG, BTN_BG_HOVER)
        };
        match interaction {
            Interaction::Pressed => {
                *bg = BackgroundColor(BTN_BG_ACTIVE);
                *border = BorderColor::all(ACCENT);
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(hover);
                *border = BorderColor::all(ACCENT);
            }
            Interaction::None => {
                *bg = BackgroundColor(base);
                *border = BorderColor::all(if themed.primary { ACCENT } else { BTN_BORDER });
            }
        }
    }
}
