use ratatui::Frame;

use crate::app::{App, Screen::{self}};

mod device_list;

pub fn draw(frame: &mut Frame, app: &App) {
    if let Screen::DeviceList = &app.screen { device_list::draw(frame, app) }
}
