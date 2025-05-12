use ratatui::{
    prelude::*,
    widgets::*,
    style::{Color, Style, Modifier, Stylize},
    text::{Line, Span},
};
use super::app::{App, AppState, FilterMode, ColorScheme};
use shortcut_api::models::StorySlim;

/// Colors used in the UI based on the current color scheme
struct ThemeColors {
    primary: Color,
    secondary: Color,
    accent: Color,
    text: Color,
    background: Color,
    highlight_fg: Color,
    highlight_bg: Color,
    error: Color,
    success: Color,
    feature_type: Color,
    bug_type: Color,
    chore_type: Color,
    border: Color,
}

impl ThemeColors {
    fn new(scheme: ColorScheme) -> Self {
        match scheme {
            // Dark theme colors
            ColorScheme::Dark => ThemeColors {
                primary: Color::Cyan,
                secondary: Color::Blue,
                accent: Color::Yellow,
                text: Color::White,
                background: Color::Reset,
                highlight_fg: Color::Cyan,
                highlight_bg: Color::DarkGray,
                error: Color::Red,
                success: Color::Green,
                feature_type: Color::Green,
                bug_type: Color::Red,
                chore_type: Color::Yellow,
                border: Color::Blue,
            },
            // Light theme colors
            ColorScheme::Light => ThemeColors {
                primary: Color::Blue,
                secondary: Color::Magenta,
                accent: Color::Blue,
                text: Color::Black,
                background: Color::Reset,
                highlight_fg: Color::Blue,
                highlight_bg: Color::Gray,
                error: Color::Red,
                success: Color::Green,
                feature_type: Color::Green,
                bug_type: Color::Red,
                chore_type: Color::Magenta,
                border: Color::Blue,
            },
        }
    }
}

/// Draw the UI for the application
pub fn draw(f: &mut Frame, app: &App) {
    // Get colors for the current theme
    let colors = ThemeColors::new(app.color_scheme);
    
    // Create the main layout with header and body
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),  // Title
            Constraint::Length(3),  // Input/status area
            Constraint::Min(0),     // Main content area
            Constraint::Length(3),  // Shortcuts legend
        ])
        .split(f.size());

    // Draw title
    draw_title(f, main_chunks[0], &colors);
    
    // Draw input/status area
    draw_input_area(f, app, main_chunks[1], &colors);
    
    // Split the main content area into left sidebar and right details panel
    let content_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(30), // Left sidebar for stories
            Constraint::Percentage(70), // Right panel for story details
        ])
        .split(main_chunks[2]);
    
    // Draw story list in left sidebar
    draw_story_list(f, app, content_chunks[0], &colors);
    
    // Draw story details in right panel
    draw_story_details(f, app, content_chunks[1], &colors);
    
    // Draw shortcuts legend
    draw_shortcuts_legend(f, app, main_chunks[3], &colors);
}

/// Draw the title bar
fn draw_title(f: &mut Frame, area: Rect, colors: &ThemeColors) {
    let title = Paragraph::new("Shortcut TUI")
        .style(Style::default().fg(colors.primary).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(colors.border))
            .border_type(BorderType::Rounded));
    
    f.render_widget(title, area);
}

/// Draw the input area
fn draw_input_area(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    // Draw any status message if present
    if let Some(ref status) = app.status_message {
        let status_widget = Paragraph::new(status.clone())
            .style(Style::default().fg(colors.success))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Status")
                .border_type(BorderType::Rounded));
        
        f.render_widget(status_widget, area);
        return;
    }
    
    let filter_indicator = match app.filter_mode {
        FilterMode::All => "All Stories",
        FilterMode::OwnerOnly => "My Stories Only",
    };
    
    let user_indicator = if let Some(ref user) = app.current_user {
        format!("User: {}", user.profile.mention_name)
    } else {
        "User: Not identified".to_string()
    };
    
    let (msg, style) = match app.state {
        AppState::Normal => {
            let status = if let Some(id) = app.current_iteration_id {
                format!("Iteration: {} | {} | {} | [f] filter | [c] copy ID | [t] toggle theme", 
                    id, filter_indicator, user_indicator)
            } else {
                format!("[i] enter iteration ID | {} | {} | [q] quit | [t] toggle theme", 
                    filter_indicator, user_indicator)
            };
            (status, Style::default().fg(colors.text))
        },
        AppState::IterationInput => (
            format!("Enter iteration ID: {}", app.iteration_input),
            Style::default().fg(colors.accent)
        ),
        AppState::ScrollingDescription => (
            "Description Scroll Mode | [j/k] scroll down/up | [Esc] exit scroll mode".to_string(),
            Style::default().fg(colors.accent)
        ),
    };

    let input_widget = Paragraph::new(msg)
        .style(style)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(colors.border))
            .title("Status")
            .border_type(BorderType::Rounded));
    
    f.render_widget(input_widget, area);
}

