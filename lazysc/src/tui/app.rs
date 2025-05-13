use crate::shortcut::ShortcutClient;
use copypasta::{ClipboardContext, ClipboardProvider};
use serde::{Deserialize, Serialize};
use shortcut_api::models::{Member, StorySlim, WorkflowState};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;

/// Application states
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Normal,
    IterationInput,
    ScrollingDescription,
    BranchNameInput,
}

/// Filter modes for story display
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterMode {
    All,
    OwnerOnly,
}

/// Color scheme for the UI
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorScheme {
    Dark,
    Light,
}

/// Persistent application config
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub iteration_id: Option<i64>,
    pub filter_mode: FilterMode,
    pub color_scheme: ColorScheme,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            iteration_id: None,
            filter_mode: FilterMode::All,
            color_scheme: ColorScheme::Dark,
        }
    }
}

/// Application state
pub struct App {
    /// Current application state
    pub state: AppState,

    /// Shortcut client
    pub client: ShortcutClient,

    /// Input for iteration ID
    pub iteration_input: String,

    /// Branch name input for git branch creation
    pub branch_name_input: String,

    /// Stories fetched from an iteration
    pub stories: Vec<StorySlim>,

    /// Current filter mode
    pub filter_mode: FilterMode,

    /// Current user information
    pub current_user: Option<Member>,

    /// Error message if any
    pub error: Option<String>,

    /// Currently selected story index
    pub selected_story_idx: Option<usize>,

    /// Current iteration ID if loaded
    pub current_iteration_id: Option<i64>,

    /// Map of member IDs to member info
    pub members: HashMap<uuid::Uuid, Member>,

    /// Map of workflow state IDs to workflow state info
    pub workflow_states: HashMap<i64, WorkflowState>,

    /// Status message
    pub status_message: Option<String>,

    /// Color scheme (light or dark)
    pub color_scheme: ColorScheme,

    /// Current scroll position for description
    pub description_scroll: usize,
}

impl App {
    /// Create a new application with the given Shortcut client
    pub fn new(client: ShortcutClient) -> Self {
        // Try to load saved config
        let config = Self::load_config().unwrap_or_default();

        let mut app = Self {
            state: AppState::Normal,
            client,
            iteration_input: String::new(),
            branch_name_input: String::new(),
            stories: Vec::new(),
            filter_mode: config.filter_mode,
            current_user: None,
            error: None,
            selected_story_idx: None,
            current_iteration_id: config.iteration_id,
            members: HashMap::new(),
            workflow_states: HashMap::new(),
            status_message: None,
            color_scheme: config.color_scheme,
            description_scroll: 0,
        };

        // If we have a saved iteration ID, initialize the input field with it
        if let Some(id) = config.iteration_id {
            app.iteration_input = id.to_string();
        }

        app
    }

    /// Toggle between light and dark color schemes
    pub fn toggle_color_scheme(&mut self) {
        self.color_scheme = match self.color_scheme {
            ColorScheme::Dark => ColorScheme::Light,
            ColorScheme::Light => ColorScheme::Dark,
        };

        self.status_message = Some(format!(
            "Switched to {} mode",
            match self.color_scheme {
                ColorScheme::Dark => "dark",
                ColorScheme::Light => "light",
            }
        ));

        // Save the updated config
        let _ = self.save_config();
    }

    /// Get config directory path
    fn config_dir() -> PathBuf {
        let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("lazysc");
        fs::create_dir_all(&path).ok();
        path
    }

    /// Get config file path
    fn config_path() -> PathBuf {
        let mut path = Self::config_dir();
        path.push("config.json");
        path
    }

    /// Load config from file
    pub fn load_config() -> Result<AppConfig, Box<dyn std::error::Error>> {
        let path = Self::config_path();
        let mut file = fs::File::open(path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        let config: AppConfig = serde_json::from_str(&contents)?;
        Ok(config)
    }

    /// Save config to file
    pub fn save_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config = AppConfig {
            iteration_id: self.current_iteration_id,
            filter_mode: self.filter_mode,
            color_scheme: self.color_scheme,
        };

        let path = Self::config_path();
        let contents = serde_json::to_string_pretty(&config)?;
        let mut file = fs::File::create(path)?;
        file.write_all(contents.as_bytes())?;
        Ok(())
    }

