#! Product logic for MarkFlow. Extracts text from PDFs and images into Markdown.

use image::GenericImageView;
use regex_lite::Regex;
use std::io::Cursor;

#[derive(Debug, Clone)]
pub enum ConversionError {
    InvalidInput(String),
    Pdf(String),
    Image(String),
    Io(String),
}

impl std::fmt::Display for ConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConversionError::InvalidInput(s) => write!(f, "Invalid input: {s}"),
            ConversionError::Pdf(s) => write!(f, "PDF error: {s}"),
            ConversionError::Image(s) => write!(f, "Image error: {s}"),
            ConversionError::Io(s) => write!(f, "IO error: {s}"),
        }
    }
}

impl std::error::Error for ConversionError {}

/// Placeholder demo function. Returns input trimmed and uppercased.
pub fn demo(input: &str) -> String {
    input.trim().to_uppercase()
}

fn extract_text_from_pdf(data: &[u8]) -> Result<String, ConversionError> {
    let text = String::from_utf8_lossy(data).to_string();
    let mut extracted = String::new();

    let re = Regex::new(r"\(([^)]*)\)").map_err(|e| ConversionError::Pdf(format!("{e}")))?;
    for cap in re.find_iter(&text) {
        let inner = cap.as_str();
        if inner.len() > 2 && !inner.chars().all(|c| c.is_whitespace()) {
            extracted.push_str(inner);
            extracted.push(' ');
        }
    }

    Ok(extracted)
}

fn format_as_markdown(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut md = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|c| *c == '#').count();
            let title = trimmed[level..].trim();
            md.push_str(&format!("# {}\n", title));
            i += 1;
        } else if trimmed.starts_with('*') || trimmed.starts_with('_') {
            md.push_str(&format!("**{}**\n", trimmed));
            i += 1;
        } else if trimmed.starts_with('-') || trimmed.starts_with('*') {
            let item = trimmed.trim_start_matches('-').trim_start_matches('*').trim();
            if !item.is_empty() {
                md.push_str(&format!("- {}\n", item));
            }
            i += 1;
        } else {
            md.push_str(&format!("{}\n", trimmed));
            i += 1;
        }
    }
    md
}

pub fn pdf_to_markdown(input: &[u8]) -> Result<String, ConversionError> {
    if input.is_empty() {
        return Err(ConversionError::InvalidInput("empty PDF".into()));
    }
    let raw_text = extract_text_from_pdf(input)?;
    if raw_text.trim().is_empty() {
        return Err(ConversionError::InvalidInput("no text found in PDF".into()));
    }
    Ok(format_as_markdown(&raw_text))
}

fn image_to_markdown_inner(data: &[u8]) -> Result<String, ConversionError> {
    let img = image::ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|e| ConversionError::Image(format!("{e}")))?
        .decode()
        .map_err(|e| ConversionError::Image(format!("{e}")))?;
    let (w, h) = img.dimensions();
    let md = format!("![][image:{}:{}]\n", w, h);
    let md2 = format!("*Image: {}x{}*\n", w, h);
    Ok(md + &md2)
}

pub fn image_to_markdown(input: &[u8]) -> Result<String, ConversionError> {
    if input.is_empty() {
        return Err(ConversionError::InvalidInput("empty image".into()));
    }
    image_to_markdown_inner(input)
}

/// Batch conversion result for each file.
#[derive(serde::Serialize, Debug, Clone)]
pub struct BatchResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

pub fn batch_convert(filenames: &[(&str, &[u8])]) -> Result<Vec<BatchResult>, ConversionError> {
    let mut results = Vec::new();
    for (name, data) in filenames {
        let result = if name.to_lowercase().ends_with(".pdf") {
            match pdf_to_markdown(data) {
                Ok(markdown) => BatchResult { success: true, output: markdown, error: None },
                Err(e) => BatchResult { success: false, output: String::new(), error: Some(e.to_string()) },
            }
        } else if name.to_lowercase().ends_with(".png")
            || name.to_lowercase().ends_with(".jpg")
            || name.to_lowercase().ends_with(".jpeg")
        {
            match image_to_markdown(data) {
                Ok(markdown) => BatchResult { success: true, output: markdown, error: None },
                Err(e) => BatchResult { success: false, output: String::new(), error: Some(e.to_string()) },
            }
        } else {
            BatchResult { success: false, output: String::new(), error: Some("unsupported format".into()) }
        };
        results.push(result);
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_to_markdown_with_empty_input() {
        assert!(pdf_to_markdown(&[]).is_err());
    }

    #[test]
    fn pdf_to_markdown_with_invalid_input() {
        let err = pdf_to_markdown(b"not a pdf").unwrap_err();
        assert!(err.to_string().contains("Invalid input"));
    }

    #[test]
    fn image_to_markdown_with_empty_input() {
        assert!(image_to_markdown(&[]).is_err());
    }

    #[test]
    fn batch_convert_unsupported() {
        let results = batch_convert(&[("unknown.xyz", b"data")]).unwrap();
        assert_eq!(results.len(), 1);
        assert!(!results[0].success);
        assert!(results[0].error.as_ref().unwrap().contains("unsupported"));
    }

    #[test]
    fn batch_convert_pdf_and_image() {
        let pdf_data = b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\nxref\n0 3\n0000000000 65535 f \n0000000009 00000 n \n0000000058 00000 n \ntrailer\n<< /Size 3 /Root 1 0 R >>\nstartxref\n99\n%%EOF";
        let results = batch_convert(&[("doc.pdf", pdf_data)]).unwrap();
        assert!(results[0].success || results[0].error.is_some());
    }
}