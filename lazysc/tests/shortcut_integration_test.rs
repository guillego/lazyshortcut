use dotenvy::dotenv;
use lazysc::shortcut::ShortcutConfig;
use std::env;
use std::error::Error;

#[tokio::test]
async fn test_shortcut_api_integration() -> Result<(), Box<dyn Error>> {
    println!("Starting Shortcut API integration test");

    // Load .env file if it exists
    let _ = dotenv();

    // Try to get API key from environment (either from .env file or system environment)
    let api_key = env::var("SHORTCUT_API_KEY")
        .expect("SHORTCUT_API_KEY must be set in environment or .env file");

    // Get organization slug from environment (optional)
    let org_slug = env::var("SHORTCUT_ORG_SLUG").unwrap_or_else(|_| {
        println!(
            "Warning: SHORTCUT_ORG_SLUG environment variable not set. Some API calls may fail."
        );
        String::new()
    });

    // Initialize the Shortcut client using our new module
    let config = ShortcutConfig::new(api_key);
    let client = if !org_slug.is_empty() {
        config.build_client().with_organization(org_slug)
    } else {
        config.build_client()
    };

    // Fetch member info
    match client.get_current_member().await {
        Ok(member) => {
            println!("Logged in as: {} ({})", member.name, member.mention_name);
        }
        Err(e) => {
            println!("Error fetching member info: {}", e);
        }
    }

    // Search for the most recent stories
    println!("\nFetching recent stories...");
    match client
        .search_stories("created:2024-04-12..*".to_string(), Some(5))
        .await
    {
        Ok(results) => {
            println!("Recent stories:");
            for story in results.data.iter().take(5) {
                println!("- {} ({}): {}", story.id, story.story_type, story.name);

                println!("  State ID: {}", story.workflow_state_id);
                println!("  URL: {}", story.app_url);
            }

            // If we have at least one story, let's examine it in detail
            if !results.data.is_empty() {
                let first_story_id = results.data[0].id;
                match client.get_story(first_story_id).await {
                    Ok(detailed_story) => {
                        println!("\nDetailed story: {}", detailed_story.name);
                        println!("ID: {}", detailed_story.id);
                        println!("Type: {}", detailed_story.story_type);
                        println!(
                            "State: Workflow state ID {}",
                            detailed_story.workflow_state_id
                        );
                        println!("App URL: {}", detailed_story.app_url);
                    }
                    Err(e) => println!("Error fetching detailed story: {}", e),
                }
            }
        }
        Err(e) => {
            println!("Error searching for stories: {}", e);
        }
    }

    // Get epic by ID: 32202
    match client.get_epic(32202).await {
        Ok(epic) => {
            println!("\nEpic: {}", epic.name);
            println!("ID: {}", epic.id);
            println!("App URL: {}", epic.app_url);
            println!("Created at: {}", epic.created_at.unwrap_or_default());
            println!("Updated at: {}", epic.updated_at.unwrap_or_default());
            println!("Completed at: {}", epic.completed_at.unwrap_or_default());
            println!("Started at: {}", epic.started_at.unwrap_or_default());
        }
        Err(e) => println!("Error fetching epic: {}", e),
    }

    // Get stories by iteration ID: 32706
    match client.get_iteration_stories(32706).await {
        Ok(stories) => {
            println!("\nStories in iteration 32706:");
            for (index, story) in stories.iter().take(5).enumerate() {
                println!(
                    "{}. {} ({}): {}",
                    index + 1,
                    story.id,
                    story.story_type,
                    story.name
                );
                println!("   Status: {}", story.workflow_state_id);
                println!("   URL: {}", story.app_url);
            }
            println!("Total stories in iteration: {}", stories.len());
        }
        Err(e) => println!("Error fetching iteration stories: {}", e),
    }

    Ok(())
}
