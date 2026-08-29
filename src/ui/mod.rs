use ratatui::{
    Frame,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::app::{
    App,
    Screen::{self},
};

mod device_list;
mod keymap_view;

pub fn draw(frame: &mut Frame, app: &App) {
    match &app.screen {
        Screen::DeviceList => device_list::draw(frame, app),
        Screen::Error(msg) => draw_error(frame, msg),
        Screen::Connected(conn) => keymap_view::draw(frame, conn),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::Connected, protocol::Keyboard, transport::mock::MockTransport};
    use ratatui::{Terminal, backend::TestBackend};

    fn rendered(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    #[test]
    fn renders_device_list() {
        let app = App::new();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let text = rendered(&terminal);
        assert!(text.contains("Vial Keyboards"));
        assert!(text.contains("move"));
        assert!(text.contains("connect"));
        assert!(text.contains("quit"));
    }

    #[test]
    fn renders_keymap_view() {
        let kb = Keyboard::connect(&mut MockTransport::new()).unwrap();
        let mut app = App::new();
        app.screen = Screen::Connected(Connected {
            keyboard: kb,
            current_layer: 0,
        });
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| draw(f, &app)).unwrap();
        let text = rendered(&terminal);
        assert!(text.contains("Mock Vial 60"));
        assert!(text.contains("A"));
        assert!(text.contains("F"));
    }
}
