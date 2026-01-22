use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub content: String,
    pub preview: Option<String>,
    pub project_path: Option<String>,
    pub message_count: Option<usize>,
    pub match_score: Option<f32>,
}

impl Session {
    pub fn new(id: String, content: String) -> Self {
        let preview = if content.chars().count() > 200 {
            let truncated: String = content.chars().take(200).collect();
            Some(format!("{}...", truncated))
        } else {
            Some(content.clone())
        };
        
        Self {
            id,
            content,
            preview,
            project_path: None,
            message_count: None,
            match_score: None,
        }
    }
    
    pub fn get_searchable_text(&self) -> String {
        self.content.clone()
    }
    
    pub fn get_tldr(&self) -> String {
        let lines: Vec<&str> = self.content.lines().collect();
        if lines.is_empty() {
            return "Empty conversation".to_string();
        }
        
        // Get first and last meaningful messages
        let first = lines.first().unwrap_or(&"");
        let last = if lines.len() > 1 {
            lines.last().unwrap_or(&"")
        } else {
            first
        };
        
        let first_truncated = if first.len() > 50 {
            format!("{}...", &first[..50])
        } else {
            first.to_string()
        };
        
        if first != last && !last.is_empty() {
            let last_truncated = if last.len() > 50 {
                format!("{}...", &last[..50])
            } else {
                last.to_string()
            };
            format!("{} → {}", first_truncated, last_truncated)
        } else {
            first_truncated
        }
    }
}