# Track 002: ArXiv & PDF Logic

## Objective
Implement the logic to fetch arXiv PDFs and extract their text content.

## Changes
- [ ] Implement `arxiv::transform_url` to convert `abs` links to `pdf` links.
- [ ] Implement `arxiv::download_pdf` using `reqwest` to stream bytes into memory.
- [ ] Implement `pdf::extract_text` using `pdf-extract`.
- [ ] Add basic unit tests for URL transformation and text extraction (with a mock PDF if possible).

## Verification
- Unit tests for `transform_url` pass.
- Manual test with a real arXiv URL (if internet access allows) or a mock fetch.
