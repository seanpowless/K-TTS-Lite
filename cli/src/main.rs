use clap::{Parser, Subcommand};
use colored::*;
use serde_json::Value;

#[derive(Parser)]
#[command(name = "ktts")]
#[command(about = "Kemosabe TTS Lite CLI - Simple text-to-speech client", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Service URL
    #[arg(long, default_value = "http://localhost:9877", global = true)]
    url: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Speak text using TTS
    Speak {
        /// Text to speak
        text: String,

        /// Speech speed (0.5 - 2.0)
        #[arg(long, short, default_value = "1.0")]
        speed: f32,

        /// Output file path (optional)
        #[arg(long, short)]
        output: Option<String>,
    },

    /// Save speech to file
    File {
        /// Text to convert
        text: String,

        /// Output file path
        #[arg(long, short)]
        output: String,

        /// Speech speed (0.5 - 2.0)
        #[arg(long, short, default_value = "1.0")]
        speed: f32,
    },

    /// Check service status
    Status,

    /// Health check
    Health,

    /// Show service information
    Info,

    /// Test service connectivity
    Test,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let client = reqwest::Client::new();

    match cli.command {
        Commands::Speak { text, speed, output } => {
            handle_speak(&client, &cli.url, &text, speed, output).await;
        }
        Commands::File { text, output, speed } => {
            handle_file(&client, &cli.url, &text, &output, speed).await;
        }
        Commands::Status => {
            handle_status(&client, &cli.url).await;
        }
        Commands::Health => {
            handle_health(&client, &cli.url).await;
        }
        Commands::Info => {
            handle_info(&client, &cli.url).await;
        }
        Commands::Test => {
            handle_test(&client, &cli.url).await;
        }
    }
}

async fn handle_speak(client: &reqwest::Client, url: &str, text: &str, speed: f32, output: Option<String>) {
    let endpoint = format!("{}/speak", url);

    let mut body = serde_json::json!({
        "text": text,
        "speed": speed
    });

    if let Some(path) = output {
        body["output_file"] = serde_json::json!(path);
    }

    match client.post(&endpoint).json(&body).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                match resp.json::<Value>().await {
                    Ok(data) => {
                        if data["status"] == "success" {
                            println!("{} Speech synthesized ({} ms)", "✓".green(), data["duration_ms"]);
                            if let Some(file) = data["audio_file"].as_str() {
                                println!("  Saved to: {}", file.cyan());
                            }
                            println!("  Voice: {}", data["voice"].as_str().unwrap_or("unknown"));
                            println!("  {}", data["powered_by"].as_str().unwrap_or("").dimmed());
                        } else {
                            println!("{} {}", "✗".red(), data["error"].as_str().unwrap_or("Unknown error"));
                        }
                    }
                    Err(e) => {
                        println!("{} Failed to parse response: {}", "✗".red(), e);
                    }
                }
            } else {
                println!("{} Request failed: {}", "✗".red(), resp.status());
            }
        }
        Err(e) => {
            println!("{} Failed to connect to service: {}", "✗".red(), e);
            println!("  Make sure the Kemosabe TTS Lite service is running");
        }
    }
}

async fn handle_file(client: &reqwest::Client, url: &str, text: &str, output_path: &str, speed: f32) {
    let endpoint = format!("{}/speak_file", url);

    let body = serde_json::json!({
        "text": text,
        "output_path": output_path,
        "speed": speed
    });

    match client.post(&endpoint).json(&body).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                match resp.json::<Value>().await {
                    Ok(data) => {
                        if data["status"] == "success" {
                            println!("{} Speech saved ({} ms)", "✓".green(), data["duration_ms"]);
                            println!("  File: {}", data["audio_file"].as_str().unwrap_or(output_path).cyan());
                        } else {
                            println!("{} {}", "✗".red(), data["error"].as_str().unwrap_or("Unknown error"));
                        }
                    }
                    Err(e) => {
                        println!("{} Failed to parse response: {}", "✗".red(), e);
                    }
                }
            } else {
                println!("{} Request failed: {}", "✗".red(), resp.status());
            }
        }
        Err(e) => {
            println!("{} Failed to connect to service: {}", "✗".red(), e);
        }
    }
}

