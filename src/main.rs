use std::time::Duration;

use app::App;
use crossterm::event::{self, Event};

mod app;
mod protocol;
mod transport;

const TICK: Duration = Duration::from_millis(100);

fn main() {
    let mut app = App::new();
    while !app.should_quit {
        if event::poll(TICK).is_ok()
            && let Ok(Event::Key(key)) = event::read()
            && key.kind == event::KeyEventKind::Press
        {
            app.on_key(key);
        }
    }
}
