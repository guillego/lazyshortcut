mod app;
mod ui;

use crate::shortcut::ShortcutClient;
use app::{App, AppState};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::prelude::*;
use std::io;
use std::time::Duration;

pub async fn run(client: ShortcutClient) -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Hide cursor
    terminal.hide_cursor()?;

    // Create app state
    let mut app = App::new(client);

    // Load current user
    app.load_current_user().await;

    // Explicitly load members to ensure we have their data
    app.load_members().await;

    // Explicitly load workflow states
    app.load_workflow_states().await;

    // If we have a saved iteration ID, try to load stories for it
    if app.current_iteration_id.is_some() {
        app.fetch_iteration_stories().await;
    }

    // Run the main loop
    let res = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

async fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    // Scroll amount for description
    const SCROLL_AMOUNT: usize = 1;

    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        // Handle events
        if crossterm::event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match app.state {
                        AppState::Normal => match key.code {
                            KeyCode::Char('q') => return Ok(()),
                            KeyCode::Char('i') => app.state = AppState::IterationInput,
                            KeyCode::Char('j') | KeyCode::Down => app.next_story(),
                            KeyCode::Char('k') | KeyCode::Up => app.prev_story(),
                            KeyCode::Char('f') => app.toggle_filter_mode(),
                            KeyCode::Char('c') => app.copy_story_id_to_clipboard(),
                            KeyCode::Char('g') => app.enter_branch_name_input(),
                            KeyCode::Char('t') => app.toggle_color_scheme(),
                            KeyCode::Char('l') => app.open_story_in_browser(),
                            KeyCode::Enter => app.enter_description_scrolling(),
                            _ => {}
                        },
                        AppState::IterationInput => match key.code {
                            KeyCode::Enter => {
                                app.fetch_iteration_stories().await;
                                app.state = AppState::Normal;
                            }
                            KeyCode::Esc => {
                                app.state = AppState::Normal;
                                app.iteration_input.clear();
                            }
                            KeyCode::Char(c) => {
                                if c.is_ascii_digit() {
                                    app.iteration_input.push(c);
                                }
                            }
                            KeyCode::Backspace => {
                                app.iteration_input.pop();
                            }
                            _ => {}
                        },
                        AppState::BranchNameInput => match key.code {
                            KeyCode::Enter => {
                                app.create_git_branch();
                            }
                            KeyCode::Esc => {
                                app.exit_branch_name_input();
                            }
                            KeyCode::Char(c) => {
                                app.branch_name_input.push(c);
                            }
                            KeyCode::Backspace => {
                                app.branch_name_input.pop();
                            }
                            _ => {}
                        },
                        AppState::ScrollingDescription => match key.code {
                            KeyCode::Esc => app.exit_description_scrolling(),
                            KeyCode::Char('j') | KeyCode::Down => {
                                app.scroll_description_down(SCROLL_AMOUNT)
                            }
                            KeyCode::Char('k') | KeyCode::Up => {
                                app.scroll_description_up(SCROLL_AMOUNT)
                            }
                            _ => {}
                        },
                    }
                }
            }
        }
    }
}
