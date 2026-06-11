use std::{env, path::PathBuf};

use arboard::Clipboard;
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{HotKey, HotKeyParseError},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SystemError {
    #[error("clipboard error: {0}")]
    Clipboard(String),
    #[error("hotkey error: {0}")]
    Hotkey(String),
    #[error("autostart error: {0}")]
    Autostart(String),
    #[error("current executable path is not valid UTF-8")]
    ExecutablePath,
}

pub fn copy_text(text: &str) -> Result<(), SystemError> {
    Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text.to_owned()))
        .map_err(|error| SystemError::Clipboard(error.to_string()))
}

pub struct HotkeyController {
    manager: GlobalHotKeyManager,
    registered: Option<HotKey>,
}

impl HotkeyController {
    pub fn new() -> Result<Self, SystemError> {
        Ok(Self {
            manager: GlobalHotKeyManager::new()
                .map_err(|error| SystemError::Hotkey(error.to_string()))?,
            registered: None,
        })
    }

    pub fn register(&mut self, hotkey_text: &str) -> Result<(), SystemError> {
        let hotkey = parse_hotkey(hotkey_text)?;
        if self.registered == Some(hotkey) {
            return Ok(());
        }

        self.unregister_current();
        self.manager
            .register(hotkey)
            .map_err(|error| SystemError::Hotkey(error.to_string()))?;
        self.registered = Some(hotkey);
        Ok(())
    }

    pub fn copy_pressed(&self) -> bool {
        let Some(hotkey) = self.registered else {
            return false;
        };

        let mut pressed = false;
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == hotkey.id && event.state == HotKeyState::Pressed {
                pressed = true;
            }
        }

        pressed
    }

    fn unregister_current(&mut self) {
        if let Some(hotkey) = self.registered.take() {
            let _ = self.manager.unregister(hotkey);
        }
    }
}

impl Drop for HotkeyController {
    fn drop(&mut self) {
        self.unregister_current();
    }
}

pub fn parse_hotkey(hotkey_text: &str) -> Result<HotKey, SystemError> {
    hotkey_text
        .parse::<HotKey>()
        .map_err(|error: HotKeyParseError| SystemError::Hotkey(error.to_string()))
}

pub fn set_autostart(enabled: bool) -> Result<bool, SystemError> {
    let auto_launch = auto_launch()?;
    if enabled {
        auto_launch
            .enable()
            .map_err(|error| SystemError::Autostart(error.to_string()))?;
    } else {
        auto_launch
            .disable()
            .map_err(|error| SystemError::Autostart(error.to_string()))?;
    }

    auto_launch
        .is_enabled()
        .map_err(|error| SystemError::Autostart(error.to_string()))
}

pub fn autostart_enabled() -> Result<bool, SystemError> {
    auto_launch()?
        .is_enabled()
        .map_err(|error| SystemError::Autostart(error.to_string()))
}

fn auto_launch() -> Result<AutoLaunch, SystemError> {
    let app_path = executable_path()?;
    let mut builder = AutoLaunchBuilder::new();
    builder.set_app_name("Colorseek").set_app_path(&app_path);
    builder
        .build()
        .map_err(|error| SystemError::Autostart(error.to_string()))
}

fn executable_path() -> Result<String, SystemError> {
    let path: PathBuf =
        env::current_exe().map_err(|error| SystemError::Autostart(error.to_string()))?;
    path.into_os_string()
        .into_string()
        .map_err(|_| SystemError::ExecutablePath)
}
