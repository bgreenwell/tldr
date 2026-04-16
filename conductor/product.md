# Product Definition: tldr

`tldr` is a specialized CLI tool for researchers and engineers to get high-quality technical summaries of arXiv papers.

## Key Features
- **URL Transformation**: Automatically converts arXiv abstract URLs to PDF download links.
- **Local Parsing**: Downloads PDFs and extracts text locally to preserve privacy and minimize API costs.
- **AI Summarization**: Uses Gemini 2.0 Flash to generate structured, technical summaries (Problem, Innovation, Results, Critique).
- **Asynchronous Execution**: Leveraging Rust's `tokio` for efficient network and IO operations.
- **Visual Feedback**: Real-time progress indicators for downloads and inference.
