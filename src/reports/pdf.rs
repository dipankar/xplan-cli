//! PDF generation using genpdf
//!
//! This module provides a simple PDF generation wrapper that creates
//! professional-looking reports. Falls back to text output when fonts
//! are not available.

use anyhow::Result;
use std::path::Path;

/// PDF generator wrapper
pub struct PdfGenerator {
    lines: Vec<PdfLine>,
}

enum PdfLine {
    Title(String),
    Subtitle(String),
    Section(String),
    Paragraph(String),
    Field(String, String),
    Break,
}

impl PdfGenerator {
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }

    /// Add a title to the document
    pub fn add_title(&mut self, title: &str) {
        self.lines.push(PdfLine::Title(title.to_string()));
    }

    /// Add a subtitle
    pub fn add_subtitle(&mut self, subtitle: &str) {
        self.lines.push(PdfLine::Subtitle(subtitle.to_string()));
    }

    /// Add a section heading
    pub fn add_section(&mut self, name: &str) {
        self.lines.push(PdfLine::Section(name.to_string()));
    }

    /// Add a paragraph of text
    pub fn add_paragraph(&mut self, text: &str) {
        self.lines.push(PdfLine::Paragraph(text.to_string()));
    }

    /// Add a key-value pair
    pub fn add_field(&mut self, label: &str, value: &str) {
        self.lines
            .push(PdfLine::Field(label.to_string(), value.to_string()));
    }

    /// Add a line break
    pub fn add_break(&mut self) {
        self.lines.push(PdfLine::Break);
    }

    /// Save the document to a file
    pub fn save(self, path: &Path) -> Result<()> {
        // Try to generate PDF using genpdf
        match self.try_save_pdf(path) {
            Ok(()) => Ok(()),
            Err(_) => {
                // Fall back to text output
                self.save_as_text(path)
            }
        }
    }

    fn try_save_pdf(&self, path: &Path) -> Result<()> {
        use genpdf::elements::{Break, Paragraph};
        use genpdf::fonts;
        use genpdf::style::Style;
        use genpdf::{Document, Element, SimplePageDecorator};

        // Try to find Liberation Sans on the system
        let font_paths = [
            "/usr/share/fonts/truetype/liberation",
            "/usr/share/fonts/liberation-sans",
            "/usr/share/fonts/liberation",
            "/usr/share/fonts/TTF",
        ];

        let mut font_family = None;

        for font_path in &font_paths {
            if let Ok(ff) = fonts::from_files(font_path, "LiberationSans", None) {
                font_family = Some(ff);
                break;
            }
        }

        let font_family = font_family.ok_or_else(|| anyhow::anyhow!("No fonts found"))?;

        let mut doc = Document::new(font_family);
        doc.set_title("Xplan Report");
        doc.set_minimal_conformance();

        let decorator = SimplePageDecorator::new();
        doc.set_page_decorator(decorator);

        // Render all lines
        for line in &self.lines {
            match line {
                PdfLine::Title(text) => {
                    let style = Style::new().bold().with_font_size(18);
                    doc.push(Paragraph::new(text.as_str()).styled(style));
                    doc.push(Break::new(1.0));
                }
                PdfLine::Subtitle(text) => {
                    let style = Style::new().with_font_size(12);
                    doc.push(Paragraph::new(text.as_str()).styled(style));
                    doc.push(Break::new(0.5));
                }
                PdfLine::Section(text) => {
                    let style = Style::new().bold().with_font_size(14);
                    doc.push(Break::new(1.0));
                    doc.push(Paragraph::new(text.as_str()).styled(style));
                    doc.push(Break::new(0.5));
                }
                PdfLine::Paragraph(text) => {
                    doc.push(Paragraph::new(text.as_str()));
                    doc.push(Break::new(0.3));
                }
                PdfLine::Field(label, value) => {
                    let formatted = format!("{}: {}", label, value);
                    doc.push(Paragraph::new(formatted));
                }
                PdfLine::Break => {
                    doc.push(Break::new(1.0));
                }
            }
        }

        doc.render_to_file(path)?;
        Ok(())
    }

    /// Save as plain text when PDF fonts are not available
    fn save_as_text(&self, path: &Path) -> Result<()> {
        use std::io::Write;

        let text_path = path.with_extension("txt");
        let mut file = std::fs::File::create(&text_path)?;

        for line in &self.lines {
            match line {
                PdfLine::Title(text) => {
                    writeln!(file, "\n{}", "=".repeat(60))?;
                    writeln!(file, "{}", text.to_uppercase())?;
                    writeln!(file, "{}\n", "=".repeat(60))?;
                }
                PdfLine::Subtitle(text) => {
                    writeln!(file, "{}", text)?;
                }
                PdfLine::Section(text) => {
                    writeln!(file, "\n{}", "-".repeat(40))?;
                    writeln!(file, "{}", text)?;
                    writeln!(file, "{}", "-".repeat(40))?;
                }
                PdfLine::Paragraph(text) => {
                    writeln!(file, "{}", text)?;
                }
                PdfLine::Field(label, value) => {
                    writeln!(file, "{}: {}", label, value)?;
                }
                PdfLine::Break => {
                    writeln!(file)?;
                }
            }
        }

        if path.extension().map(|e| e == "pdf").unwrap_or(false) {
            println!(
                "Note: PDF fonts not available. Report saved as: {}",
                text_path.display()
            );
        }

        Ok(())
    }
}

impl Default for PdfGenerator {
    fn default() -> Self {
        Self::new()
    }
}
