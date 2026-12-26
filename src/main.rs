use std::io;

use crossterm::{
    event::{self, Event, KeyCode::self}, execute, terminal::{
        EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode
    }
};

use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Terminal
};

fn main() -> io::Result<()> {
    // Init terminal
    enable_raw_mode()?;

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run the application
    let result = run_app(&mut terminal);

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    loop {
        // Draw UI
        terminal.draw(|frame| {
            let area = frame.area();

            let chunks = Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3), Constraint::Min(0)]).split(area);

            let title = Paragraph::new("Welcome to my Rust TUI!").block(Block::default().title(" My Application ").borders(Borders::ALL));

            let content = Paragraph::new("Hello world!\n\nPress Q to quit.").block(Block::default().title(" Main Menu ").borders(Borders::ALL));

            frame.render_widget(title, chunks[0]);
            frame.render_widget(content, chunks[1]);
        })?;

        // Handle keyboard input
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Char('Q') => {
                    break;
                }
                _ => {}
            }
        }
    }

    Ok(())
}