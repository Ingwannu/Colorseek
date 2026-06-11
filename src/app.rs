use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use eframe::egui::{self, Color32, Key, Modifiers, RichText, Vec2, ViewportCommand};

use crate::{
    color::{ColorFormat, Rgb, format_color_lines},
    config::AppConfig,
    placement::Offset,
    sampling::{ColorSampler, CursorSample, XcapColorSampler},
    system::{self, HotkeyController},
    tray::{SystemTray, TrayAction},
};

pub const TRACK_INTERVAL_MS: u64 = 16;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayMetrics {
    pub closed_width: f32,
    pub closed_height: f32,
    pub settings_width: f32,
    pub settings_height: f32,
    pub swatch_size: f32,
    pub text_size: f32,
    pub status_size: f32,
    pub margin: i8,
    pub corner_radius: u8,
}

#[must_use]
pub const fn compact_overlay_metrics() -> OverlayMetrics {
    OverlayMetrics {
        closed_width: 132.0,
        closed_height: 42.0,
        settings_width: 252.0,
        settings_height: 246.0,
        swatch_size: 16.0,
        text_size: 10.0,
        status_size: 9.5,
        margin: 4,
        corner_radius: 4,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SettingsViewportAction {
    Resize(Vec2),
    Focus,
}

#[must_use]
pub fn settings_viewport_actions(settings_open: bool) -> Vec<SettingsViewportAction> {
    let metrics = compact_overlay_metrics();
    let size = if settings_open {
        Vec2::new(metrics.settings_width, metrics.settings_height)
    } else {
        Vec2::new(metrics.closed_width, metrics.closed_height)
    };

    let mut actions = vec![SettingsViewportAction::Resize(size)];
    if settings_open {
        actions.push(SettingsViewportAction::Focus);
    }
    actions
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyCaptureResult {
    Pending,
    Captured(String),
    Cancelled,
}

#[must_use]
pub fn hotkey_capture_result(key: Key, modifiers: Modifiers) -> HotkeyCaptureResult {
    if key == Key::Escape {
        return HotkeyCaptureResult::Cancelled;
    }

    let Some(key_text) = global_hotkey_key_text(key) else {
        return HotkeyCaptureResult::Pending;
    };

    let mut tokens = Vec::with_capacity(4);
    if modifiers.ctrl {
        tokens.push("Control");
    }
    if modifiers.alt {
        tokens.push("Alt");
    }
    if modifiers.shift {
        tokens.push("Shift");
    }
    if modifiers.mac_cmd || (modifiers.command && !modifiers.ctrl) {
        tokens.push("Super");
    }
    tokens.push(key_text);

    HotkeyCaptureResult::Captured(tokens.join("+"))
}

fn global_hotkey_key_text(key: Key) -> Option<&'static str> {
    Some(match key {
        Key::A => "KeyA",
        Key::B => "KeyB",
        Key::C => "KeyC",
        Key::D => "KeyD",
        Key::E => "KeyE",
        Key::F => "KeyF",
        Key::G => "KeyG",
        Key::H => "KeyH",
        Key::I => "KeyI",
        Key::J => "KeyJ",
        Key::K => "KeyK",
        Key::L => "KeyL",
        Key::M => "KeyM",
        Key::N => "KeyN",
        Key::O => "KeyO",
        Key::P => "KeyP",
        Key::Q => "KeyQ",
        Key::R => "KeyR",
        Key::S => "KeyS",
        Key::T => "KeyT",
        Key::U => "KeyU",
        Key::V => "KeyV",
        Key::W => "KeyW",
        Key::X => "KeyX",
        Key::Y => "KeyY",
        Key::Z => "KeyZ",
        Key::Num0 => "Digit0",
        Key::Num1 => "Digit1",
        Key::Num2 => "Digit2",
        Key::Num3 => "Digit3",
        Key::Num4 => "Digit4",
        Key::Num5 => "Digit5",
        Key::Num6 => "Digit6",
        Key::Num7 => "Digit7",
        Key::Num8 => "Digit8",
        Key::Num9 => "Digit9",
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        Key::F13 => "F13",
        Key::F14 => "F14",
        Key::F15 => "F15",
        Key::F16 => "F16",
        Key::F17 => "F17",
        Key::F18 => "F18",
        Key::F19 => "F19",
        Key::F20 => "F20",
        Key::F21 => "F21",
        Key::F22 => "F22",
        Key::F23 => "F23",
        Key::F24 => "F24",
        Key::Space => "Space",
        Key::Backtick => "Backquote",
        Key::Backslash => "Backslash",
        Key::OpenBracket => "BracketLeft",
        Key::CloseBracket => "BracketRight",
        Key::Comma => "Comma",
        Key::Minus => "Minus",
        Key::Period => "Period",
        Key::Slash => "Slash",
        Key::Equals => "Equal",
        Key::Semicolon => "Semicolon",
        Key::Quote => "Quote",
        _ => return None,
    })
}

const ALL_FORMATS: [ColorFormat; 4] = [
    ColorFormat::Hex,
    ColorFormat::Rgb,
    ColorFormat::Hsl,
    ColorFormat::Hvc,
];

pub fn run() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Colorseek")
            .with_app_id("dev.ingwannu.Colorseek")
            .with_inner_size([
                compact_overlay_metrics().closed_width,
                compact_overlay_metrics().closed_height,
            ])
            .with_min_inner_size([112.0, 34.0])
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(true),
        vsync: false,
        ..Default::default()
    };

    eframe::run_native(
        "Colorseek",
        native_options,
        Box::new(|creation_context| Ok(Box::new(ColorseekApp::new(creation_context)))),
    )
}

