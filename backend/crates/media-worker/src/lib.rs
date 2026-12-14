use image::{DynamicImage, ImageFormat, RgbaImage};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;
use sha2::{Digest, Sha256};
use std::io::Cursor;
use thiserror::Error;

pub const MAX_UPLOAD_BYTES: usize = 25 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectedFormat {
    Svg,
    Png,
    Jpeg,
    Pdf,
    Dxf,
}

#[derive(Debug, Clone)]
pub struct SanitizedPreview {
    pub webp_bytes: Vec<u8>,
    pub width_px: u32,
    pub height_px: u32,
    pub sha256_hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DxfBounds {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MediaError {
    #[error("file kosong")]
    EmptyFile,
    #[error("ukuran file melebihi batas maksimum 25 MB")]
    FileTooLarge,
    #[error("format file tidak didukung atau magic bytes tidak valid")]
    UnsupportedFormat,
    #[error("gagal mem-parsing SVG: {0}")]
    InvalidSvg(String),
    #[error("dimensi kanvas tidak valid")]
    InvalidDimensions,
    #[error("gagal memproses gambar: {0}")]
    ImageProcessing(String),
    #[error("gagal membaca file DXF: {0}")]
    InvalidDxf(String),
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Validasi ukuran & inspeksi magic bytes sebelum memproses isi file desain.
pub fn detect_format(bytes: &[u8]) -> Result<DetectedFormat, MediaError> {
    if bytes.is_empty() {
        return Err(MediaError::EmptyFile);
    }
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(MediaError::FileTooLarge);
    }

    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok(DetectedFormat::Png);
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(DetectedFormat::Jpeg);
    }
    if bytes.starts_with(b"%PDF-") {
        return Ok(DetectedFormat::Pdf);
    }

    let head_len = bytes.len().min(2048);
    if let Ok(head) = std::str::from_utf8(&bytes[..head_len]) {
        let lower = head
            .trim_start_matches('\u{feff}')
            .trim_start()
            .to_ascii_lowercase();
        if lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg")) {
            return Ok(DetectedFormat::Svg);
        }
        if head.contains("SECTION") && (head.contains("HEADER") || head.contains("ENTITIES")) {
            return Ok(DetectedFormat::Dxf);
        }
    }

    Err(MediaError::UnsupportedFormat)
}

/// Sanitasi SVG via `usvg` (strip script/event handler/external ref) & render ulang ke WebP bersih.
pub fn sanitize_and_render_svg(
    bytes: &[u8],
    max_edge_px: u32,
) -> Result<SanitizedPreview, MediaError> {
    if detect_format(bytes)? != DetectedFormat::Svg {
        return Err(MediaError::UnsupportedFormat);
    }

    let opts = usvg::Options::default();
    let tree =
        usvg::Tree::from_data(bytes, &opts).map_err(|e| MediaError::InvalidSvg(e.to_string()))?;

    let svg_size = tree.size();
    let orig_w = svg_size.width();
    let orig_h = svg_size.height();
    if orig_w <= 0.0 || orig_h <= 0.0 || max_edge_px == 0 {
        return Err(MediaError::InvalidDimensions);
    }

    let max_orig = orig_w.max(orig_h);
    let scale = (max_edge_px as f32) / max_orig;
    let target_w = ((orig_w * scale).round() as u32).max(1);
    let target_h = ((orig_h * scale).round() as u32).max(1);

    let mut pixmap = Pixmap::new(target_w, target_h).ok_or(MediaError::InvalidDimensions)?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    let rgba = RgbaImage::from_raw(target_w, target_h, pixmap.take())
        .ok_or(MediaError::InvalidDimensions)?;
    let mut webp_bytes = Vec::new();
    DynamicImage::ImageRgba8(rgba)
        .write_to(&mut Cursor::new(&mut webp_bytes), ImageFormat::WebP)
        .map_err(|e| MediaError::ImageProcessing(e.to_string()))?;

    Ok(SanitizedPreview {
        webp_bytes,
        width_px: target_w,
        height_px: target_h,
        sha256_hash: sha256_hex(bytes),
    })
}

/// Membuat thumbnail WebP aman untuk upload raster PNG/JPEG.
pub fn inspect_raster_image(
    bytes: &[u8],
    max_edge_px: u32,
) -> Result<SanitizedPreview, MediaError> {
    let fmt = detect_format(bytes)?;
    if fmt != DetectedFormat::Png && fmt != DetectedFormat::Jpeg {
        return Err(MediaError::UnsupportedFormat);
    }
    if max_edge_px == 0 {
        return Err(MediaError::InvalidDimensions);
    }

    let img =
        image::load_from_memory(bytes).map_err(|e| MediaError::ImageProcessing(e.to_string()))?;
    let thumb = img.thumbnail(max_edge_px, max_edge_px);
    let width_px = thumb.width();
    let height_px = thumb.height();

    let mut webp_bytes = Vec::new();
    thumb
        .write_to(&mut Cursor::new(&mut webp_bytes), ImageFormat::WebP)
        .map_err(|e| MediaError::ImageProcessing(e.to_string()))?;

    Ok(SanitizedPreview {
        webp_bytes,
        width_px,
        height_px,
        sha256_hash: sha256_hex(bytes),
    })
}

/// Membaca bounding box ekstensi file DXF untuk validasi terhadap area grafir template.
pub fn inspect_dxf_bounds(bytes: &[u8]) -> Result<DxfBounds, MediaError> {
    if detect_format(bytes)? != DetectedFormat::Dxf {
        return Err(MediaError::UnsupportedFormat);
    }

    let drawing = dxf::Drawing::load(&mut Cursor::new(bytes))
        .map_err(|e| MediaError::InvalidDxf(e.to_string()))?;

    let min = &drawing.header.minimum_drawing_extents;
    let max = &drawing.header.maximum_drawing_extents;
    let width_mm = (max.x - min.x).abs();
    let height_mm = (max.y - min.y).abs();

    Ok(DxfBounds {
        width_mm,
        height_mm,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_xss_svg_into_clean_webp() {
        let malicious_svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="80" onload="alert('xss')">
            <script>alert('xss')</script>
            <rect x="10" y="10" width="100" height="60" fill="#111111" />
        </svg>"##;

        let out = sanitize_and_render_svg(malicious_svg, 240).unwrap();
        assert_eq!(out.width_px, 240);
        assert_eq!(out.height_px, 160);
        assert!(out.webp_bytes.starts_with(b"RIFF"));
        assert_eq!(&out.webp_bytes[8..12], b"WEBP");
        assert!(!out.webp_bytes.windows(7).any(|w| w == b"<script"));
    }

    #[test]
    fn rejects_empty_oversized_and_unknown_bytes() {
        assert_eq!(detect_format(b""), Err(MediaError::EmptyFile));
        assert_eq!(
            detect_format(b"not-a-valid-design-file"),
            Err(MediaError::UnsupportedFormat)
        );
        let big = vec![b'a'; MAX_UPLOAD_BYTES + 1];
        assert_eq!(detect_format(&big), Err(MediaError::FileTooLarge));
    }
}
