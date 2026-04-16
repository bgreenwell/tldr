use anyhow::{Context, Result};
use base64::{engine::general_purpose, Engine as _};
use crate::models::{Content, Part, SummaryRequest, SummaryResponse, GenerationConfig, Blob};

const SYSTEM_INSTRUCTION: &str = "You are a technical research assistant. Summarize arXiv papers for a highly technical audience (PhD level). Use the following headers: **The Core Problem**, **Key Mathematical/Algorithmic Innovation**, **Empirical Results**, and **Critique/Limitations**.";

pub async fn summarize_text(text: &str, api_key: &str, model: &str) -> Result<String> {
    let part = Part::Text {
        text: format!("Please summarize the following paper content:\n\n{}", text),
    };
    call_gemini(vec![part], api_key, model).await
}

pub async fn summarize_pdf(pdf_bytes: &[u8], api_key: &str, model: &str) -> Result<String> {
    let base64_data = general_purpose::STANDARD.encode(pdf_bytes);
    
    let parts = vec![
        Part::Text {
            text: "Please provide a technical summary of this research paper.".to_string(),
        },
        Part::InlineData {
            inline_data: Blob {
                mime_type: "application/pdf".to_string(),
                data: base64_data,
            },
        },
    ];

    call_gemini(parts, api_key, model).await
}

async fn call_gemini(parts: Vec<Part>, api_key: &str, model: &str) -> Result<String> {
    let client = reqwest::Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        model, api_key
    );

    let request = SummaryRequest {
        contents: vec![Content { parts }],
        system_instruction: Some(Content {
            parts: vec![Part::Text {
                text: SYSTEM_INSTRUCTION.to_string(),
            }],
        }),
        generation_config: GenerationConfig {
            temperature: 0.1,
            response_mime_type: "text/plain".to_string(),
        },
    };

    let response = client
        .post(url)
        .json(&request)
        .send()
        .await
        .context("Failed to send request to Gemini API")?;

    if !response.status().is_success() {
        let status = response.status();
        let error_body = response.text().await.unwrap_or_default();
        anyhow::bail!("Gemini API error ({}): {}", status, error_body);
    }

    let summary_res: SummaryResponse = response
        .json()
        .await
        .context("Failed to parse Gemini API response")?;

    let candidate = summary_res.candidates.get(0)
        .context("No candidates found in Gemini response")?;

    for part in &candidate.content.parts {
        if let Part::Text { text } = part {
            return Ok(text.clone());
        }
    }

    anyhow::bail!("No text part found in Gemini response candidate")
}
