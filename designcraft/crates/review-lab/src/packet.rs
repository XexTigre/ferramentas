//! Evidence capture using installed Poppler, with bounded pages, pixels, file sizes and timeouts.
use crate::digest;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub id: String,
    pub file: String,
    pub sha256: String,
    pub width: u32,
    pub height: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packet {
    pub version: u32,
    pub pdf: String,
    pub pdf_sha256: String,
    pub text_sha256: String,
    pub bytes: u64,
    pub geometry: Vec<[f64; 2]>,
    pub views: Vec<View>,
    pub capture_millis: u64,
}
impl Packet {
    pub fn visual_signature(&self) -> String {
        let mut entries: Vec<_> = self.views.iter().map(|v| format!("{}:{}", v.id, v.sha256)).collect();
        entries.sort();
        digest(entries.join("\n").as_bytes())
    }
    pub fn citations(&self) -> Vec<String> {
        self.views.iter().map(|v| format!("{}:{}", self.pdf_sha256, v.id)).collect()
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 || self.geometry.is_empty() || self.geometry.len() > 8 || self.bytes == 0 || self.bytes > 32 * 1024 * 1024 {
            return Err("unsupported packet size/version".into());
        }
        if [&self.pdf_sha256, &self.text_sha256].iter().any(|h| h.len() != 64 || !h.bytes().all(|c| c.is_ascii_hexdigit())) {
            return Err("invalid packet digest".into());
        }
        if self.geometry.iter().flatten().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err("invalid geometry".into());
        }
        let mut expected = std::collections::BTreeSet::new();
        for p in 1..=self.geometry.len() {
            expected.insert(format!("p{p}-macro"));
            for tile in 1..=4 {
                expected.insert(format!("p{p}-micro-{tile}"));
            }
        }
        let actual: std::collections::BTreeSet<_> = self.views.iter().map(|v| v.id.clone()).collect();
        if actual != expected
            || actual.len() != self.views.len()
            || self.views.iter().any(|v| {
                v.sha256.len() != 64
                    || !v.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                    || v.width == 0
                    || v.height == 0
                    || u64::from(v.width) * u64::from(v.height) > 4_000_000
            })
        {
            return Err("incomplete or invalid macro/micro evidence".into());
        }
        Ok(())
    }
    /// Detect accidental changes to the packet's PDF and view files. This is not an attestation
    /// against an operator capable of replacing both the files and their manifest.
    pub fn verify_files(&self, root: &Path) -> Result<(), String> {
        self.validate()?;
        let pdf = read_bounded(Path::new(&self.pdf), 32 * 1024 * 1024)?;
        if digest(&pdf) != self.pdf_sha256 || pdf.len() as u64 != self.bytes {
            return Err("PDF changed after capture".into());
        }
        let root = root.canonicalize().map_err(|e| e.to_string())?;
        for v in &self.views {
            let path = root.join(&v.file).canonicalize().map_err(|e| e.to_string())?;
            if !path.starts_with(&root) {
                return Err("view escapes evidence directory".into());
            }
            if digest(&read_bounded(&path, 32 * 1024 * 1024)?) != v.sha256 {
                return Err("view changed after capture".into());
            }
        }
        Ok(())
    }
}

pub fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let f = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut b = Vec::new();
    f.take(max.checked_add(1).ok_or("invalid read limit")?).read_to_end(&mut b).map_err(|e| e.to_string())?;
    if b.len() as u64 > max {
        return Err("input too large".into());
    }
    Ok(b)
}

fn run(cmd: &mut Command, stdout: &Path, stderr: &Path) -> Result<(), String> {
    cmd.current_dir(stdout.parent().unwrap_or(Path::new(".")))
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(fs::File::create(stdout).map_err(|e| e.to_string())?)
        .stderr(fs::File::create(stderr).map_err(|e| e.to_string())?);
    let mut child = cmd.spawn().map_err(|e| format!("could not start evidence tool: {e}"))?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if status.success() {
                return Ok(());
            }
            return Err(format!("evidence tool failed with {status}; inspect {}", stderr.display()));
        }
        if start.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("evidence tool exceeded 30 second deadline".into());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn save_view(root: &Path, id: String, img: &image::RgbaImage) -> Result<View, String> {
    let file = format!("{id}.png");
    let path = root.join(&file);
    img.save(&path).map_err(|e| e.to_string())?;
    Ok(View { id, file, sha256: digest(&read_bounded(&path, 32 * 1024 * 1024)?), width: img.width(), height: img.height() })
}

