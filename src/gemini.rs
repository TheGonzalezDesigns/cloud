use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::{json, Value};
use std::env;

use crate::session::Session;

pub struct GeminiClient {
    client: Client,
    api_key: String,
}

impl GeminiClient {
    pub fn new() -> Result<Self> {
        let api_key = env::var("GEMINI_API_KEY")
            .unwrap_or_else(|_| "dummy".to_string());
        
        Ok(Self {
            client: Client::new(),
            api_key,
        })
    }
    
    pub async fn find_matches(
        &self,
        description: &str,
        sessions: &[Session],
        top_k: usize,
    ) -> Result<Vec<(Session, f32)>> {
        let mut scored_sessions = Vec::new();
        
        // Limit processing to prevent stack overflow
        let sessions_to_process = std::cmp::min(sessions.len(), 50);
        
        for session in &sessions[..sessions_to_process] {
            let score = self.calculate_similarity(description, &session.get_searchable_text()).await
                .unwrap_or(0.0);
            
            if score > 0.1 { // Only include sessions with meaningful relevance
                let mut session_with_score = session.clone();
                session_with_score.match_score = Some(score);
                scored_sessions.push((session_with_score, score));
            }
        }
        
        // Sort by score descending and take top k
        scored_sessions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored_sessions.truncate(top_k);
        
        Ok(scored_sessions)
    }
    
    async fn calculate_similarity(&self, query: &str, content: &str) -> Result<f32> {
        // Try Gemini first if API key is available
        if self.api_key != "dummy" {
            match self.call_gemini_api(query, content).await {
                Ok(score) => return Ok(score),
                Err(_) => {
                    // Fall back to keyword matching if Gemini fails
                    return Ok(self.simple_similarity(query, content));
                }
            }
        }
        
        // Use keyword matching as fallback
        Ok(self.simple_similarity(query, content))
    }
    
    async fn call_gemini_api(&self, query: &str, content: &str) -> Result<f32> {
        let content_preview = content.chars().take(2000).collect::<String>();
        
        let prompt = format!(
            "Rate how well this conversation content matches the query on a scale of 0.0 to 1.0. \n\nQuery: '{}'\n\nConversation content: '{}'\n\nRespond with only a number between 0.0 and 1.0:",
            query,
            content_preview
        );
        
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-flash:generateContent?key={}",
            self.api_key
        );
        
        let payload = json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }]
        });
        
        let response = self.client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .context("Failed to send request to Gemini")?;
        
        let response_text = response.text().await
            .context("Failed to read response from Gemini")?;
        
        let response_json: Value = serde_json::from_str(&response_text)
            .context("Failed to parse Gemini response")?;
        
        // Extract the score from the response
        let content = response_json
            .get("candidates")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.get(0))
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str())
            .unwrap_or("0.0");
        
        // Parse the score
        let score = content.trim().parse::<f32>().unwrap_or(0.0);
        Ok(score.clamp(0.0, 1.0))
    }
    
    fn simple_similarity(&self, query: &str, content: &str) -> f32 {
        let query_lower = query.to_lowercase();
        let query_words: Vec<&str> = query_lower.split_whitespace().collect();
        let content_lower = content.to_lowercase();
        
        let mut matches = 0;
        for word in &query_words {
            if content_lower.contains(word) {
                matches += 1;
            }
        }
        
        if query_words.is_empty() {
            0.0
        } else {
            (matches as f32) / (query_words.len() as f32)
        }
    }
}