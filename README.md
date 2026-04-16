# tldr

`tldr` is a high-performance Rust CLI tool that generates technical, PhD-level summaries of arXiv papers using the Gemini API. 

It handles the full pipeline: transforming arXiv abstract URLs, downloading PDFs, and performing multi-modal inference (direct PDF upload) or local text extraction to deliver structured insights directly to your terminal.

## Features

- **🚀 Smart URL Handling**: Paste a standard arXiv abstract link, and `tldr` automatically finds the PDF.
- **🧠 Technical Summaries**: Uses Gemini 1.5/2.0 to extract core problems, mathematical innovations, empirical results, and limitations.
- **📤 Direct PDF Upload**: Sends the raw PDF to Gemini for superior layout preservation and analysis.
- **🦀 Built with Rust**: Blazing fast, asynchronous execution with `tokio` and `reqwest`.
- **✨ Polished UI**: Real-time progress indicators for every step of the process.

## Installation

### From Source

Ensure you have [Rust and Cargo](https://rustup.rs/) installed.

```bash
git clone https://github.com/your-username/tldr.git
cd tldr
cargo install --path .
```

## Configuration

You need a Gemini API key. You can get one for free at [Google AI Studio](https://aistudio.google.com/).

Set the key as an environment variable in your shell profile (`.zshrc`, `.bashrc`, etc.):

```bash
export GEMINI_API_KEY="your_api_key_here"
```

## Usage

### Basic Summary (Recommended)
Use the `--direct` flag to upload the PDF directly to Gemini. This is the most accurate method for technical papers.

```bash
tldr https://arxiv.org/abs/2403.12345 --direct
```

### Local Extraction
If you prefer to extract text locally before sending it to the API:

```bash
tldr https://arxiv.org/abs/2403.12345
```

### Options

| Flag | Description | Default |
| --- | --- | --- |
| `-d, --direct` | Upload PDF directly to Gemini (better layout preservation) | `false` |
| `-m, --model` | Specify the Gemini model to use | `gemini-1.5-flash-latest` |
| `-h, --help` | Print help information | - |

## Development

### Running Tests
```bash
cargo test
```

### Build for Release
```bash
cargo build --release
```

## License

MIT (or your preferred license)
