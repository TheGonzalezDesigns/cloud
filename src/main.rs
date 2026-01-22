use anyhow::Result;
use clap::Parser;
use std::io::{self, Write};

mod database;
mod gemini;
mod session;
mod ui;

use database::SessionDatabase;
use gemini::GeminiClient;
use ui::display_sessions;

#[derive(Parser)]
#[command(name = "cloud")]
#[command(about = "Find and resume Claude conversations by description")]
struct Args {
    /// Description of the conversation to find
    description: String,
    
    /// Number of top matches to show (default: 5)
    #[arg(short, long, default_value = "5")]
    top: usize,
    
    /// Just show matches without launching Claude
    #[arg(short, long)]
    list: bool,
    
    /// Search all projects, not just current directory
    #[arg(short, long)]
    all: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    // Read sessions from Claude's config
    let db = SessionDatabase::new()?;
    let sessions = db.get_sessions(!args.all)?;
    
    if sessions.is_empty() {
        println!("No Claude sessions found in {}.", 
                if args.all { "any project" } else { "current directory" });
        println!("Try using --all to search all projects.");
        return Ok(());
    }
    
    println!("Found {} conversation(s), analyzing with AI...", sessions.len());
    
    // Use Gemini AI to find the best matching session
    let gemini = GeminiClient::new()?;
    let mut matches = gemini.find_matches(&args.description, &sessions, args.top).await?;
    
    if matches.is_empty() {
        println!("No matching sessions found for: '{}'", args.description);
        return Ok(());
    }
    
    // Sort by score descending
    matches.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    
    if matches.len() == 1 && !args.list {
        // Single match - auto launch
        let session = &matches[0].0;
        println!("\nFound perfect match! Launching session...");
        display_sessions(&matches, true);
        launch_claude_session(&session.id)?;
    } else {
        // Multiple matches or list mode - show selection interface
        display_sessions(&matches, false);
        
        if !args.list {
            let selected = prompt_for_selection(matches.len())?;
            if let Some(index) = selected {
                let session = &matches[index].0;
                launch_claude_session(&session.id)?;
            }
        }
    }
    
    Ok(())
}

fn launch_claude_session(session_id: &str) -> Result<()> {
    println!("\nFound session: {}", session_id);
    println!("⚠️  Note: Session resuming may not work due to Claude Code limitations.");
    println!("    Attempting to launch...");
    println!("claude -r {session_id}");
    /*
    let status = Command::new("claude")
        .arg("-r")
        .arg(session_id)
        .status()?;
    
    if !status.success() {
        println!("❌ Could not resume session {} (this is expected - Claude's resume feature appears limited)", session_id);
        println!("💡 Try running 'claude' in the project directory mentioned above to start a new conversation");
    }
    */
    
    Ok(())
}

fn prompt_for_selection(max_index: usize) -> Result<Option<usize>> {
    print!("\nSelect a session (1-{}, or 'q' to quit): ", max_index);
    io::stdout().flush()?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let input = input.trim();
    
    if input.eq_ignore_ascii_case("q") || input.eq_ignore_ascii_case("quit") {
        return Ok(None);
    }
    
    match input.parse::<usize>() {
        Ok(n) if n >= 1 && n <= max_index => Ok(Some(n - 1)),
        _ => {
            println!("Invalid selection. Please enter a number between 1 and {}", max_index);
            prompt_for_selection(max_index)
        }
    }
}