    /// Load current user information
    pub async fn load_current_user(&mut self) {
        match self.client.get_current_member().await {
            Ok(member_info) => {
                // Store the current user ID so we can identify it in the full member list
                let current_user_id = member_info.id;
                let mention_name = member_info.mention_name.clone();

                // Create a minimal Member object with just what we need for filtering
                // This allows us to function even if member list loading fails
                let minimal_member = Member {
                    id: current_user_id,
                    role: "".to_string(),
                    entity_type: "".to_string(),
                    disabled: false,
                    global_id: "".to_string(),
                    state: shortcut_api::models::member::State::Full,
                    updated_at: None,
                    created_without_invite: false,
                    group_ids: vec![],
                    profile: Box::new(shortcut_api::models::Profile {
                        entity_type: "".to_string(),
                        deactivated: false,
                        two_factor_auth_activated: None,
                        mention_name: mention_name.clone(),
                        name: Some(member_info.name.clone()),
                        is_agent: None,
                        gravatar_hash: None,
                        id: current_user_id,
                        display_icon: None,
                        is_owner: false,
                        email_address: None,
                    }),
                    created_at: None,
                    replaced_by: None,
                };

                // Set current user directly from the API response
                self.current_user = Some(minimal_member);

                // Try to load full member list but don't fail if it doesn't work
                let _ = self.load_members().await;

                // Load workflow states
                let _ = self.load_workflow_states().await;
            }
            Err(e) => {
                self.error = Some(format!("Error fetching current user: {}", e));
            }
        }
    }

    /// Load all members
    pub async fn load_members(&mut self) {
        match self.client.list_members().await {
            Ok(members) => {
                for member in members {
                    self.members.insert(member.id, member);
                }
            }
            Err(e) => {
                self.error = Some(format!("Error fetching members: {}", e));
            }
        }
    }

    /// Load all workflow states
    pub async fn load_workflow_states(&mut self) {
        match self.client.list_workflows().await {
            Ok(workflows) => {
                for workflow in workflows {
                    for state in workflow.states {
                        self.workflow_states.insert(state.id, state);
                    }
                }
            }
            Err(e) => {
                self.error = Some(format!("Error fetching workflows: {}", e));
            }
        }
    }

    /// Fetch stories for the current iteration input
    pub async fn fetch_iteration_stories(&mut self) {
        // Clear previous errors and stories
        self.error = None;
        self.stories.clear();
        self.selected_story_idx = None;
        self.status_message = None;

        // Parse the iteration ID from input
        match self.iteration_input.parse::<i64>() {
            Ok(iteration_id) => {
                self.current_iteration_id = Some(iteration_id);
                match self.client.get_iteration_stories(iteration_id).await {
                    Ok(stories) => {
                        if stories.is_empty() {
                            self.error =
                                Some(format!("No stories found for iteration {}", iteration_id));
                        } else {
                            self.stories = stories;
                            // Select the first story by default
                            if !self.stories.is_empty() {
                                self.selected_story_idx = Some(0);
                            }
                        }
                    }
                    Err(e) => {
                        self.error = Some(format!("Error fetching stories: {}", e));
                    }
                }

                // Save config with updated iteration ID
                let _ = self.save_config();
            }
            Err(_) => {
                self.error = Some("Invalid iteration ID".to_string());
            }
        }
    }

    /// Copy the selected story ID to clipboard
    pub fn copy_story_id_to_clipboard(&mut self) {
        if let Some(story) = self.selected_story() {
            let story_id = story.id.to_string();

            // Try to copy to clipboard
            match ClipboardContext::new().and_then(|mut ctx| ctx.set_contents(story_id.clone())) {
                Ok(_) => {
                    self.status_message =
                        Some(format!("Copied story ID {} to clipboard", story_id));
                }
                Err(e) => {
                    self.error = Some(format!("Failed to copy to clipboard: {}", e));
                }
            }
        }
    }

