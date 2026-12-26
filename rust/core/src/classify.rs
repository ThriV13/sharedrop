//! File category detection: MIME-first with an extension fallback, ported
//! from the Python `detect_file_category`.

use std::path::Path;

use crate::{CATEGORY_IMAGE, CATEGORY_OTHER, CATEGORY_VIDEO};

/// MIME types that do not decide the category on their own (the Python set
/// also contains "", handled by the explicit is_empty check below).
pub const GENERIC_MIME_TYPES: [&str; 4] = [
    "application/octet-stream",
    "application/x-empty",
    "inode/x-empty",
    "text/plain",
];

/// Suffixes covering common and camera/raw formats when the desktop MIME
/// database has no registered type for a file.
pub const IMAGE_EXTENSIONS: &[&str] = &[
    ".3fr", ".apng", ".ai", ".avif", ".bmp", ".cr2", ".cr3", ".crw", ".cur", ".dcx", ".dds",
    ".dib", ".dng", ".eps", ".epsf", ".epsi", ".exr", ".fits", ".fts", ".gif", ".hdr",
    ".heic", ".heif", ".icns", ".ico", ".iiq", ".j2k", ".jfif", ".jpe", ".jpeg", ".jp2",
    ".jpf", ".jpx", ".jpg", ".jxl", ".kdc", ".mac", ".mef", ".mos", ".msp", ".nef", ".nrw",
    ".orf", ".pbm", ".pcx", ".pef", ".pfm", ".pgm", ".pic", ".pict", ".png", ".pnm", ".ppm",
    ".psb", ".psd", ".ptx", ".qoi", ".raf", ".ras", ".raw", ".rgb", ".rgba", ".rw2", ".rwl",
    ".sfw", ".sgi", ".sr2", ".srf", ".svg", ".svgz", ".tga", ".tif", ".tiff", ".vda", ".vst",
    ".webp", ".x3f", ".xbm", ".xpm",
];

pub const VIDEO_EXTENSIONS: &[&str] = &[
    ".3g2", ".3gp", ".asf", ".avi", ".dav", ".divx", ".f4v", ".flv", ".h264", ".h265", ".hevc",
    ".m2ts", ".m2v", ".m4v", ".mj2", ".mjpeg", ".mjpg", ".mkv", ".mov", ".mp4", ".mpeg",
    ".mpg", ".mts", ".mxf", ".ogv", ".qt", ".rm", ".rmvb", ".vob", ".webm", ".wmv", ".y4m",
];

/// Classify a file as image, video, or other without uploading it.
///
/// `mime_type` is the desktop MIME type when available; when `None`, it is
/// guessed from the file name (the Python `mimetypes.guess_type` path).
pub fn detect_file_category(path: &Path, mime_type: Option<&str>) -> String {
    let guessed: String;
    let mime: &str = match mime_type {
        Some(mime) => mime,
        None => {
            guessed = mime_guess::from_path(path)
                .first_raw()
                .unwrap_or("")
                .to_string();
            &guessed
        }
    };
    let normalized = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if normalized.starts_with("image/") {
        return CATEGORY_IMAGE.to_string();
    }
    if normalized.starts_with("video/") {
        return CATEGORY_VIDEO.to_string();
    }
    if !normalized.is_empty() && !GENERIC_MIME_TYPES.contains(&normalized.as_str()) {
        return CATEGORY_OTHER.to_string();
    }

    let suffix = path
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    if IMAGE_EXTENSIONS.contains(&suffix.as_str()) {
        return CATEGORY_IMAGE.to_string();
    }
    if VIDEO_EXTENSIONS.contains(&suffix.as_str()) {
        return CATEGORY_VIDEO.to_string();
    }
    CATEGORY_OTHER.to_string()
}
