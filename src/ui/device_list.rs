use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let [body, footer] =
        Layout::vertical([Constraint::Min(2), Constraint::Length(2)]).areas(frame.area());

    let items: Vec<ListItem> = app
        .devices
        .iter()
        .map(|d| {
            let tag = if d.path == "mock" { " [mock]" } else { "" };
            ListItem::new(Line::from(format!(
                "{} | ({:04X}:{:04X}){}",
                d.title(),
                d.vendor_id,
                d.product_id,
                tag
            )))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(" Vial Keyboards ")
                .borders(Borders::ALL),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::LightGreen)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    let mut state = ListState::default();
    state.select(Some(app.selected));
    frame.render_stateful_widget(list, body, &mut state);

    let help = Paragraph::new("j/k: move | Enter: connect | q: quit");
    frame.render_widget(help, footer);
}