pub struct ColorseekApp {
    config: AppConfig,
    config_path: PathBuf,
    sampler: XcapColorSampler,
    hotkey: Option<HotkeyController>,
    tray: Option<SystemTray>,
    last_sample: Option<CursorSample>,
    last_sample_attempt: Instant,
    settings_open: bool,
    capturing_hotkey: bool,
    status: String,
}

impl ColorseekApp {
    #[must_use]
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Self {
        let config_path = AppConfig::config_path();
        let mut config = AppConfig::load_or_default(&config_path);
        if let Ok(enabled) = system::autostart_enabled() {
            config.autostart = enabled;
        }

        let (tray, tray_status) = match SystemTray::new() {
            Ok(tray) => (Some(tray), String::new()),
            Err(error) => (
                None,
                format!("Tray: {error}. Use the taskbar window menu to quit."),
            ),
        };

        let mut app = Self {
            config,
            config_path,
            sampler: XcapColorSampler::new(),
            hotkey: HotkeyController::new().ok(),
            tray,
            last_sample: None,
            last_sample_attempt: Instant::now() - Duration::from_secs(1),
            settings_open: false,
            capturing_hotkey: false,
            status: tray_status,
        };
        app.register_hotkey();
        app
    }

    fn tick(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        if !self.settings_open {
            self.move_overlay_to_cursor(ctx, self.sampler.cursor_position());
        }

        if now.duration_since(self.last_sample_attempt)
            >= Duration::from_millis(self.config.sample_interval_ms)
        {
            self.last_sample_attempt = now;
            match self.sampler.sample() {
                Ok(sample) => {
                    self.last_sample = Some(sample);
                    if self.status.starts_with("Sample") {
                        self.status.clear();
                    }
                }
                Err(error) => {
                    self.status = format!("Sample: {error}");
                }
            }
        }

        if !self.capturing_hotkey
            && self
                .hotkey
                .as_ref()
                .is_some_and(HotkeyController::copy_pressed)
        {
            self.copy_current_color();
        }

        while let Some(action) = self.tray.as_mut().and_then(SystemTray::poll_action) {
            self.apply_tray_action(ctx, action);
        }

        ctx.request_repaint_after(Duration::from_millis(TRACK_INTERVAL_MS));
    }

