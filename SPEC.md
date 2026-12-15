# MarkFlow — product spec

> Offline PDF to Markdown conversion

A portable document converter that transforms PDFs and images into clean Markdown format. Works entirely offline with no server requirements or installation needed.

## MVP features
1. **PDF to Markdown** — Extracts text and structural elements from PDF files and outputs corresponding Markdown text.
   - Acceptance: User selects a PDF file and receives a Markdown file preserving headings, bold, italics, and lists.
2. **Image to Markdown** — Uses embedded OCR to extract text from image files and converts to Markdown format.
   - Acceptance: User selects a PNG or JPG file and gets Markdown output with extracted text content.
3. **Batch Conversion** — Processes multiple files sequentially converting each to Markdown format one at a time.
   - Acceptance: User selects multiple files and each is converted to Markdown in sequence without server involvement.

## Core API (suggested)
- {"purpose":"Convert PDF bytes to Markdown string output","signature":"fn pdf_to_markdown(input: &[u8]) -> Result<String, ConversionError>"}
- {"purpose":"Convert image bytes to Markdown string output using OCR","signature":"fn image_to_markdown(input: &[u8]) -> Result<String, ConversionError>"}

## Screens
- 

## Non-goals
- No server backend
- No user accounts
- No telemetry
- No paid APIs

## AI (BYOK)
needs_ai: false
- 

## Performance targets
Convert a single-page PDF in under 2 seconds on modern hardware; batch mode processes 5 files within 10 seconds
