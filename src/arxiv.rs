use anyhow::{Context, Result};
use regex::Regex;

pub async fn download_pdf(url: &str) -> Result<Vec<u8>> {
    let response = reqwest::get(url)
        .await
        .context("Failed to send request to arXiv")?;

    if !response.status().is_success() {
        anyhow::bail!("Failed to download PDF: HTTP {}", response.status());
    }

    let bytes = response
        .bytes()
        .await
        .context("Failed to read PDF bytes")?;

    Ok(bytes.to_vec())
}

pub fn transform_url(url: &str) -> Result<String> {
    // arXiv URLs can be:
    // https://arxiv.org/abs/2403.12345
    // https://arxiv.org/pdf/2403.12345.pdf
    // https://arxiv.org/abs/2403.12345v1
    
    let re = Regex::new(r"arxiv\.org/abs/(\d+\.\d+)(v\d+)?")?;
    if let Some(caps) = re.captures(url) {
        let id = &caps[1];
        let version = caps.get(2).map_or("", |m| m.as_str());
        return Ok(format!("https://arxiv.org/pdf/{}{}.pdf", id, version));
    }

    // If it's already a PDF link or something else, try to return it or bail
    if url.contains("arxiv.org/pdf/") && url.ends_with(".pdf") {
        return Ok(url.to_string());
    }

    anyhow::bail!("Invalid or unsupported arXiv URL: {}", url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_url() {
        assert_eq!(
            transform_url("https://arxiv.org/abs/2403.12345").unwrap(),
            "https://arxiv.org/pdf/2403.12345.pdf"
        );
        assert_eq!(
            transform_url("https://arxiv.org/abs/2403.12345v2").unwrap(),
            "https://arxiv.org/pdf/2403.12345v2.pdf"
        );
        assert_eq!(
            transform_url("https://arxiv.org/pdf/2403.12345.pdf").unwrap(),
            "https://arxiv.org/pdf/2403.12345.pdf"
        );
    }
}
