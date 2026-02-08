use std::path::Path;

/// File format detection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    Las,
    Laz,
    E57,
    Potree,
    Unknown,
}

impl FileFormat {
    /// Detect file format from extension
    pub fn from_path(path: &Path) -> Self {
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| match ext.to_lowercase().as_str() {
                "las" => FileFormat::Las,
                "laz" => FileFormat::Laz,
                "e57" => FileFormat::E57,
                "potree" | "zip" => FileFormat::Potree,
                _ => FileFormat::Unknown,
            })
            .unwrap_or(FileFormat::Unknown)
    }

    /// Check if format is supported for conversion
    pub fn is_supported(self) -> bool {
        matches!(self, FileFormat::Las | FileFormat::Laz | FileFormat::E57)
    }

    /// Check if format is already Potree
    pub fn is_potree(self) -> bool {
        matches!(self, FileFormat::Potree)
    }

    /// Convert to string representation
    pub fn as_str(self) -> &'static str {
        match self {
            FileFormat::Las => "las",
            FileFormat::Laz => "laz",
            FileFormat::E57 => "e57",
            FileFormat::Potree => "potree",
            FileFormat::Unknown => "unknown",
        }
    }
}

/// Detect file format from filename
pub fn detect_format(filename: &str) -> Option<String> {
    Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| match ext.to_lowercase().as_str() {
            "las" => Some("las".to_string()),
            "laz" => Some("laz".to_string()),
            "e57" => Some("e57".to_string()),
            "zip" if filename.to_lowercase().ends_with(".potree.zip") => {
                Some("potree.zip".to_string())
            }
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_detection() {
        assert_eq!(
            FileFormat::from_path(Path::new("test.las")),
            FileFormat::Las
        );
        assert_eq!(
            FileFormat::from_path(Path::new("test.LAZ")),
            FileFormat::Laz
        );
        assert_eq!(
            FileFormat::from_path(Path::new("test.E57")),
            FileFormat::E57
        );
        assert_eq!(
            FileFormat::from_path(Path::new("test.potree.zip")),
            FileFormat::Potree
        );
        assert_eq!(
            FileFormat::from_path(Path::new("test.txt")),
            FileFormat::Unknown
        );
    }

    #[test]
    fn test_supported_formats() {
        assert!(FileFormat::Las.is_supported());
        assert!(FileFormat::Laz.is_supported());
        assert!(FileFormat::E57.is_supported());
        assert!(!FileFormat::Unknown.is_supported());
    }
}
