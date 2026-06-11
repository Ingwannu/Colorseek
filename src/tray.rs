use thiserror::Error;

pub const TRAY_SETTINGS_ID: &str = "colorseek.settings";
pub const TRAY_COPY_ID: &str = "colorseek.copy";
pub const TRAY_QUIT_ID: &str = "colorseek.quit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    OpenSettings,
    Copy,
    Quit,
}

#[must_use]
pub fn tray_action_for_id(id: &str) -> Option<TrayAction> {
    match id {
        TRAY_SETTINGS_ID => Some(TrayAction::OpenSettings),
        TRAY_COPY_ID => Some(TrayAction::Copy),
        TRAY_QUIT_ID => Some(TrayAction::Quit),
        _ => None,
    }
}

#[derive(Debug, Error)]
pub enum TrayError {
    #[error("system tray is unsupported on this platform")]
    Unsupported,
    #[error("system tray error: {0}")]
    Platform(String),
}

#[cfg(target_os = "windows")]
pub struct SystemTray {
    _tray: tray_icon::TrayIcon,
}

#[cfg(target_os = "windows")]
impl SystemTray {
    pub fn new() -> Result<Self, TrayError> {
        use tray_icon::{
            TrayIconBuilder,
            menu::{Menu, MenuItem, PredefinedMenuItem},
        };

        let settings = MenuItem::with_id(TRAY_SETTINGS_ID, "Settings", true, None);
        let copy = MenuItem::with_id(TRAY_COPY_ID, "Copy current color", true, None);
        let quit = MenuItem::with_id(TRAY_QUIT_ID, "Quit", true, None);
        let separator = PredefinedMenuItem::separator();
        let menu = Menu::new();
        menu.append_items(&[&settings, &copy, &separator, &quit])
            .map_err(|error| TrayError::Platform(error.to_string()))?;

        let tray = TrayIconBuilder::new()
            .with_tooltip("Colorseek")
            .with_menu(Box::new(menu))
            .with_icon(tray_icon()?)
            .build()
            .map_err(|error| TrayError::Platform(error.to_string()))?;

        Ok(Self { _tray: tray })
    }

    pub fn poll_action(&mut self) -> Option<TrayAction> {
        while let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            if let Some(action) = tray_action_for_id(event.id.as_ref()) {
                return Some(action);
            }
        }

        None
    }
}

#[cfg(target_os = "windows")]
fn tray_icon() -> Result<tray_icon::Icon, TrayError> {
    let size = 16_u32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);

    for y in 0..size {
        for x in 0..size {
            let border = x == 0 || y == 0 || x == size - 1 || y == size - 1;
            let diagonal = x == y || x + y == size - 1;
            let (r, g, b, a) = if border {
                (245, 245, 245, 255)
            } else if diagonal {
                (40, 180, 255, 255)
            } else if x < 8 && y < 8 {
                (255, 70, 80, 255)
            } else if x >= 8 && y < 8 {
                (70, 220, 110, 255)
            } else if x < 8 {
                (80, 120, 255, 255)
            } else {
                (20, 22, 26, 255)
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }

    tray_icon::Icon::from_rgba(rgba, size, size)
        .map_err(|error| TrayError::Platform(error.to_string()))
}

#[cfg(not(target_os = "windows"))]
pub struct SystemTray;

#[cfg(not(target_os = "windows"))]
impl SystemTray {
    pub fn new() -> Result<Self, TrayError> {
        Err(TrayError::Unsupported)
    }

    pub fn poll_action(&mut self) -> Option<TrayAction> {
        None
    }
}
