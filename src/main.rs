use anyhow::{Context, Result};
use std::{
    io::{self, Stdout},
    time::Duration,
};

use app::App;
use crossterm::{
    event::{self, Event},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

mod app;
mod protocol;
mod transport;
mod ui;

const TICK: Duration = Duration::from_millis(100);

fn main() -> Result<()> {
    let mut terminal = setup_terminal().context("failed to set up terminal")?;
    let result = run(&mut terminal);
    
    // restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    let _ = terminal.show_cursor();

    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    let mut app = App::new();
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, &app))?;
        if event::poll(TICK)?
            && let Ok(Event::Key(key)) = event::read()
            && key.kind == event::KeyEventKind::Press
        {
            app.on_key(key);
        }
    }
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    // Restore terminal on panic so message isn't swallowed by raw mode
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        hook(info)
    }));
    Ok(terminal)
}
