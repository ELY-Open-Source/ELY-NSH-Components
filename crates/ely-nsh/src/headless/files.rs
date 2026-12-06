//! Files: what a file's name says it holds, its size in binary units, and the name a dropped `file:` URL carries.

use crate::copy;

/// What a file holds, read from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Image,
    Video,
    Audio,
    Pdf,
    Text,
    Other,
}

/// The kind `name`'s extension says, case-insensitive.
pub fn kind(name: &str) -> FileKind {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => FileKind::Image,
        "mp4" | "mov" | "m4v" | "webm" => FileKind::Video,
        "mp3" | "m4a" | "wav" | "aif" | "aiff" | "flac" | "ogg" => FileKind::Audio,
        "pdf" => FileKind::Pdf,
        "txt" | "md" | "json" | "csv" | "log" | "toml" | "yaml" | "yml" | "rs" | "ts" | "tsx" => {
            FileKind::Text
        }
        _ => FileKind::Other,
    }
}

/// `bytes` in B, KB, MB or GB (1024 apart), one decimal above bytes; `None` for a negative or non-finite size.
pub fn size_text(bytes: f64) -> Option<String> {
    if !bytes.is_finite() || bytes < 0.0 {
        return None;
    }
    if bytes < 1024.0 {
        return Some(copy::FILE_SIZE_B.replace("{n}", &format!("{bytes:.0}")));
    }
    let mut value = bytes / 1024.0;
    for unit in [copy::FILE_SIZE_KB, copy::FILE_SIZE_MB] {
        if value < 1024.0 {
            return Some(unit.replace("{n}", &format!("{value:.1}")));
        }
        value /= 1024.0;
    }
    Some(copy::FILE_SIZE_GB.replace("{n}", &format!("{value:.1}")))
}

/// Whether `uri` is a `file:` URL.
fn file_url(uri: &str) -> bool {
    uri.get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("file:"))
}

/// `text` with its `%XX` escapes decoded; as given when that is not UTF-8.
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = text
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(byte);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

/// The last path segment of a `file:` URL, its `%XX` escapes decoded, or of a native path as it is.
pub fn name_of(uri: &str) -> String {
    let segment = uri
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(uri);
    if file_url(uri) {
        decoded(segment)
    } else {
        segment.to_string()
    }
}

/// How a file the app cannot preview leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Handoff {
    /// A URL another app opens.
    Open,
    /// A local file, shown selected in the desktop's file manager at this path.
    Reveal(String),
    /// Neither: a local file off the desktop, or the app's own `asset:`, `blob:` or `data:` content.
    Nothing,
}

/// How `src` hands off: the platform opens no `file:`, `asset:`, `blob:` or `data:` URL, so a local file is revealed on desktops.
pub fn handoff(src: &str, desktop: bool) -> Handoff {
    let scheme = src.split_once(':').map(|(s, _)| s).filter(|s| {
        s.len() > 1
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    });
    let path = match scheme.map(str::to_ascii_lowercase).as_deref() {
        None => src.to_string(),
        Some("file") => {
            let rest = &src[5..];
            let rest = rest
                .strip_prefix("//")
                .map_or(rest, |r| &r[r.find('/').unwrap_or(r.len())..]);
            let drive = rest.len() > 2 && rest.as_bytes()[2] == b':';
            decoded(if drive { &rest[1..] } else { rest })
        }
        Some("asset" | "blob" | "data") => return Handoff::Nothing,
        Some(_) => return Handoff::Open,
    };
    if desktop && !path.is_empty() {
        Handoff::Reveal(path)
    } else {
        Handoff::Nothing
    }
}

/// Whether `name` passes `accept` (extensions without dots, any case); an empty list passes everything.
pub fn accepted(name: &str, accept: &[String]) -> bool {
    accept.is_empty()
        || name.rsplit_once('.').is_some_and(|(_, ext)| {
            accept
                .iter()
                .any(|a| a.trim_start_matches('.').eq_ignore_ascii_case(ext))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_follow_the_extension_in_any_case() {
        assert_eq!(kind("Take 3.WAV"), FileKind::Audio);
        assert_eq!(kind("score.pdf"), FileKind::Pdf);
        assert_eq!(kind("cover.jpeg"), FileKind::Image);
        assert_eq!(kind("notes"), FileKind::Other);
    }

    #[test]
    fn sizes_step_by_1024_with_one_decimal() {
        assert_eq!(size_text(512.0).as_deref(), Some("512 B"));
        assert_eq!(size_text(1536.0).as_deref(), Some("1.5 KB"));
        assert_eq!(size_text(5.0 * 1024.0 * 1024.0).as_deref(), Some("5.0 MB"));
        assert_eq!(size_text(-1.0), None);
        assert_eq!(size_text(f64::NAN), None);
    }

    #[test]
    fn a_dropped_url_names_its_last_segment_decoded() {
        assert_eq!(
            name_of("file:///C:/Mix/Night%20drive.wav"),
            "Night drive.wav"
        );
        assert_eq!(name_of("file:///home/a/%E6%B7%B7%E9%9F%B3.wav"), "混音.wav");
        assert_eq!(name_of("C:\\Stems\\kick.wav"), "kick.wav");
        assert_eq!(name_of("file:///a/100%.wav"), "100%.wav");
        assert_eq!(name_of("C:\\Art\\cover.%70ng"), "cover.%70ng");
        assert_eq!(name_of("/home/a/Night%20drive.wav"), "Night%20drive.wav");
    }

    #[test]
    fn remote_files_open_and_local_ones_are_revealed_on_desktops() {
        assert_eq!(handoff("https://example.com/a.als", true), Handoff::Open);
        assert_eq!(handoff("https://example.com/a.als", false), Handoff::Open);
        assert_eq!(
            handoff("file:///C:/Mix/Night%20drive.als", true),
            Handoff::Reveal("C:/Mix/Night drive.als".into())
        );
        assert_eq!(
            handoff("file:///home/a/b.als", true),
            Handoff::Reveal("/home/a/b.als".into())
        );
        assert_eq!(
            handoff(r"C:\Mix\a.als", true),
            Handoff::Reveal(r"C:\Mix\a.als".into())
        );
        assert_eq!(
            handoff("file:///storage/emulated/0/a.pdf", false),
            Handoff::Nothing
        );
        assert_eq!(handoff("asset:/a.pdf", true), Handoff::Nothing);
    }

    #[test]
    fn accept_lists_match_extensions_with_or_without_dots() {
        let images = vec!["png".to_string(), ".JPG".to_string()];
        assert!(accepted("cover.jpg", &images));
        assert!(!accepted("mix.wav", &images));
        assert!(accepted("anything", &[]));
    }
}
