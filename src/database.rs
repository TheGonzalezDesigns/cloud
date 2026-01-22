use anyhow::{Context, Result};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use crate::session::Session;

#[derive(serde::Deserialize)]
struct ClaudeConfig {
    projects: HashMap<String, ProjectConfig>,
}

#[derive(serde::Deserialize)]
struct ProjectConfig {
    history: Vec<HistoryEntry>,
    #[serde(rename = "lastSessionId")]
    last_session_id: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum HistoryEntry {
    Simple(String),
    Complex {
        display: String,
        #[serde(rename = "pastedText")]
        pasted_text: Option<String>,
    },
}

pub struct SessionDatabase {
    config_path: PathBuf,
}

impl SessionDatabase {
    pub fn new() -> Result<Self> {
        let home = env::var("HOME").context("HOME environment variable not set")?;
        let config_path = PathBuf::from(home).join(".claude.json");
        
        if !config_path.exists() {
            anyhow::bail!("Claude config not found at {:?}", config_path);
        }
        
        Ok(Self { config_path })
    }
    
    pub fn get_sessions(&self, filter_by_cwd: bool) -> Result<Vec<Session>> {
        let content = fs::read_to_string(&self.config_path)
            .context("Failed to read Claude config")?;
        
        let config: ClaudeConfig = serde_json::from_str(&content)
            .context("Failed to parse Claude config")?;
        
        let current_dir = if filter_by_cwd {
            Some(env::current_dir().context("Failed to get current directory")?)
        } else {
            None
        };
        
        let mut sessions = Vec::new();
        
        for (project_path, project_config) in config.projects {
            // Filter by current working directory if requested
            if let Some(ref cwd) = current_dir {
                let project_pathbuf = PathBuf::from(&project_path);
                if !cwd.starts_with(&project_pathbuf) && !project_pathbuf.starts_with(cwd) {
                    continue;
                }
            }
            
            // Skip if no history
            if project_config.history.is_empty() {
                continue;
            }
            
            // Create a session from the conversation history
            let conversation_content = project_config.history.iter()
                .map(|entry| match entry {
                    HistoryEntry::Simple(text) => text.clone(),
                    HistoryEntry::Complex { display, .. } => display.clone(),
                })
                .collect::<Vec<_>>()
                .join("\n");
            
            // Only include sessions with valid session IDs (UUIDs)
            if let Some(session_id) = project_config.last_session_id {
                // Check if it looks like a valid UUID session ID (36 chars, 4 dashes)
                let trimmed_id = session_id.trim();
                if trimmed_id.len() == 36 && trimmed_id.chars().filter(|&c| c == '-').count() == 4 {
                    let mut session = Session::new(trimmed_id.to_string(), conversation_content);
                    session.project_path = Some(project_path);
                    session.message_count = Some(project_config.history.len());
                    sessions.push(session);
                }
            }
        }
        
        Ok(sessions)
    }
}