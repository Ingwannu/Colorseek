use colorseek::{
    app::{
        HotkeyCaptureResult, SettingsViewportAction, TRACK_INTERVAL_MS, compact_overlay_metrics,
        hotkey_capture_result, settings_viewport_actions,
    },
    color::{ColorFormat, Rgb, format_color_lines},
    config::AppConfig,
    placement::{CursorPoint, Offset, overlay_position},
    tray::{TRAY_COPY_ID, TRAY_QUIT_ID, TRAY_SETTINGS_ID, TrayAction, tray_action_for_id},
};
use eframe::egui::{Key, Modifiers, Vec2};

#[test]
fn formats_rgb_color_in_requested_code_styles() {
    let color = Rgb::new(64, 128, 191);

    assert_eq!(ColorFormat::Hex.render(color), "#4080BF");
    assert_eq!(ColorFormat::Rgb.render(color), "RGB(64, 128, 191)");
    assert_eq!(ColorFormat::Hsl.render(color), "HSL(210deg, 50%, 50%)");
    assert_eq!(ColorFormat::Hvc.render(color), "HVC(210deg, 75%, 50%)");
}

#[test]
fn joins_multiple_selected_formats_in_display_order() {
    let color = Rgb::new(255, 0, 0);
    let selected = [ColorFormat::Rgb, ColorFormat::Hex, ColorFormat::Hvc];

    assert_eq!(
        format_color_lines(color, &selected),
        "RGB(255, 0, 0)\n#FF0000\nHVC(0deg, 100%, 100%)"
    );
}

#[test]
fn app_config_defaults_are_lightweight_and_useful() {
    let config = AppConfig::default();

    assert_eq!(config.offset_x, 18);
    assert_eq!(config.offset_y, 18);
    assert_eq!(config.sample_interval_ms, 60);
    assert_eq!(config.copy_hotkey, "Control+Alt+KeyC");
    assert_eq!(config.formats, vec![ColorFormat::Hex, ColorFormat::Rgb]);
    assert!(!config.autostart);
}

#[test]
fn config_validation_restores_at_least_one_format_and_bounds_offsets() {
    let mut config = AppConfig {
        formats: Vec::new(),
        offset_x: 999,
        offset_y: -999,
        sample_interval_ms: 0,
        ..AppConfig::default()
    };

    config.sanitize();

    assert_eq!(config.formats, vec![ColorFormat::Hex]);
    assert_eq!(config.offset_x, 240);
    assert_eq!(config.offset_y, -240);
    assert_eq!(config.sample_interval_ms, 16);
}

#[test]
fn overlay_position_applies_cursor_offset() {
    let position = overlay_position(CursorPoint { x: 100, y: 200 }, Offset { x: -24, y: 36 });

    assert_eq!(position.x, 76);
    assert_eq!(position.y, 236);
}

#[test]
fn compact_overlay_metrics_keep_default_window_small() {
    let metrics = compact_overlay_metrics();

    assert_eq!(metrics.closed_width, 132.0);
    assert_eq!(metrics.closed_height, 42.0);
    assert_eq!(metrics.swatch_size, 16.0);
    assert_eq!(metrics.text_size, 10.0);
}

#[test]
fn tray_menu_ids_map_to_actions() {
    assert_eq!(
        tray_action_for_id(TRAY_SETTINGS_ID),
        Some(TrayAction::OpenSettings)
    );
    assert_eq!(tray_action_for_id(TRAY_COPY_ID), Some(TrayAction::Copy));
    assert_eq!(tray_action_for_id(TRAY_QUIT_ID), Some(TrayAction::Quit));
    assert_eq!(tray_action_for_id("unknown"), None);
}

#[test]
fn cursor_tracking_interval_is_smooth_but_color_sampling_can_stay_light() {
    assert_eq!(TRACK_INTERVAL_MS, 16);
    assert!(TRACK_INTERVAL_MS < AppConfig::default().sample_interval_ms);
}

#[test]
fn opening_settings_focuses_window_and_resizes_panel() {
    assert_eq!(
        settings_viewport_actions(true),
        vec![
            SettingsViewportAction::Resize(Vec2::new(252.0, 246.0)),
            SettingsViewportAction::Focus,
        ]
    );

    assert_eq!(
        settings_viewport_actions(false),
        vec![SettingsViewportAction::Resize(Vec2::new(132.0, 42.0))]
    );
}

#[test]
fn hotkey_capture_turns_real_keypress_into_global_hotkey_text() {
    let modifiers = Modifiers {
        ctrl: true,
        alt: true,
        ..Modifiers::NONE
    };

    assert_eq!(
        hotkey_capture_result(Key::C, modifiers),
        HotkeyCaptureResult::Captured("Control+Alt+KeyC".to_string())
    );
}

#[test]
fn hotkey_capture_escape_cancels_and_enter_is_ignored() {
    assert_eq!(
        hotkey_capture_result(Key::Escape, Modifiers::NONE),
        HotkeyCaptureResult::Cancelled
    );
    assert_eq!(
        hotkey_capture_result(Key::Enter, Modifiers::NONE),
        HotkeyCaptureResult::Pending
    );
}