    /// Toggle filter mode between showing all stories and only stories owned by current user
    pub fn toggle_filter_mode(&mut self) {
        // Only toggle if we have a current user
        if self.current_user.is_none() && self.filter_mode == FilterMode::All {
            self.status_message =
                Some("Cannot filter by owner - current user not identified".to_string());
            return;
        }

        match self.filter_mode {
            FilterMode::All => self.filter_mode = FilterMode::OwnerOnly,
            FilterMode::OwnerOnly => self.filter_mode = FilterMode::All,
        }

        // Reset selection when filter changes
        if !self.filtered_stories().is_empty() {
            self.selected_story_idx = Some(0);
        } else {
            self.selected_story_idx = None;
        }

        // Show a message about the current filter
        self.status_message = Some(match self.filter_mode {
            FilterMode::All => "Showing all stories".to_string(),
            FilterMode::OwnerOnly => {
                if let Some(ref user) = self.current_user {
                    format!(
                        "Showing only stories owned by {}",
                        user.profile.mention_name
                    )
                } else {
                    "Showing all stories (user filter not available)".to_string()
                }
            }
        });

        // Save config with updated filter mode
        let _ = self.save_config();
    }

    /// Get filtered stories based on current filter mode
    pub fn filtered_stories(&self) -> Vec<&StorySlim> {
        match self.filter_mode {
            FilterMode::All => self.stories.iter().collect(),
            FilterMode::OwnerOnly => {
                if let Some(ref user) = self.current_user {
                    // Filter to only stories owned by the current user
                    self.stories
                        .iter()
                        .filter(|story| story.owner_ids.contains(&user.id))
                        .collect()
                } else {
                    // If no current user is set, fall back to showing all stories
                    self.stories.iter().collect()
                }
            }
        }
    }

    /// Get the currently selected story
    pub fn selected_story(&self) -> Option<&StorySlim> {
        let filtered = self.filtered_stories();
        self.selected_story_idx
            .and_then(|idx| filtered.get(idx).copied())
    }

    /// Get member name by ID
    pub fn get_member_name(&self, id: &uuid::Uuid) -> String {
        // First try to get from the members map
        match self.members.get(id) {
            Some(member) => {
                // Return the name or mention name, whichever is available
                member
                    .profile
                    .name
                    .clone()
                    .unwrap_or_else(|| member.profile.mention_name.clone())
            }
            None => {
                // If we can't find the member in the members map, try the current user
                if let Some(ref current_user) = self.current_user {
                    if current_user.id == *id {
                        return current_user
                            .profile
                            .name
                            .clone()
                            .unwrap_or_else(|| current_user.profile.mention_name.clone());
                    }
                }
                format!("Unknown User ({})", id)
            }
        }
    }

    /// Get workflow state name by ID
    pub fn get_workflow_state_name(&self, id: i64) -> String {
        self.workflow_states
            .get(&id)
            .map(|state| state.name.clone())
            .unwrap_or_else(|| format!("State ID: {}", id))
    }

    /// Get workflow state color by ID
    pub fn get_workflow_state_color(&self, id: i64) -> Option<String> {
        self.workflow_states
            .get(&id)
            .and_then(|state| state.color.clone())
    }

    /// Select the next story in the list
    pub fn next_story(&mut self) {
        let filtered = self.filtered_stories();
        if filtered.is_empty() {
            return;
        }

        if let Some(idx) = self.selected_story_idx {
            if idx < filtered.len() - 1 {
                self.selected_story_idx = Some(idx + 1);
            }
        } else {
            self.selected_story_idx = Some(0);
        }
    }

    /// Select the previous story in the list
    pub fn prev_story(&mut self) {
        let filtered = self.filtered_stories();
        if filtered.is_empty() {
            return;
        }

        if let Some(idx) = self.selected_story_idx {
            if idx > 0 {
                self.selected_story_idx = Some(idx - 1);
            }
        } else {
            self.selected_story_idx = Some(0);
        }
    }

