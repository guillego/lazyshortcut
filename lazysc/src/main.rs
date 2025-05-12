mod shortcut;
mod tui;

use dotenvy::dotenv;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file if present
    let _ = dotenv();

    // Get API key from environment
    let api_key = env::var("SHORTCUT_API_KEY")
        .expect("SHORTCUT_API_KEY must be set in environment or .env file");

    // Get optional org slug
    let org_slug = env::var("SHORTCUT_ORG_SLUG").ok();

    // Initialize shortcut client
    let config = shortcut::ShortcutConfig::new(api_key);
    let client = if let Some(org) = org_slug {
        config.build_client().with_organization(org)
    } else {
        config.build_client()
    };

    // Run the TUI application
    tui::run(client).await?;

    Ok(())
}
