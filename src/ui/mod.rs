use ratatui::{
    Frame, style::{Color, Style}, widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::{
    App,
    Screen::{self},
};

mod device_list;

pub fn draw(frame: &mut Frame, app: &App) {
    match &app.screen {
        Screen::DeviceList => device_list::draw(frame, app),
        Screen::Error(msg) => draw_error(frame, msg),
        _ => {}
    }
}

fn draw_error(frame: &mut Frame, msg: &str) {
    let block = Block::default()
        .title(" Error ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));
    let para = Paragraph::new(format!("{msg}\n\nPress Esc to go back."))
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(para, frame.area());
}
