//! Office and PDF conversions run on the worker.
//!
//! - Office documents and spreadsheets/presentations go through LibreOffice in
//!   headless mode (`soffice`). Each job gets its own profile directory so
//!   concurrent jobs don't block each other.
//! - PDF input goes through poppler (`pdftoppm` for images, `pdftotext` for text).

use anyhow::{bail, Context, Result};
use std::{path::Path, time::Duration};
use tokio::process::Command;

/// Hard limit on one conversion, so a stuck office process can't hang the worker.
pub const JOB_TIMEOUT: Duration = Duration::from_secs(180);

/// Inputs LibreOffice can read.
pub const OFFICE_INPUTS: &[&str] = &[
    "doc", "docx", "odt", "rtf", "txt", "html", "htm", "md", "csv", "xls", "xlsx", "ods", "ppt",
    "pptx", "odp", "key", "pages", "numbers", "vsd", "vsdx", "odg",
];

/// Outputs LibreOffice can write, mapped to the filter name it accepts.
pub const OFFICE_OUTPUTS: &[&str] = &[
    "pdf", "docx", "doc", "odt", "rtf", "txt", "html", "xlsx", "xls", "ods", "csv", "pptx", "ppt", "odp",
];

/// Output formats for PDF input.
pub const PDF_OUTPUTS: &[&str] = &["png", "jpg", "txt"];

/// Which engine handles an input/output pair.
#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    Office,
    PdfToImage,
    PdfToText,
}

/// Decide the engine for an input extension and output extension.
pub fn route(input_ext: &str, output_ext: &str) -> Result<Route> {
    let input = input_ext.to_ascii_lowercase();
    let output = output_ext.to_ascii_lowercase();
    if input == "pdf" {
        return match output.as_str() {
            "png" | "jpg" => Ok(Route::PdfToImage),
            "txt" => Ok(Route::PdfToText),
            // LibreOffice imports PDF (through Draw) and writes the office formats.
            "docx" | "doc" | "odt" | "rtf" | "html" | "odp" | "pptx" | "ppt" => Ok(Route::Office),
            _ => bail!("PDF input can only be converted to {}", PDF_OUTPUTS.join(", ")),
        };
    }
    if OFFICE_INPUTS.contains(&input.as_str()) && OFFICE_OUTPUTS.contains(&output.as_str()) {
        return Ok(Route::Office);
    }
    bail!("no converter for {input} to {output}")
}

fn is_pdf(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

/// Convert `input` to `output_ext` inside `workdir`. Returns the output path.
pub async fn convert(input: &Path, output_ext: &str, workdir: &Path) -> Result<std::path::PathBuf> {
    let input_ext = input
        .extension()
        .and_then(|e| e.to_str())
        .context("input file has no extension")?;
    match route(input_ext, output_ext)? {
        Route::Office => office(input, output_ext, workdir).await,
        Route::PdfToImage => pdf_to_image(input, output_ext, workdir).await,
        Route::PdfToText => pdf_to_text(input, workdir).await,
    }
}

async fn office(input: &Path, output_ext: &str, workdir: &Path) -> Result<std::path::PathBuf> {
    let soffice = soffice_path();
    let profile = workdir.join("lo-profile");
    let profile_url = format!("file:///{}", profile.to_string_lossy().replace('\\', "/"));
    let mut cmd = Command::new(&soffice);
    cmd.arg("--headless")
        .arg("--norestore")
        .arg(format!("-env:UserInstallation={profile_url}"));
    // A PDF has to be imported with the right LibreOffice module: Writer for Word
    // and text formats, Impress for presentations. Other targets are rejected earlier.
    if is_pdf(input) {
        let filter = match output_ext {
            "odp" | "pptx" | "ppt" => "impress_pdf_import",
            _ => "writer_pdf_import",
        };
        cmd.arg(format!("--infilter={filter}"));
    }
    let mut child = cmd
        .args(["--convert-to", output_ext, "--outdir"])
        .arg(workdir)
        .arg(input)
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("could not start LibreOffice at {}", soffice))?;

    let status = match tokio::time::timeout(JOB_TIMEOUT, child.wait()).await {
        Ok(status) => status?,
        Err(_) => {
            let _ = child.kill().await;
            bail!("LibreOffice timed out after {}s", JOB_TIMEOUT.as_secs());
        }
    };
    if !status.success() {
        bail!("LibreOffice exited with {status}");
    }

    let stem = input.file_stem().context("input has no name")?;
    let produced = workdir.join(format!("{}.{}", stem.to_string_lossy(), output_ext));
    if !produced.exists() {
        bail!("LibreOffice did not produce {}", produced.display());
    }
    Ok(produced)
}

async fn pdf_to_image(input: &Path, output_ext: &str, workdir: &Path) -> Result<std::path::PathBuf> {
    // First page only, for a single output file. Multi-page output is not supported yet.
    let prefix = workdir.join("page");
    let mut cmd = Command::new("pdftoppm");
    // 300 DPI, PNG by default: no lossy step. JPG is only written when asked for.
    cmd.args(["-r", "300", "-f", "1", "-l", "1"]);
    cmd.arg(if output_ext == "jpg" { "-jpeg" } else { "-png" });
    cmd.arg("-singlefile").arg(input).arg(&prefix);
    run_with_timeout(cmd, "pdftoppm").await?;
    let produced = workdir.join(format!("page.{output_ext}"));
    if !produced.exists() {
        bail!("pdftoppm did not produce an image");
    }
    Ok(produced)
}

async fn pdf_to_text(input: &Path, workdir: &Path) -> Result<std::path::PathBuf> {
    let out = workdir.join("text.txt");
    let mut cmd = Command::new("pdftotext");
    cmd.arg(input).arg(&out);
    run_with_timeout(cmd, "pdftotext").await?;
    Ok(out)
}

async fn run_with_timeout(mut cmd: Command, name: &str) -> Result<()> {
    cmd.kill_on_drop(true);
    let mut child = cmd.spawn().with_context(|| format!("could not start {name}"))?;
    match tokio::time::timeout(JOB_TIMEOUT, child.wait()).await {
        Ok(status) => {
            if !status?.success() {
                bail!("{name} failed");
            }
            Ok(())
        }
        Err(_) => {
            let _ = child.kill().await;
            bail!("{name} timed out after {}s", JOB_TIMEOUT.as_secs());
        }
    }
}

/// LibreOffice's command. Set `SOFFICE` to override, otherwise the default install path is used.
fn soffice_path() -> String {
    std::env::var("SOFFICE").unwrap_or_else(|_| {
        "C:/Program Files/LibreOffice/program/soffice.exe".to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_office_to_office() {
        assert_eq!(route("docx", "pdf").unwrap(), Route::Office);
        assert_eq!(route("XLSX", "csv").unwrap(), Route::Office);
        assert_eq!(route("pptx", "pdf").unwrap(), Route::Office);
    }

    #[test]
    fn routes_pdf_inputs() {
        assert_eq!(route("pdf", "png").unwrap(), Route::PdfToImage);
        assert_eq!(route("pdf", "txt").unwrap(), Route::PdfToText);
        assert_eq!(route("pdf", "docx").unwrap(), Route::Office);
        assert!(route("pdf", "xlsx").is_err());
        assert!(route("pdf", "mp4").is_err());
    }

    #[test]
    fn rejects_unknown_pairs() {
        assert!(route("exe", "pdf").is_err());
        assert!(route("docx", "mp4").is_err());
    }
}
