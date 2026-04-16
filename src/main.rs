mod arxiv;
mod pdf;
mod gemini;
mod models;

use clap::Parser;
use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// arXiv URL to summarize (e.g., https://arxiv.org/abs/2403.12345)
    url: String,

    /// Gemini API Key (can also be set via GEMINI_API_KEY environment variable)
    #[arg(short, long, env = "GEMINI_API_KEY")]
    api_key: Option<String>,

    /// Gemini model to use
    #[arg(short, long, default_value = "gemini-1.5-flash-latest")]
    model: String,

    /// Upload PDF directly to Gemini (better for layout preservation)
    #[arg(short, long)]
    direct: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let api_key = args.api_key.context(
        "Gemini API key is required. Provide it via --api-key or set GEMINI_API_KEY environment variable."
    )?;

    println!("🚀 Targeting arXiv: {}", args.url);
    println!("🤖 Using model: {}", args.model);
    if args.direct {
        println!("📤 Using direct PDF upload mode");
    }

    // 1. Transform URL
    let pdf_url = arxiv::transform_url(&args.url)?;

    // 2. Download PDF
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner()
        .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
        .template("{spinner:.green} {msg}")?);
    pb.set_message("Downloading PDF from arXiv...");
    pb.enable_steady_tick(Duration::from_millis(100));

    let pdf_data = arxiv::download_pdf(&pdf_url).await?;
    pb.finish_with_message(format!("✅ Downloaded {} bytes", pdf_data.len()));

    let summary = if args.direct {
        // 4a. Call Gemini API directly with PDF
        let pb = ProgressBar::new_spinner();
        pb.set_style(ProgressStyle::default_spinner()
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
            .template("{spinner:.magenta} {msg}")?);
        pb.set_message(format!("Generating summary from PDF with {}...", args.model));
        pb.enable_steady_tick(Duration::from_millis(100));

        let summary = gemini::summarize_pdf(&pdf_data, &api_key, &args.model).await?;
        pb.finish_with_message("✅ Summary generated!");
        summary
    } else {
        // 3. Extract Text Locally
        let pb = ProgressBar::new_spinner();
        pb.set_style(ProgressStyle::default_spinner()
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
            .template("{spinner:.blue} {msg}")?);
        pb.set_message("Extracting text locally from PDF...");
        pb.enable_steady_tick(Duration::from_millis(100));

        let text = pdf::extract_text(&pdf_data)?;
        pb.finish_with_message(format!("✅ Extracted {} characters", text.len()));

        // 4b. Call Gemini API with Text
        let pb = ProgressBar::new_spinner();
        pb.set_style(ProgressStyle::default_spinner()
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ ")
            .template("{spinner:.magenta} {msg}")?);
        pb.set_message(format!("Generating summary from text with {}...", args.model));
        pb.enable_steady_tick(Duration::from_millis(100));

        let summary = gemini::summarize_text(&text, &api_key, &args.model).await?;
        pb.finish_with_message("✅ Summary generated!");
        summary
    };
    
    println!("\n--- TECHNICAL SUMMARY ---\n");
    println!("{}", summary);
    println!("\n-------------------------\n");

    Ok(())
}