/// Draw the story list in the left sidebar
fn draw_story_list(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    // If there's an error, display it - but skip member loading errors since we handle those
    if let Some(ref error) = app.error {
        // Don't show member fetching errors since we handle those gracefully
        if !error.contains("Error fetching members") && !error.contains("Error fetching workflows") {
            let error_widget = Paragraph::new(error.clone())
                .style(Style::default().fg(colors.error))
                .block(Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(colors.error))
                    .title("Error")
                    .border_type(BorderType::Rounded));
            
            f.render_widget(error_widget, area);
            return;
        }
    }
    
    // Get filtered stories
    let filtered_stories = app.filtered_stories();
    
    // If there are no stories, display a message
    if filtered_stories.is_empty() {
        let empty_message = if app.stories.is_empty() {
            "No stories to display. Enter an iteration ID to fetch stories."
        } else {
            "No stories match the current filter."
        };
        
        let empty_widget = Paragraph::new(empty_message)
            .style(Style::default().fg(colors.text))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Stories")
                .border_type(BorderType::Rounded));
        
        f.render_widget(empty_widget, area);
        return;
    }
    
    // Display the list of stories
    let story_items: Vec<ListItem> = filtered_stories
        .iter()
        .enumerate()
        .map(|(_, story)| {
            let (status_color, type_emoji) = match story.story_type.as_str() {
                "feature" => (colors.feature_type, "☀️ "),
                "bug" => (colors.bug_type, "🐞 "),
                "chore" => (colors.chore_type, "🔧 "),
                _ => (colors.text, "📋 "),
            };
            
            let name_display = if story.name.len() > 25 {
                format!("{}...", &story.name[..22])
            } else {
                story.name.clone()
            };
            
            let content = Line::from(vec![
                Span::styled(
                    format!("{} ", story.id),
                    Style::default().fg(colors.secondary)
                ),
                Span::styled(
                    type_emoji,
                    Style::default().fg(status_color)
                ),
                Span::styled(
                    name_display,
                    Style::default().fg(colors.text)
                ),
            ]);
            
            ListItem::new(content)
        })
        .collect();
    
    let stories_list = List::new(story_items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(colors.border))
            .title("Stories")
            .border_type(BorderType::Rounded))
        .highlight_style(
            Style::default()
                .fg(colors.highlight_fg)
                .bg(colors.highlight_bg)
                .add_modifier(Modifier::BOLD)
        )
        .highlight_symbol("► ");
    
    // Render the list with the current selection
    let list_state = &mut ListState::default().with_selected(app.selected_story_idx);
    f.render_stateful_widget(stories_list, area, list_state);
}