    /// Enter description scrolling mode
    pub fn enter_description_scrolling(&mut self) {
        if self.selected_story().is_some() {
            self.state = AppState::ScrollingDescription;
            self.description_scroll = 0;
        }
    }

    /// Exit description scrolling mode
    pub fn exit_description_scrolling(&mut self) {
        self.state = AppState::Normal;
        self.description_scroll = 0;
    }

    /// Scroll description down
    pub fn scroll_description_down(&mut self, amount: usize) {
        self.description_scroll = self.description_scroll.saturating_add(amount);
    }

    /// Scroll description up
    pub fn scroll_description_up(&mut self, amount: usize) {
        self.description_scroll = self.description_scroll.saturating_sub(amount);
    }

    /// Generate a branch name from a story title
    fn generate_slug_from_title(title: &str) -> String {
        // Remove special characters and replace spaces with dashes
        let slug: String = title
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect::<String>()
            .to_lowercase()
            .replace(' ', "-");
        
        // Limit to first 50 characters, but don't cut in the middle of a word
        let mut shortened = slug;
        if shortened.len() > 50 {
            shortened = shortened.chars().take(50).collect();
            if let Some(last_dash) = shortened.rfind('-') {
                shortened.truncate(last_dash);
            }
        }
        
        shortened
    }

    /// Enter branch name input mode with a default branch name
    pub fn enter_branch_name_input(&mut self) {
        if let Some(story) = self.selected_story() {
            // Get the user's mention name for the branch prefix
            let user_name = match &self.current_user {
                Some(user) => user.profile.mention_name.clone(),
                None => "user".to_string(),
            };

            // Generate a slug from the story title
            let title_slug = Self::generate_slug_from_title(&story.name);

            // Format the branch name: <USER>/sc-<STORY_ID>/<SLUG>
            self.branch_name_input = format!("{}/sc-{}/{}", user_name, story.id, title_slug);
            
            // Change state to branch name input
            self.state = AppState::BranchNameInput;
        }
    }

    /// Exit branch name input mode
    pub fn exit_branch_name_input(&mut self) {
        self.state = AppState::Normal;
        self.branch_name_input.clear();
    }

    /// Create a git branch with the current branch name
    pub fn create_git_branch(&mut self) {
        // Execute the git branch command
        let branch_name = self.branch_name_input.clone();
        
        // Try to create the branch
        match self.execute_command(&format!("git checkout -b {}", branch_name)) {
            Ok(_) => {
                self.status_message = Some(format!("Created git branch '{}'", branch_name));
            }
            Err(e) => {
                self.error = Some(format!("Failed to create git branch: {}", e));
            }
        }
        
        // Return to normal state
        self.state = AppState::Normal;
    }

    /// Open the selected story in the default browser
    pub fn open_story_in_browser(&mut self) {
        if let Some(story) = self.selected_story() {
            // Format the Shortcut story URL
            let story_url = format!("https://app.shortcut.com/impero/story/{}", story.id);
            
            // Command to open URL in default browser
            let open_command = if cfg!(target_os = "windows") {
                format!("start {}", story_url)
            } else if cfg!(target_os = "macos") {
                format!("open {}", story_url)
            } else {
                format!("xdg-open {}", story_url)
            };
            
            // Try to open the URL
            match self.execute_command(&open_command) {
                Ok(_) => {
                    self.status_message = Some(format!("Opened story {} in browser", story.id));
                }
                Err(e) => {
                    self.error = Some(format!("Failed to open story in browser: {}", e));
                }
            }
        } else {
            self.error = Some("No story selected".to_string());
        }
    }

    /// Execute a shell command
    fn execute_command(&self, command: &str) -> Result<String, std::io::Error> {
        use std::process::Command;
        
        let output = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", command])
                .output()?
        } else {
            Command::new("sh")
                .args(["-c", command])
                .output()?
        };

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                String::from_utf8_lossy(&output.stderr).to_string(),
            ))
        }
    }
}
