//! Title menu screen.

use crate::data::GameData;
use crate::ui::{UiAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::{
    draw_ui_text_ex, note_neighbour, note_target, touch_area_for_scale, Pointer, VirtualUi,
};

const TITLE_TABLEAU_BYTES: &[u8] = include_bytes!("../../assets/sprites/title-tableau.png");

/// The hand-painted cavern framing the title screen.
pub struct MenuSprites {
    tableau: Texture2D,
}

impl MenuSprites {
    pub fn load() -> Self {
        let tableau = Texture2D::from_file_with_format(TITLE_TABLEAU_BYTES, None);
        tableau.set_filter(FilterMode::Linear);
        Self { tableau }
    }
}

pub fn draw(
    data: &GameData,
    ui: &VirtualUi,
    sprites: &MenuSprites,
    save_exists: bool,
    confirm_new_warren: bool,
) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mouse = ui.mouse_position();

    draw_backdrop(sprites);

    let title = &data.config.display_name;
    let title_size = 72.0;
    let title_w = measure_text_size(title, TextStyle::new(title_size, dark::TEXT_BRIGHT)).width;
    draw_ui_text_ex(
        title,
        (LOGICAL_WIDTH - title_w) * 0.5,
        220.0,
        TextStyle::new(title_size, dark::TEXT_BRIGHT).params(),
    );

    let tagline = data.message("menu.tagline");
    let tagline_w = measure_text_size(tagline, TextStyle::new(22.0, dark::TEXT_DIM)).width;
    draw_ui_text_ex(
        tagline,
        (LOGICAL_WIDTH - tagline_w) * 0.5,
        262.0,
        TextStyle::new(22.0, dark::TEXT_DIM).params(),
    );

    {
        let x = LOGICAL_WIDTH * 0.5 - 130.0;
        let compact = ui.scale.is_finite() && ui.scale < 0.9;
        let menu_button_height = if compact { 72.0 } else { 48.0 };
        let menu_button_step = if compact { 76.0 } else { 58.0 };
        let mut y = if compact { 280.0 } else { 316.0 };
        let new_warren_action = if save_exists {
            UiAction::RequestNewWarren
        } else {
            UiAction::StartWarren
        };
        let entries: [(&str, bool, UiAction); 4] = [
            ("New Warren", true, new_warren_action),
            ("Continue", save_exists, UiAction::Load),
            ("Settings", true, UiAction::OpenSettings),
            ("Exit Game", true, UiAction::ExitGame),
        ];
        for (label, enabled, action) in entries {
            if menu_button(
                Rect::new(x, y, 260.0, menu_button_height),
                label,
                enabled,
                mouse,
            ) {
                actions.push(action);
            }
            y += menu_button_step;
        }
    }

    if confirm_new_warren {
        actions.clear();
        draw_start_new_warren_confirmation(data, mouse, ui.scale, &mut actions);
    }

    let hint = data.message("menu.footer_hint");
    let hint_w = measure_text_size(hint, TextStyle::new(17.0, dark::TEXT_DIM)).width;
    draw_ui_text_ex(
        hint,
        (LOGICAL_WIDTH - hint_w) * 0.5,
        596.0,
        TextStyle::new(17.0, dark::TEXT_DIM).params(),
    );

    let footer = format!("v{} — a WebHatchery game", data.config.version);
    let footer_w = measure_text_size(&footer, TextStyle::new(16.0, dark::TEXT_DIM)).width;
    draw_ui_text_ex(
        &footer,
        (LOGICAL_WIDTH - footer_w) * 0.5,
        LOGICAL_HEIGHT - 32.0,
        TextStyle::new(16.0, dark::TEXT_DIM).params(),
    );

    actions
}