async fn handle_status(client: &reqwest::Client, url: &str) {
    let endpoint = format!("{}/status", url);

    match client.get(&endpoint).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                match resp.json::<Value>().await {
                    Ok(data) => {
                        println!("{}", "Kemosabe TTS Lite Status".bold());
                        println!("  Status: {}", data["status"].as_str().unwrap_or("unknown").green());
                        println!("  Voice: {} ({})",
                            data["voice_name"].as_str().unwrap_or("unknown"),
                            if data["voice_loaded"].as_bool().unwrap_or(false) { "loaded".green() } else { "not loaded".red() }
                        );
                        println!("  Version: {}", data["version"].as_str().unwrap_or("unknown"));
                        println!("  Uptime: {} seconds", data["uptime_seconds"].as_u64().unwrap_or(0));
                        println!("  Tier: {}", data["tier"].as_str().unwrap_or("unknown").cyan());
                        println!("  {}", data["powered_by"].as_str().unwrap_or("").dimmed());
                    }
                    Err(e) => {
                        println!("{} Failed to parse response: {}", "✗".red(), e);
                    }
                }
            } else {
                println!("{} Request failed: {}", "✗".red(), resp.status());
            }
        }
        Err(e) => {
            println!("{} Failed to connect to service: {}", "✗".red(), e);
        }
    }
}

async fn handle_health(client: &reqwest::Client, url: &str) {
    let endpoint = format!("{}/health", url);

    match client.get(&endpoint).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                match resp.json::<Value>().await {
                    Ok(data) => {
                        if data["healthy"].as_bool().unwrap_or(false) {
                            println!("{} Service is healthy", "✓".green());
                        } else {
                            println!("{} Service is unhealthy", "✗".red());
                        }
                    }
                    Err(e) => {
                        println!("{} Failed to parse response: {}", "✗".red(), e);
                    }
                }
            } else {
                println!("{} Request failed: {}", "✗".red(), resp.status());
            }
        }
        Err(e) => {
            println!("{} Failed to connect to service: {}", "✗".red(), e);
        }
    }
}

async fn handle_info(client: &reqwest::Client, url: &str) {
    let endpoint = format!("{}/info", url);

    match client.get(&endpoint).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                match resp.json::<Value>().await {
                    Ok(data) => {
                        println!("{}", data["service"].as_str().unwrap_or("Kemosabe TTS Lite").bold());
                        println!("  Version: {}", data["version"].as_str().unwrap_or("unknown"));
                        println!("  Voice: {}", data["voice"].as_str().unwrap_or("unknown"));
                        println!("  Tier: {}", data["tier"].as_str().unwrap_or("unknown").cyan());
                        println!("\n  {}", data["description"].as_str().unwrap_or(""));
                        println!("\n  Learn more: {}", data["learn_more"].as_str().unwrap_or("").cyan());

                        if let Some(upgrade) = data["upgrade_info"].as_object() {
                            println!("\n{}", "Upgrade Options:".bold());
                            if let Some(standard) = upgrade.get("standard") {
                                println!("  {} {}", "Standard:".yellow(), standard.as_str().unwrap_or(""));
                            }
                            if let Some(plus) = upgrade.get("plus") {
                                println!("  {} {}", "Plus:".yellow(), plus.as_str().unwrap_or(""));
                            }
                            if let Some(pro) = upgrade.get("pro") {
                                println!("  {} {}", "Pro:".yellow(), pro.as_str().unwrap_or(""));
                            }
                        }
                    }
                    Err(e) => {
                        println!("{} Failed to parse response: {}", "✗".red(), e);
                    }
                }
            } else {
                println!("{} Request failed: {}", "✗".red(), resp.status());
            }
        }
        Err(e) => {
            println!("{} Failed to connect to service: {}", "✗".red(), e);
        }
    }
}

async fn handle_test(client: &reqwest::Client, url: &str) {
    let endpoint = format!("{}/health", url);

    print!("Testing connection to {}... ", url);

    match client.get(&endpoint).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                println!("{}", "✓ Service is running".green());
            } else {
                println!("{}", "✗ Service responded with error".red());
            }
        }
        Err(_) => {
            println!("{}", "✗ Service is not responding".red());
            println!("  Make sure the Kemosabe TTS Lite service is running");
        }
    }
}
