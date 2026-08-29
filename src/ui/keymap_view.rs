use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

use crate::{app::Connected, protocol::keycodes};

const CELL_W: f64 = 7.0;
const CELL_H: f64 = 3.0;

pub fn draw(frame: &mut Frame, conn: &Connected) {
    let [header, tabs, grid, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    draw_header(frame, conn, header);
    draw_tabs(frame, conn, tabs);
    draw_grid(frame, conn, grid);
    draw_footer(frame, footer);
}

fn draw_header(frame: &mut Frame, conn: &Connected, area: Rect) {
    let kb = &conn.keyboard;
    let text = vec![
        Line::from(vec![
            Span::styled(
                kb.name().to_string(),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                "  {} layers | {}x{} matrix",
                kb.layers, kb.rows, kb.cols
            )),
        ]),
        Line::from(Span::styled(
            format!(
                "VIA v{} | Vial v{} | id {:016X}",
                kb.via_protocol, kb.vial_protocol, kb.keyboard_id
            ),
            Style::default().fg(Color::DarkGray),
        )),
    ];
    let para = Paragraph::new(text).block(Block::default().borders(Borders::ALL));
    frame.render_widget(para, area);
}

fn draw_tabs(frame: &mut Frame, conn: &Connected, area: Rect) {
    let mut spans = vec![Span::raw("Layer: ")];
    for layer in 0..conn.keyboard.layers as usize {
        let style = if layer == conn.current_layer {
            Style::default()
                .fg(Color::Black)
                .bg(Color::LightGreen)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        spans.push(Span::styled(format!(" {layer} "), style));
        spans.push(Span::raw(" "));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn draw_grid(frame: &mut Frame, conn: &Connected, area: Rect) {
    let kb = &conn.keyboard;
    for (key, row, col) in kb.matrix_keys() {
        let Some(rect) = key_rect(area, key.x, key.y, key.w, key.h) else {
            continue;
        };
        let code = kb.keycode(conn.current_layer, row, col);
        let cell = Paragraph::new(keycodes::name(code))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(cell, rect);
    }
}

fn key_rect(area: Rect, kx: f64, ky: f64, kw: f64, kh: f64) -> Option<Rect> {
    let x = area.x as f64 + kx * CELL_W;
    let y = area.y as f64 + ky * CELL_H;
    let w = (kw * CELL_W).max(3.0);
    let h = (kh * CELL_H).max(3.0);

    let x = x.round() as u16;
    let y = y.round() as u16;
    let w = w.round() as u16;
    let h = h.round() as u16;

    if x >= area.right() || y >= area.bottom() {
        return None;
    }
    let w = w.min(area.right() - x);
    let h = h.min(area.bottom() - y);
    Some(Rect::new(x, y, w, h))
}

fn draw_footer(frame: &mut Frame, area: Rect) {
    let help = Paragraph::new("h/l or 0-9: switch layer | Esc: devices | q: quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(help, area);
}
