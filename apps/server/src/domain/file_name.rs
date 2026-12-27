use std::fmt;

const FALLBACK_NAME: &str = "file";
const REPLACEMENT: char = '_';
/// Below the usual 255-byte maximum, to leave room for the numeric suffix.
const MAX_NAME_BYTES: usize = 200;
const MAX_EXTENSION_BYTES: usize = 20;
const RESERVED_CHARACTERS: [char; 7] = ['<', '>', ':', '"', '|', '?', '*'];
const WINDOWS_DEVICE_NAMES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];
const WINDOWS_NUMBERED_DEVICES: [&str; 2] = ["COM", "LPT"];

/// A file name that is always a single path component, valid on Linux, macOS
/// and Windows. It can only be built by sanitizing the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeFileName(String);

impl SafeFileName {
    pub fn sanitize(input: &str) -> Self {
        let last_component = input.rsplit(['/', '\\']).next().unwrap_or_default();
        let cleaned: String = last_component
            .chars()
            .filter(|character| !character.is_control() && !is_bidi_control(*character))
            .map(|character| {
                if RESERVED_CHARACTERS.contains(&character) {
                    REPLACEMENT
                } else {
                    character
                }
            })
            .collect();
        let trimmed = cleaned
            .trim_start_matches(|c: char| c == '.' || c.is_whitespace())
            .trim_end_matches(|c: char| c == '.' || c.is_whitespace());

        if trimmed.is_empty() {
            return Self(FALLBACK_NAME.to_owned());
        }
        let shortened = shorten(trimmed);
        if is_windows_device(&shortened) {
            return Self(format!("{REPLACEMENT}{shortened}"));
        }
        Self(shortened)
    }

    /// Copy 1 of `report.pdf` is `report (1).pdf`; copy 0 is the original.
    pub fn numbered(&self, copy: u32) -> Self {
        if copy == 0 {
            return self.clone();
        }
        let (stem, extension) = split_extension(&self.0);
        Self(format!("{stem} ({copy}){extension}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SafeFileName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// These characters can make `invoice<RLO>fdp.exe` look like `invoiceexe.pdf`.
fn is_bidi_control(character: char) -> bool {
    matches!(character, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Splits off the extension, keeping the dot; empty when there is none.
fn split_extension(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(index) if index > 0 && name.len() - index <= MAX_EXTENSION_BYTES => name.split_at(index),
        _ => (name, ""),
    }
}

fn shorten(name: &str) -> String {
    if name.len() <= MAX_NAME_BYTES {
        return name.to_owned();
    }
    let (stem, extension) = split_extension(name);
    let end = stem.floor_char_boundary(MAX_NAME_BYTES - extension.len());
    format!("{}{extension}", stem[..end].trim_end())
}

fn is_windows_device(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let is_numbered = WINDOWS_NUMBERED_DEVICES.iter().any(|device| {
        stem.strip_prefix(device)
            .is_some_and(|number| number.len() == 1 && number.bytes().all(|b| b.is_ascii_digit()))
    });
    is_numbered || WINDOWS_DEVICE_NAMES.contains(&stem.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutralizes_hostile_names() {
        for (input, expected) in [
            ("../../etc/passwd", "passwd"),
            (r"..\..\Windows\win.ini", "win.ini"),
            ("/etc/shadow", "shadow"),
            ("..", FALLBACK_NAME),
            ("", FALLBACK_NAME),
            ("photo/", FALLBACK_NAME),
            (".bashrc", "bashrc"),
            ("a\0b\n.txt", "ab.txt"),
            ("what?.txt", "what_.txt"),
            ("C:evil.txt", "C_evil.txt"),
            ("nul.txt", "_nul.txt"),
            ("COM1", "_COM1"),
            ("final. . ", "final"),
            ("invoice\u{202E}fdp.exe", "invoicefdp.exe"),
        ] {
            assert_eq!(SafeFileName::sanitize(input).as_str(), expected, "{input:?}");
        }
    }

    #[test]
    fn preserves_ordinary_names() {
        for name in [
            "Résumé 2026.pdf",
            "写真.jpg",
            "backup.tar.gz",
            "COMPANY.txt",
            "no extension",
        ] {
            assert_eq!(SafeFileName::sanitize(name).as_str(), name);
        }
    }

    #[test]
    fn shortens_long_names_and_keeps_the_extension() {
        let name = SafeFileName::sanitize(&format!("{}.pdf", "ñ".repeat(300)));
        assert!(name.as_str().len() <= MAX_NAME_BYTES);
        assert!(name.as_str().ends_with("ñ.pdf"));
    }

    #[test]
    fn numbers_copies_before_the_extension() {
        let name = SafeFileName::sanitize("photo.jpg");
        assert_eq!(name.numbered(0).as_str(), "photo.jpg");
        assert_eq!(name.numbered(2).as_str(), "photo (2).jpg");
        assert_eq!(
            SafeFileName::sanitize("README").numbered(1).as_str(),
            "README (1)"
        );
    }
}
