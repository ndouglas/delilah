use crate::model::book::{Book, Enrichment};
use crate::model::profile::Profile;
use anyhow::{Context, Result};
use serde::Deserialize;

pub const DEFAULT_MODEL: &str = "claude-sonnet-4-6";

pub fn build_enrichment_prompt(
    book: &Book,
    profile: &Profile,
    neighbors: &[(String, String)],
) -> String {
    let mut prompt = format!(
        "You are a personal librarian for {}. {}\n\n\
         Their reading goals:\n{}\n\n\
         Analyze this book and provide a personalized assessment:\n\n\
         Title: {}\n\
         Author: {}\n\
         Category: {}",
        profile.name,
        profile.background,
        profile.goals.iter().map(|g| format!("- {}", g)).collect::<Vec<_>>().join("\n"),
        book.title,
        book.author,
        book.category,
    );

    if let Some(genre) = &book.genre {
        prompt.push_str(&format!("\nGenre: {}", genre));
    }

    if !neighbors.is_empty() {
        prompt.push_str("\n\nNearby books in the library:");
        for (id, title) in neighbors {
            prompt.push_str(&format!("\n- {} ({})", title, id));
        }
    }

    prompt.push_str(&format!(
        "\n\nRespond with ONLY a JSON object (no markdown, no explanation) with these fields:\n\
         - \"summary\": Brief summary of the book (2-3 sentences)\n\
         - \"why_read\": Why {} specifically should read this book, given their background and goals (2-3 sentences)\n\
         - \"expected_value\": What they will gain from reading it (1-2 sentences)\n\
         - \"difficulty\": One of: \"introductory\", \"moderate\", \"challenging\", \"advanced\"\n\
         - \"estimated_hours\": Estimated hours to read (integer)",
        profile.name,
    ));

    prompt
}

pub fn parse_enrichment_response(json_str: &str) -> Result<Enrichment> {
    let json_str = json_str.trim();
    let json_str = if json_str.starts_with("```") {
        json_str
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim()
    } else {
        json_str
    };

    let parsed: EnrichmentResponse = serde_json::from_str(json_str)
        .context("parsing enrichment JSON response")?;

    Ok(Enrichment {
        summary: parsed.summary,
        why_read: parsed.why_read,
        expected_value: parsed.expected_value,
        difficulty: parsed.difficulty,
        estimated_hours: parsed.estimated_hours,
    })
}

#[derive(Deserialize)]
struct EnrichmentResponse {
    summary: Option<String>,
    why_read: Option<String>,
    expected_value: Option<String>,
    difficulty: Option<String>,
    estimated_hours: Option<u32>,
}

pub async fn call_claude(prompt: &str, api_key: &str, model: &str) -> Result<String> {
    let client = reqwest::Client::new();

    let body = serde_json::json!({
        "model": model,
        "max_tokens": 4096,
        "messages": [{
            "role": "user",
            "content": prompt
        }]
    });

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .context("calling Claude API")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Claude API error {}: {}", status, body);
    }

    let resp: ApiResponse = response.json().await.context("parsing Claude API response")?;

    resp.content
        .first()
        .and_then(|c| c.text.clone())
        .ok_or_else(|| anyhow::anyhow!("No text content in Claude response"))
}

#[derive(Deserialize)]
struct ApiResponse {
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: Option<String>,
}
