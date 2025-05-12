use std::error::Error;
use std::env;
use shortcut_api::apis::configuration::Configuration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Starting lazysc");
    
    let api_key = env::var("SHORTCUT_API_KEY").expect("SHORTCUT_API_KEY must be set");
    
    let mut configuration = Configuration::new();
    configuration.bearer_access_token = Some(api_key);
    
    println!("Bye!");
    Ok(())
} 