    fn apply_tray_action(&mut self, ctx: &egui::Context, action: TrayAction) {
        match action {
            TrayAction::OpenSettings => self.open_settings(ctx),
            TrayAction::Copy => self.copy_current_color(),
            TrayAction::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn move_overlay_to_cursor(&self, ctx: &egui::Context, cursor: crate::placement::CursorPoint) {
        if self.settings_open {
            return;
        }

        let position = crate::placement::overlay_position(
            cursor,
            Offset {
                x: self.config.offset_x,
                y: self.config.offset_y,
            },
        );
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
            position.x as f32,
            position.y as f32,
        )));
    }

    fn display_text(&self) -> String {
        let color = self
            .last_sample
            .map(|sample| sample.color)
            .unwrap_or_else(|| Rgb::new(0, 0, 0));
        format_color_lines(color, &self.config.formats)
    }

    fn save_config(&mut self) {
        self.config.sanitize();
        match self.config.save_to(&self.config_path) {
            Ok(()) => {
                if self.status.starts_with("Settings") {
                    self.status.clear();
                }
            }
            Err(error) => {
                self.status = format!("Settings: {error}");
            }
        }
    }

    fn register_hotkey(&mut self) {
        let Some(hotkey) = &mut self.hotkey else {
            self.status = "Hotkey: unavailable on this platform/session".to_string();
            return;
        };

        match hotkey.register(&self.config.copy_hotkey) {
            Ok(()) => {
                if self.status.starts_with("Hotkey") {
                    self.status.clear();
                }
            }
            Err(error) => {
                self.status = format!("Hotkey: {error}");
            }
        }
    }

    fn copy_current_color(&mut self) {
        let text = self.display_text();
        match system::copy_text(&text) {
            Ok(()) => {
                self.status = "Copied".to_string();
            }
            Err(error) => {
                self.status = format!("Copy: {error}");
            }
        }
    }

    fn set_autostart(&mut self, enabled: bool) {
        match system::set_autostart(enabled) {
            Ok(actual) => {
                self.config.autostart = actual;
                self.save_config();
            }
            Err(error) => {
                self.status = format!("Autostart: {error}");
            }
        }
    }

    fn draw_overlay(&mut self, ui: &mut egui::Ui) {
        let metrics = compact_overlay_metrics();
        let color = self
            .last_sample
            .map(|sample| sample.color)
            .unwrap_or_else(|| Rgb::new(0, 0, 0));
        let swatch = Color32::from_rgb(color.r, color.g, color.b);

        let inner = egui::Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(20, 22, 26, 220))
            .corner_radius(metrics.corner_radius)
            .inner_margin(egui::Margin::same(metrics.margin))
            .show(ui, |ui| {
                ui.set_min_width(if self.settings_open {
                    metrics.settings_width
                } else {
                    metrics.closed_width
                });
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::splat(metrics.swatch_size),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(rect, 4.0, swatch);

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for line in self.display_text().lines() {
                            ui.label(
                                RichText::new(line)
                                    .monospace()
                                    .size(metrics.text_size)
                                    .color(Color32::WHITE),
                            );
                        }
                    });
                });

                if self.settings_open {
                    ui.separator();
                    self.draw_settings(ui);
                }

                if !self.status.is_empty() {
                    ui.separator();
                    ui.label(
                        RichText::new(&self.status)
                            .size(metrics.status_size)
                            .color(Color32::LIGHT_GRAY),
                    );
                }
            });

        let _ = inner.response;
    }

    fn open_settings(&mut self, ctx: &egui::Context) {
        self.settings_open = true;
        self.resize_for_settings_state(ctx);
    }

    fn close_settings(&mut self, ctx: &egui::Context) {
        self.settings_open = false;
        self.capturing_hotkey = false;
        self.resize_for_settings_state(ctx);
    }

    fn resize_for_settings_state(&self, ctx: &egui::Context) {
        for action in settings_viewport_actions(self.settings_open) {
            match action {
                SettingsViewportAction::Resize(size) => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
                }
                SettingsViewportAction::Focus => ctx.send_viewport_cmd(ViewportCommand::Focus),
            }
        }
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui) {
        self.process_settings_keyboard(ui.ctx());
        if !self.settings_open {
            return;
        }

        let mut changed = false;

        ui.horizontal(|ui| {
            ui.strong("Settings");
            if ui.button("Close").clicked() {
                self.close_settings(ui.ctx());
            }
        });
        if !self.settings_open {
            return;
        }

        ui.horizontal_wrapped(|ui| {
            for format in ALL_FORMATS {
                let mut enabled = self.config.formats.contains(&format);
                if ui.checkbox(&mut enabled, format.label()).changed() {
                    if enabled {
                        self.config.formats.push(format);
                    } else {
                        self.config.formats.retain(|selected| *selected != format);
                    }
                    changed = true;
                }
            }
        });

        changed |= ui
            .add(egui::Slider::new(&mut self.config.offset_x, -240..=240).text("X"))
            .changed();
        changed |= ui
            .add(egui::DragValue::new(&mut self.config.offset_x).speed(1))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut self.config.offset_y, -240..=240).text("Y"))
            .changed();
        changed |= ui
            .add(egui::DragValue::new(&mut self.config.offset_y).speed(1))
            .changed();
        changed |= ui
            .add(
                egui::Slider::new(&mut self.config.sample_interval_ms, 16..=1000).text("Sample ms"),
            )
            .changed();

        ui.horizontal(|ui| {
            ui.label("Copy");
            let button_text = if self.capturing_hotkey {
                "Press keys..."
            } else {
                &self.config.copy_hotkey
            };
            if ui.button(button_text).clicked() {
                self.capturing_hotkey = true;
                ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
            }
        });

        let mut autostart = self.config.autostart;
        if ui.checkbox(&mut autostart, "Start with computer").changed() {
            self.set_autostart(autostart);
        }

        if ui.button("Copy now").clicked() {
            self.copy_current_color();
        }

        if changed {
            self.save_config();
        }
    }

    fn process_settings_keyboard(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }

        let events = ctx.input(|input| input.events.clone());
        for event in events {
            let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            else {
                continue;
            };

            if self.capturing_hotkey {
                match hotkey_capture_result(key, modifiers) {
                    HotkeyCaptureResult::Pending => {}
                    HotkeyCaptureResult::Cancelled => {
                        self.capturing_hotkey = false;
                    }
                    HotkeyCaptureResult::Captured(hotkey) => {
                        self.config.copy_hotkey = hotkey;
                        self.capturing_hotkey = false;
                        self.register_hotkey();
                        self.save_config();
                    }
                }
            } else if key == Key::Escape {
                self.close_settings(ctx);
            }
        }
    }
}

impl eframe::App for ColorseekApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw_overlay(ui);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::TRANSPARENT.to_normalized_gamma_f32()
    }
}
