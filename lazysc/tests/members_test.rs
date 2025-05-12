use dotenvy::dotenv;
use lazysc::shortcut::ShortcutConfig;
use std::env;
use std::error::Error;

#[tokio::test]
async fn test_member_loading() -> Result<(), Box<dyn Error>> {
    println!("Starting member loading test");

    // Load .env file if it exists
    let _ = dotenv();

    // Try to get API key from environment
    let api_key = env::var("SHORTCUT_API_KEY")
        .expect("SHORTCUT_API_KEY must be set in environment or .env file");

    // Initialize the Shortcut client
    let config = ShortcutConfig::new(api_key);
    let client = config.build_client();

    // First get current member for comparison
    let current_member = match client.get_current_member().await {
        Ok(member) => {
            println!("Logged in as: {} ({})", member.name, member.mention_name);
            Some(member)
        }
        Err(e) => {
            println!("Error fetching current member info: {}", e);
            None
        }
    };

    // Now fetch all members
    println!("\nFetching all members...");
    match client.list_members().await {
        Ok(members) => {
            println!("Successfully loaded {} members", members.len());

            // Print first few members for inspection
            for (i, member) in members.iter().take(5).enumerate() {
                let name = member
                    .profile
                    .name
                    .as_ref()
                    .unwrap_or(&member.profile.mention_name);
                println!(
                    "Member {}: {} ({})",
                    i + 1,
                    name,
                    member.profile.mention_name
                );
                println!("  ID: {}", member.id);
                println!("  Role: {}", member.role);
                println!("  State: {:?}", member.state);

                // Check if this is the current member
                if let Some(ref current) = current_member {
                    if current.id == member.id {
                        println!("  This is the current user!");
                    }
                }
            }

            // Look for disabled members and check if they're being included in the result
            let disabled_count = members.iter().filter(|m| m.disabled).count();
            println!("\nDisabled members: {}/{}", disabled_count, members.len());

            if disabled_count > 0 {
                println!("First few disabled members:");
                for member in members.iter().filter(|m| m.disabled).take(3) {
                    let name = member
                        .profile
                        .name
                        .as_ref()
                        .unwrap_or(&member.profile.mention_name);
                    println!("- {} ({})", name, member.profile.mention_name);
                }
            }
        }
        Err(e) => {
            println!("Error fetching members: {}", e);
        }
    }

    // Now check the organization param - first try with no org param to match curl
    // This shouldn't be necessary but we're testing both ways
    let client_no_org = config.build_client();
    println!("\nFetching members without org parameter...");
    match client_no_org.list_members().await {
        Ok(members) => {
            println!(
                "Success - loaded {} members without org parameter",
                members.len()
            );
        }
        Err(e) => {
            println!("Error fetching members without org parameter: {}", e);
        }
    }

    // Try with an org param if it's available
    match env::var("SHORTCUT_ORG_SLUG") {
        Ok(org_slug) => {
            let client_with_org = config.build_client().with_organization(org_slug.clone());
            println!("\nFetching members with org parameter ({})...", org_slug);
            match client_with_org.list_members().await {
                Ok(members) => {
                    println!(
                        "Success - loaded {} members with org parameter",
                        members.len()
                    );
                }
                Err(e) => {
                    println!("Error fetching members with org parameter: {}", e);
                }
            }
        }
        Err(_) => {
            println!("Skipping org parameter test (SHORTCUT_ORG_SLUG not set)");
        }
    }

    Ok(())
}