/// Protect the current campaign from an accidental fresh-start click. The
/// existing autosave is intentionally named here because starting a new
/// warren replaces that slot as soon as the new session begins.
pub fn draw_start_new_warren_confirmation(
    data: &GameData,
    mouse: Vec2,
    ui_scale: f32,
    actions: &mut Vec<UiAction>,
) {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.62),
    );
    macroquad_toolkit::ui::occlude(Rect::new(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT));
    let compact = ui_scale.is_finite() && ui_scale < 0.9;
    let panel = if compact {
        Rect::new(LOGICAL_WIDTH * 0.5 - 260.0, 230.0, 520.0, 260.0)
    } else {
        Rect::new(LOGICAL_WIDTH * 0.5 - 260.0, 260.0, 520.0, 190.0)
    };
    draw_surface_with_title(
        panel,
        Some("Start a New Warren?"),
        &menu_panel_style(),
        TextStyle::new(20.0, dark::TEXT_BRIGHT),
    );
    draw_text_block(
        data.message("menu.new_warren_confirmation"),
        panel.x + 20.0,
        panel.y + 58.0,
        panel.w - 40.0,
        75.0,
        16.0,
        4.0,
        dark::TEXT,
    );

    let button_height = if compact { 72.0 } else { 36.0 };
    let button_y = panel.bottom() - if compact { 82.0 } else { 52.0 };
    if menu_button(
        Rect::new(panel.x + 24.0, button_y, 220.0, button_height),
        "Start New Warren",
        true,
        mouse,
    ) {
        actions.push(UiAction::StartWarren);
    }
    if menu_button(
        Rect::new(panel.x + 276.0, button_y, 220.0, button_height),
        "Keep Save",
        true,
        mouse,
    ) {
        actions.push(UiAction::CancelNewWarren);
    }
}

/// Draw the full-screen illustrated cave, keeping its centre open for the UI.
pub fn draw_backdrop(sprites: &MenuSprites) {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.055, 0.045, 0.075, 1.0),
    );
    draw_texture_ex(
        &sprites.tableau,
        0.0,
        0.0,
        Color::new(1.0, 1.0, 1.0, 0.96),
        DrawTextureParams {
            dest_size: Some(vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT)),
            ..Default::default()
        },
    );
}

pub fn menu_panel_style() -> SurfaceStyle {
    SurfaceStyle::new(Color::new(0.07, 0.08, 0.10, 0.96))
        .with_border(1.0, Color::new(0.38, 0.45, 0.58, 0.55))
        .with_header(34.0, Color::new(0.09, 0.105, 0.13, 1.0))
        .with_header_divider(1.0, Color::new(0.38, 0.45, 0.58, 0.4))
}

pub fn menu_button(rect: Rect, text: &str, enabled: bool, mouse: Vec2) -> bool {
    let virtual_ui = VirtualUi::new(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    let pointer = Pointer::read(|position| virtual_ui.screen_to_ui(position));
    let hit_rect = touch_area_for_scale(rect, virtual_ui.scale);
    note_neighbour(rect);
    if enabled {
        note_target(text, rect);
    }
    let hovered = enabled && (rect.contains_point(mouse) || pointer.hovering_over(rect));
    let pressed = enabled && pointer.pressing(hit_rect);
    let fill = if !enabled {
        Color::new(0.10, 0.13, 0.11, 1.0)
    } else if pressed {
        Color::new(0.14, 0.22, 0.16, 1.0)
    } else if hovered {
        Color::new(0.18, 0.30, 0.21, 1.0)
    } else {
        Color::new(0.12, 0.20, 0.14, 1.0)
    };
    let border = if enabled {
        dark::POSITIVE
    } else {
        Color::new(0.30, 0.36, 0.32, 0.6)
    };
    draw_surface(rect, &SurfaceStyle::new(fill).with_border(1.0, border));
    draw_text_centered_in_box_ex(
        text,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        TextStyle::new(
            (rect.h * 0.45).min(24.0),
            if enabled {
                dark::TEXT_BRIGHT
            } else {
                dark::TEXT_DIM
            },
        ),
    );
    enabled && pointer.released_on(hit_rect)
}
