# Project Overview: tldr

`tldr` is a high-performance Rust CLI tool designed for researchers and engineers to obtain technical summaries of arXiv papers. It streamlines the research process by automating PDF retrieval and leveraging the Gemini API for deep technical analysis.

## Core Technologies
- **Language**: Rust (Edition 2024)
- **Runtime**: `tokio` (Asynchronous IO)
- **CLI**: `clap` (v4) with environment variable support
- **Networking**: `reqwest`
- **PDF Handling**: `pdf-extract` (local extraction) & Base64 encoding (direct upload)
- **LLM**: Gemini API (`gemini-1.5-flash-latest` by default)
- **UI**: `indicatif` (Progress spinners)

## Architecture
The application follows a pipeline architecture:
1. **URL Parsing**: `arxiv.rs` transforms `abs/` URLs to `pdf/` download links using regex.
2. **Retrieval**: `arxiv.rs` streams PDF bytes into memory.
3. **Processing**: 
    - **Local Mode**: `pdf.rs` extracts raw text from the PDF.
    - **Direct Mode**: `gemini.rs` base64-encodes the PDF bytes for multi-modal inference.
4. **Summarization**: `gemini.rs` communicates with the Gemini `generateContent` endpoint using structured `models.rs` definitions.
5. **Output**: Renders a structured Markdown summary to the terminal.

## Building and Running

### Prerequisites
- Rust (latest stable)
- Gemini API Key (set as `GEMINI_API_KEY` environment variable)

### Commands
- **Build**: `cargo build --release`
- **Run (Local Text Extraction)**: `cargo run -- <ARXIV_URL>`
- **Run (Direct PDF Upload - Recommended)**: `cargo run -- <ARXIV_URL> --direct`
- **Change Model**: `cargo run -- <ARXIV_URL> --model <MODEL_ID>`
- **Test**: `cargo test`

## Development Conventions
- **Error Handling**: Uses `anyhow` for ergonomic error propagation and context.
- **Asynchronous**: All network and IO operations are `async` using `tokio`.
- **Modularity**: Logic is strictly separated into `arxiv`, `pdf`, `gemini`, and `models`.
- **Conductor Workflow**: Project progress and plans are tracked in the `conductor/` directory following the track-based implementation pattern.
- **System Instructions**: The Gemini prompt is governed by a hardcoded `SYSTEM_INSTRUCTION` constant in `src/gemini.rs` to ensure consistent technical persona and output schema.

## Key Files
- `src/main.rs`: CLI orchestration and UI logic.
- `src/arxiv.rs`: arXiv specific URL and download logic.
- `src/pdf.rs`: Local PDF text extraction.
- `src/gemini.rs`: API client and prompt engineering.
- `src/models.rs`: Serde-compatible API request/response structures.
- `conductor/`: Implementation tracks and architectural records.
