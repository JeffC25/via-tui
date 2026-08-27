use crossterm::event::{KeyCode, KeyEvent};

use crate::protocol::Keyboard;
use crate::transport::DeviceInfo;
use crate::transport::hid::{self, HidTransport};
use crate::transport::mock::MockTransport;

pub enum Screen {
    DeviceList,
    Connected(Connected),
    Error(String),
}

pub struct Connected {
    pub keyboard: Keyboard,
    pub current_layer: usize,
}

pub struct App {
    pub devices: Vec<DeviceInfo>,
    pub selected: usize,
    pub screen: Screen,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let mut devices = hid::enumerate().unwrap_or_default();
        devices.push(MockTransport::device_info());
        App {
            devices,
            selected: 0,
            screen: Screen::DeviceList,
            should_quit: false,
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if matches!(key.code, KeyCode::Char('q')) {
            self.should_quit = true;
            return;
        }
        match &mut self.screen {
            Screen::DeviceList => self.on_key_device_list(key.code),
            Screen::Connected(_) => self.on_key_connected(key.code),
            Screen::Error(_) => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter) {
                    self.screen = Screen::DeviceList;
                }
            }
        }
    }

    fn on_key_device_list(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('k') => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Char('j') => {
                let last = self.devices.len() - 1;
                self.selected = (self.selected + 1).min(last);
            }
            KeyCode::Enter => {
                self.connect();
            }
            _ => {}
        }
        dbg!(code);
        dbg!(self.selected);
    }

    fn on_key_connected(&mut self, code: KeyCode) {
        let Screen::Connected(conn) = &mut self.screen else {
            return;
        };
        let last = conn.keyboard.layers.saturating_sub(1) as usize;
        match code {
            KeyCode::Esc => self.screen = Screen::DeviceList,
            KeyCode::Char('h') => {
                conn.current_layer = conn.current_layer.saturating_sub(1);
            }
            KeyCode::Char('l') => {
                conn.current_layer = (conn.current_layer + 1).min(last);
            }
            KeyCode::Char(c @ '0'..='9') => {
                let layer = c as usize - '0' as usize;
                if layer <= last {
                    conn.current_layer = layer;
                }
            }
            _ => {}
        }

        let Screen::Connected(conn) = &self.screen else {
            return;
        };
        dbg!(code);
        dbg!(&conn.current_layer);
    }

    fn connect(&mut self) {
        let Some(info) = self.devices.get(self.selected).cloned() else {
            return;
        };
        let result = if info.path == "mock" {
            Keyboard::connect(&mut MockTransport::new())
        } else {
            HidTransport::open(&info).and_then(|mut t| Keyboard::connect(&mut t))
        };
        dbg!(&result);
        self.screen = match result {
            Ok(keyboard) => Screen::Connected(Connected {
                keyboard,
                current_layer: 0,
            }),
            Err(e) => Screen::Error(format!("Failed to connect to {}:\n{e:#}", info.title())),
        };
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