/// Draw the story details in the right panel
fn draw_story_details(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    if let Some(story) = app.selected_story() {
        // Create a layout for the details panel
        let detail_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Title
                Constraint::Length(2), // ID and type
                Constraint::Length(2), // Status
                Constraint::Length(2), // Estimate
                Constraint::Length(3), // Owner section header
                Constraint::Length(5), // Owners list
                Constraint::Min(0),   // Description
            ])
            .split(area);
        
        // Story name
        let title = Paragraph::new(story.name.clone())
            .style(Style::default().fg(colors.text).add_modifier(Modifier::BOLD))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Title")
                .border_type(BorderType::Rounded))
            .wrap(Wrap { trim: true });
        f.render_widget(title, detail_chunks[0]);
        
        // ID and Type
        let type_emoji = match story.story_type.as_str() {
            "feature" => "☀️ Feature",
            "bug" => "🐞 Bug",
            "chore" => "🔧 Chore",
            _ => "📋 Unknown",
        };
        
        let id_type = Paragraph::new(format!("ID: {} | Type: {}", story.id, type_emoji))
            .style(Style::default().fg(colors.secondary))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Details")
                .border_type(BorderType::Rounded));
        f.render_widget(id_type, detail_chunks[1]);
        
        // Status
        let workflow_state = app.get_workflow_state_name(story.workflow_state_id);
        let completed_status = if story.completed {
            "Completed"
        } else if story.started {
            "In Progress"
        } else {
            "Not Started"
        };
        
        let status = Paragraph::new(format!("Status: {} | Progress: {}", workflow_state, completed_status))
            .style(Style::default().fg(colors.feature_type))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Status")
                .border_type(BorderType::Rounded));
        f.render_widget(status, detail_chunks[2]);
        
        // Estimate
        let estimate_text = if let Some(estimate) = story.estimate {
            format!("Estimate: {}", estimate)
        } else {
            "Estimate: None".to_string()
        };
        
        let estimate = Paragraph::new(estimate_text)
            .style(Style::default().fg(colors.secondary))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Estimate")
                .border_type(BorderType::Rounded));
        f.render_widget(estimate, detail_chunks[3]);
        
        // Owners section
        let owners_header = Paragraph::new("Owners")
            .style(Style::default().fg(colors.accent))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .border_type(BorderType::Rounded));
        f.render_widget(owners_header, detail_chunks[4]);
        
        // Owners list or placeholder
        let owners_list = if story.owner_ids.is_empty() {
            Paragraph::new("No owners assigned")
                .style(Style::default().fg(colors.text))
                .block(Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(colors.border)))
        } else {
            // Get owner names and format with bullets
            let owner_names = story.owner_ids.iter()
                .map(|id| format!("• {}", app.get_member_name(id)))
                .collect::<Vec<String>>()
                .join("\n");
            
            Paragraph::new(owner_names)
                .style(Style::default().fg(colors.text))
                .block(Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(colors.border)))
        };
        f.render_widget(owners_list, detail_chunks[5]);
        
        // Description
        let description = if let Some(ref desc) = story.description {
            if desc.is_empty() {
                "No description provided.".to_string()
            } else {
                desc.clone()
            }
        } else {
            "Description not available.".to_string()
        };
        
        // Modify description block based on current state
        let desc_title = if app.state == AppState::ScrollingDescription {
            "Description (Scroll Mode - j/k to scroll, Esc to exit)"
        } else {
            "Description (Enter to scroll)"
        };
        
        let desc_block = Block::default()
            .borders(Borders::ALL)
            .border_style(if app.state == AppState::ScrollingDescription {
                Style::default().fg(colors.accent)
            } else {
                Style::default().fg(colors.border)
            })
            .title(desc_title)
            .border_type(BorderType::Rounded);
        
        let desc_widget = Paragraph::new(description)
            .style(Style::default().fg(colors.text))
            .block(desc_block)
            .wrap(Wrap { trim: true })
            .scroll((app.description_scroll as u16, 0));
        
        f.render_widget(desc_widget, detail_chunks[6]);
    } else {
        // No story selected
        let no_selection = Paragraph::new("Select a story from the list to view details")
            .style(Style::default().fg(colors.text))
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.border))
                .title("Story Details")
                .border_type(BorderType::Rounded))
            .alignment(Alignment::Center);
        
        f.render_widget(no_selection, area);
    }
}

/// Draw keyboard shortcuts legend
fn draw_shortcuts_legend(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    let shortcuts = match app.state {
        AppState::Normal => {
            "j/k: Navigate | f: Toggle Filter | i: Set Iteration | c: Copy ID | Enter: Scroll Desc | t: Toggle Theme | q: Quit"
        },
        AppState::IterationInput => {
            "Enter: Submit | Esc: Cancel"
        },
        AppState::ScrollingDescription => {
            "j/k: Scroll Up/Down | Esc: Exit Scroll Mode"
        },
    };

    let legend = Paragraph::new(shortcuts)
        .style(Style::default().fg(colors.secondary))
        .alignment(Alignment::Center)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(colors.border))
            .title("Keyboard Shortcuts")
            .border_type(BorderType::Rounded));
    
    f.render_widget(legend, area);
} 