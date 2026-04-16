use anyhow::{Context, Result};

pub fn extract_text(pdf_data: &[u8]) -> Result<String> {
    let text = pdf_extract::extract_text_from_mem(pdf_data)
        .context("Failed to extract text from PDF")?;
    
    Ok(text)
}
