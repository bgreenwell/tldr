# Track 003: Gemini Integration

## Objective
Implement the Gemini API client to summarize the extracted text.

## Changes
- [ ] Define `SummaryRequest` and `SummaryResponse` in `src/models.rs` following the Gemini API schema.
- [ ] Implement `gemini::summarize` in `src/gemini.rs` using `reqwest`.
- [ ] Incorporate "System Instructions" for consistent, high-quality technical summaries.
- [ ] Handle the `GEMINI_API_KEY` from arguments or environment.

## Verification
- `cargo check` passes.
- Manual test with a sample text (if API key is available).
