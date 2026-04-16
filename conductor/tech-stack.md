# Tech Stack

## Core Language & Runtime
- **Rust (Edition 2024)**
- **Tokio**: Asynchronous runtime.

## Dependencies
- **clap (v4)**: Command-line argument parsing.
- **reqwest**: HTTP client for arXiv and Gemini API.
- **serde / serde_json**: Serialization for API payloads.
- **pdf-extract**: Local PDF text extraction.
- **indicatif**: Progress bars and spinners.
- **anyhow**: Error management.

## API
- **Gemini API**: Default model `gemini-1.5-flash` (configurable via CLI).
- **ArXiv**: Public PDF access.
