Building a tool like `tldr` in Rust is an excellent way to leverage the language's safety and performance for network-heavy tasks. Since you are an expert in Rust and already have your environment set up, we can focus on a professional-grade architecture that handles the asynchronous nature of PDF retrieval and LLM inference.

### Recommended Crate Stack

To keep the binary lean but capable, I recommend the following:

* **`clap` (v4):** For robust command-line argument parsing.
* **`reqwest`:** To handle both the arXiv PDF download and the Gemini API POST requests. Make sure to enable the `json` and `rustls-tls` features.
* **`tokio`:** The standard asynchronous runtime.
* **`serde` & `serde_json`:** For structuring the Gemini API payloads and responses.
* **`indicatif`:** To provide a visual spinner while the LLM processes the paper, as PDF inference can take several seconds.
* **`anyhow`:** For ergonomic error handling across the different failure points (network, IO, API).

---

### High-Level Architecture



The workflow should follow a clean pipeline:

1.  **URL Parsing:** Convert standard arXiv abstract URLs (`/abs/`) into direct PDF download links (`/pdf/`).
2.  **PDF Retrieval:** Stream the PDF into memory (as `Bytes`) to avoid unnecessary disk I/O.
3.  **Gemini Multi-modal Request:** Gemini 3 Flash supports direct PDF input. Instead of extracting text locally (which is often brittle with two-column LaTeX layouts), you can send the PDF bytes directly as a `blob` in the prompt.
4.  **Structured Output:** Use a system instruction to ensure the summary follows a consistent format (e.g., Problem, Methodology, Key Findings, Significance).

---

### Implementation Strategy

#### 1. ArXiv Link Transformation
Users will likely paste `https://arxiv.org/abs/2403.12345`. You’ll need a utility to transform this into `https://arxiv.org/pdf/2403.12345.pdf`. Using a simple `Regex` or basic string manipulation is sufficient here.

#### 2. The Gemini API Payload
Since you’re building this "from scratch," you can use `reqwest` to hit the Gemini API directly. The `GenerateContent` endpoint expects a structure similar to this:

```rust
// A simplified view of the payload structure
let payload = json!({
    "contents": [{
        "parts": [
            { "text": "Provide a technical summary of this paper for a Data Science Director. Focus on the mathematical contributions and practical applications." },
            {
                "inline_data": {
                    "mime_type": "application/pdf",
                    "data": base64_pdf_data
                }
            }
        ]
    }],
    "generationConfig": {
        "temperature": 0.1, // Low temperature for consistency
        "response_mime_type": "text/plain"
    }
});
```

#### 3. Prompt Engineering for Consistency
To get that "consistent summary" you mentioned, I suggest using a **System Instruction**. This sets the persona and the output schema before the user prompt even enters the mix.

> **System Instruction:** "You are a technical research assistant. Summarize arXiv papers for a highly technical audience (PhD level). Use the following headers: **The Core Problem**, **Key Mathematical/Algorithmic Innovation**, **Empirical Results**, and **Critique/Limitations**."

---

### Project Structure Ideas

* `src/main.rs`: Entry point and CLI setup using `clap`.
* `src/arxiv.rs`: Logic for URL validation and PDF downloading.
* `src/gemini.rs`: Client logic to wrap the API call and handle the `GEMINI_API_KEY` from the environment.
* `src/models.rs`: `serde` structs for the request/response JSON.

### Future Expansion: TUI
Given your interest in **Ratatui**, a natural "v2" for this tool would be a TUI where the left pane lists the sections of the paper and the right pane displays the generated summary. You could even use a library like `termimad` to render the Markdown response from Gemini beautifully in the terminal.

Since you're managing this as a "Rustistian" project, would you prefer to handle the PDF by sending the raw bytes directly to Gemini, or would you rather extract the text locally first to minimize the API payload size? (Prefer the latter.)
