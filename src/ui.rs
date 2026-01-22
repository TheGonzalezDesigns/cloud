use crate::session::Session;
use std::path::Path;

pub fn display_sessions(matches: &[(Session, f32)], single_match: bool) {
    if single_match {
        let (session, score) = &matches[0];
        println!("📍 Match: {:.0}% | {}", score * 100.0, format_session_info(session));
        return;
    }

    println!("\n🔍 Found {} matching conversation(s):\n", matches.len());
    
    for (i, (session, score)) in matches.iter().enumerate() {
        let rank = i + 1;
        let percentage = (score * 100.0) as u8;
        
        println!("{}. 📊 Match: {}% | {}", 
                rank, 
                percentage,
                format_session_info(session));
        
        if let Some(tldr) = &session.preview {
            println!("   💬 Preview: {}", tldr);
        }
        
        println!();
    }
}

fn format_session_info(session: &Session) -> String {
    let mut parts = Vec::new();
    
    // Project path (shortened)
    if let Some(path) = &session.project_path {
        let short_path = shorten_path(path);
        parts.push(format!("📁 {}", short_path));
    }
    
    // Message count
    if let Some(count) = session.message_count {
        parts.push(format!("💬 {} msgs", count));
    }
    
    // Try to extract date info from session ID or path
    if let Some(date_info) = extract_date_info(&session.id) {
        parts.push(format!("📅 {}", date_info));
    }
    
    parts.join(" | ")
}

fn shorten_path(path: &str) -> String {
    let path_obj = Path::new(path);
    
    // If it's under home directory, replace with ~
    if let Ok(home) = std::env::var("HOME") {
        if path.starts_with(&home) {
            let relative = path.strip_prefix(&home).unwrap_or(path);
            return format!("~{}", relative);
        }
    }
    
    // Otherwise, just show the last 2-3 components
    let components: Vec<_> = path_obj.components().collect();
    if components.len() > 3 {
        format!(".../{}", 
               components[components.len()-2..].iter()
                   .map(|c| c.as_os_str().to_string_lossy())
                   .collect::<Vec<_>>()
                   .join("/"))
    } else {
        path.to_string()
    }
}

fn extract_date_info(session_id: &str) -> Option<String> {
    // Try to find date patterns in the session ID
    // This is a simple heuristic - could be improved
    if session_id.contains("2024") || session_id.contains("2025") {
        // Extract what looks like a date
        return Some("recent".to_string());
    }
    
    None
}