fn read_poppler_text(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_bounded(path, max_bytes)?;
    // pdfinfo uses the Windows ANSI code page for localized metadata on Windows. Metadata is
    // diagnostic here; numeric page geometry is ASCII, so preserve the capture instead of
    // failing the entire review packet on a localized timestamp or title.
    let text = String::from_utf8_lossy(&bytes).into_owned();
    fs::write(path, text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(text)
}

fn parse_page_count(info: &str) -> Result<usize, String> {
    info.lines()
        .find_map(|line| line.strip_prefix("Pages:"))
        .and_then(|value| value.trim().parse::<usize>().ok())
        .ok_or_else(|| "could not read page count".into())
}

/// Produces one overview and four non-overlapping 2x2 crops per page, every page every round.
/// Micro views use a 1920px-long-edge page render, not a guarantee of all possible micro defects.
pub fn prepare(pdf: &Path, out: &Path) -> Result<Packet, String> {
    let start = Instant::now();
    let pdf = pdf.canonicalize().map_err(|e| e.to_string())?;
    let bytes = read_bounded(&pdf, 32 * 1024 * 1024)?;
    if !bytes.starts_with(b"%PDF-") {
        return Err("not a PDF".into());
    }
    fs::create_dir(out).map_err(|e| format!("use a new evidence directory: {e}"))?;
    let capture_root = out.canonicalize().map_err(|e| e.to_string())?;
    let out = capture_root.as_path();
    let result = (|| {
        let mut info = Command::new("pdfinfo");
        info.arg("-isodates").arg(&pdf);
        run(&mut info, &out.join("pdfinfo.txt"), &out.join("pdfinfo.stderr"))?;
        let info = read_poppler_text(&out.join("pdfinfo.txt"), 1024 * 1024)?;
        let pages = parse_page_count(&info)?;
        if !(1..=8).contains(&pages) {
            return Err("closed-test MVP supports 1..8 pages; no silently skipped pages".into());
        }
        let mut boxes = Command::new("pdfinfo");
        boxes.args(["-isodates", "-box", "-f", "1", "-l", &pages.to_string()]).arg(&pdf);
        run(&mut boxes, &out.join("geometry.txt"), &out.join("geometry.stderr"))?;
        let data = read_poppler_text(&out.join("geometry.txt"), 1024 * 1024)?;
        let mut geometry = vec![];
        for line in data.lines().filter(|l| l.starts_with("Page") && l.contains("size:")) {
            let Some((_, tail)) = line.split_once("size:") else { continue };
            let words: Vec<_> = tail.split_whitespace().collect();
            let w = words.first().and_then(|s| s.parse::<f64>().ok()).ok_or("invalid page width")?;
            let h = words.get(2).and_then(|s| s.parse::<f64>().ok()).ok_or("invalid page height")?;
            geometry.push([w, h]);
        }
        if geometry.len() != pages {
            return Err("incomplete page geometry".into());
        }
        let mut text = Command::new("pdftotext");
        text.args(["-raw", "-enc", "UTF-8"]).arg(&pdf).arg(out.join("text.txt"));
        run(&mut text, &out.join("text.stdout"), &out.join("text.stderr"))?;
        let text = String::from_utf8(read_bounded(&out.join("text.txt"), 4 * 1024 * 1024)?).map_err(|e| e.to_string())?;
        let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if normalized.trim().is_empty() {
            return Err("image-only or empty PDF unsupported: OCR is not silently assumed".into());
        }
        let mut views = vec![];
        for p in 1..=pages {
            let prefix = out.join(format!("render-{p}"));
            let n = p.to_string();
            let mut render = Command::new("pdftoppm");
            render.args(["-f", &n, "-l", &n, "-singlefile", "-scale-to", "1920", "-png"]).arg(&pdf).arg(&prefix);
            run(&mut render, &out.join("render.stdout"), &out.join("render.stderr"))?;
            let path = prefix.with_extension("png");
            let mut reader = image::ImageReader::open(&path).map_err(|e| e.to_string())?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(1920);
            limits.max_image_height = Some(1920);
            limits.max_alloc = Some(32 * 1024 * 1024);
            reader.limits(limits);
            let image = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
            if image.width() < 2 || image.height() < 2 {
                return Err("render too small".into());
            }
            let macro_image = image::imageops::thumbnail(&image, 480, 480);
            views.push(save_view(out, format!("p{p}-macro"), &macro_image)?);
            let mut tile = 0;
            for row in 0..2 {
                for col in 0..2 {
                    tile += 1;
                    let x = col * image.width() / 2;
                    let y = row * image.height() / 2;
                    let w = (col + 1) * image.width() / 2 - x;
                    let h = (row + 1) * image.height() / 2 - y;
                    let crop = image::imageops::crop_imm(&image, x, y, w, h).to_image();
                    views.push(save_view(out, format!("p{p}-micro-{tile}"), &crop)?);
                }
            }
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        let packet = Packet {
            version: 1,
            pdf: pdf.to_string_lossy().into_owned(),
            pdf_sha256: digest(&bytes),
            text_sha256: digest(normalized.as_bytes()),
            bytes: bytes.len() as u64,
            geometry,
            views,
            capture_millis: start.elapsed().as_millis().try_into().map_err(|_| "duration overflow")?,
        };
        packet.validate()?;
        let json = serde_json::to_vec_pretty(&packet).map_err(|e| e.to_string())?;
        fs::write(out.join("packet.json"), json).map_err(|e| e.to_string())?;
        Ok(packet)
    })();
    // Failed captures remain inspectable and cannot masquerade as complete packets.
    if let Err(e) = &result {
        let _ = fs::write(out.join("FAILED.txt"), e);
    }
    result
}

pub fn load(path: &Path) -> Result<Packet, String> {
    let packet: Packet = serde_json::from_slice(&read_bounded(path, 4 * 1024 * 1024)?).map_err(|e| e.to_string())?;
    packet.verify_files(path.parent().unwrap_or(Path::new(".")))?;
    Ok(packet)
}

pub fn absolute(base: &Path, path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() { p.to_path_buf() } else { base.join(p) }
}

#[cfg(test)]
mod localized_poppler_tests {
    use super::parse_page_count;

    #[test]
    fn localized_pdfinfo_metadata_does_not_block_ascii_page_count() {
        let windows_ansi_output = b"Pages: 8\nCreationDate: Hora Padr\xe3o de Buenos Aires\n";
        let decoded = String::from_utf8_lossy(windows_ansi_output);
        assert_eq!(parse_page_count(&decoded), Ok(8));
        assert!(decoded.contains("Pages: 8"));
    }
}
