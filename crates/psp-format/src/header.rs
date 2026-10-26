//! The PSP file header: a 32-byte signature and two version words.

use crate::error::Error;

/// Length of the PSP file signature, in bytes.
pub const SIGNATURE_LEN: usize = 32;

/// The PSP file signature exactly as the specification spells it out
/// (format 3.0 §5.2, 4.0 §6.2, 6.0 §6.2, 7.0 §6.2).
///
/// The signature is the 26-byte prefix `"Paint Shop Pro Image File\n\x1a"`
/// zero-padded to 32 bytes. The padding bytes are part of the signature: the
/// specifications say a file that does not begin with these exact bytes is not
/// a PSP file.
pub const SIGNATURE: [u8; SIGNATURE_LEN] = *b"Paint Shop Pro Image File\n\x1a\0\0\0\0\0";

/// Total length of the fixed file header: signature plus the two version words
/// (major, minor).
pub const FILE_HEADER_LEN: usize = SIGNATURE_LEN + 4;

/// The version words stored in the file header.
///
/// The major version identifies the file format generation. The specifications
/// map it to the Paint Shop Pro release that wrote the file:
///
/// | major | format spec | written by |
/// |---|---|---|
/// | 3 | 3.0 | Paint Shop Pro 5 |
/// | 4 | 4.0 | Paint Shop Pro 6 |
/// | 5 | 5.0 | Paint Shop Pro 7 |
/// | 6 | 6.0 | Paint Shop Pro 8 |
/// | 7 | 7.0 | Paint Shop Pro 9 |
///
/// The minor version is documented as always 0 for every released version; it
/// is preserved rather than validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// Major version word.
    pub major: u16,
    /// Minor version word.
    pub minor: u16,
}

impl Version {
    /// Oldest major version this crate implements.
    pub const MIN_SUPPORTED_MAJOR: u16 = 3;
    /// Newest major version this crate implements.
    pub const MAX_SUPPORTED_MAJOR: u16 = 7;

    /// Builds a version from its two words.
    #[must_use]
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// Whether this crate implements the layout of this version.
    #[must_use]
    pub const fn is_supported(self) -> bool {
        self.major >= Self::MIN_SUPPORTED_MAJOR && self.major <= Self::MAX_SUPPORTED_MAJOR
    }

    /// Format 3.0 (Paint Shop Pro 5) blocks carry an extra "initial data chunk
    /// length" word that every later version dropped
    /// (format 3.0 §4.4 versus 4.0 §5.4.1).
    #[must_use]
    pub const fn has_initial_chunk_length(self) -> bool {
        self.major == 3
    }

    /// Size of a block header for this version: 14 bytes for format 3.0,
    /// 10 bytes for format 4.0 and later.
    #[must_use]
    pub const fn block_header_len(self) -> usize {
        if self.has_initial_chunk_length() { 14 } else { 10 }
    }

    /// The Paint Shop Pro release documented for this major version, if any.
    #[must_use]
    pub const fn application(self) -> Option<&'static str> {
        match self.major {
            3 => Some("Paint Shop Pro 5"),
            4 => Some("Paint Shop Pro 6"),
            5 => Some("Paint Shop Pro 7"),
            6 => Some("Paint Shop Pro 8"),
            7 => Some("Paint Shop Pro 9"),
            _ => None,
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// The parsed file header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileHeader {
    /// The signature exactly as it appeared in the file. Always [`SIGNATURE`]
    /// for a successfully parsed header; kept so callers can re-emit or compare
    /// it without carrying the original bytes around.
    pub signature: [u8; SIGNATURE_LEN],
    /// File format version from the two version words.
    pub version: Version,
}

impl FileHeader {
    /// Parses the 36-byte file header.
    ///
    /// Rejects anything that does not start with the full 32-byte signature and
    /// any major version outside 3 through 7.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let signature = bytes.get(..SIGNATURE_LEN).ok_or(Error::TruncatedHeader {
            needed: FILE_HEADER_LEN,
            found: bytes.len(),
        })?;
        let mut found_signature = [0u8; SIGNATURE_LEN];
        found_signature.copy_from_slice(signature);
        if found_signature != SIGNATURE {
            return Err(Error::BadSignature);
        }

        let version_words = bytes.get(SIGNATURE_LEN..FILE_HEADER_LEN).ok_or(Error::TruncatedHeader {
            needed: FILE_HEADER_LEN,
            found: bytes.len(),
        })?;

        let major = read_u16(version_words, 0).ok_or(Error::TruncatedHeader {
            needed: FILE_HEADER_LEN,
            found: bytes.len(),
        })?;
        let minor = read_u16(version_words, 2).ok_or(Error::TruncatedHeader {
            needed: FILE_HEADER_LEN,
            found: bytes.len(),
        })?;

        let version = Version::new(major, minor);
        if !version.is_supported() {
            return Err(Error::UnsupportedVersion { major, minor });
        }

        Ok(Self { signature: found_signature, version })
    }
}

/// Reads a little-endian `WORD` at `at`, without panicking on short input.
pub(crate) fn read_u16(bytes: &[u8], at: usize) -> Option<u16> {
    let end = at.checked_add(2)?;
    let word: [u8; 2] = bytes.get(at..end)?.try_into().ok()?;
    Some(u16::from_le_bytes(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header_bytes(major: u16, minor: u16) -> Vec<u8> {
        let mut out = SIGNATURE.to_vec();
        out.extend_from_slice(&major.to_le_bytes());
        out.extend_from_slice(&minor.to_le_bytes());
        out
    }

    #[test]
    fn signature_literal_has_the_documented_bytes() {
        assert_eq!(
            SIGNATURE,
            [
                0x50, 0x61, 0x69, 0x6E, 0x74, 0x20, 0x53, 0x68, 0x6F, 0x70, 0x20, 0x50, 0x72, 0x6F,
                0x20, 0x49, 0x6D, 0x61, 0x67, 0x65, 0x20, 0x46, 0x69, 0x6C, 0x65, 0x0A, 0x1A, 0x00,
                0x00, 0x00, 0x00, 0x00,
            ]
        );
    }

    #[test]
    fn every_supported_version_parses() {
        for major in Version::MIN_SUPPORTED_MAJOR..=Version::MAX_SUPPORTED_MAJOR {
            let header = FileHeader::parse(&header_bytes(major, 0)).expect("header");
            assert_eq!(header.version, Version::new(major, 0));
            assert_eq!(header.signature, SIGNATURE);
        }
    }

    #[test]
    fn minor_version_is_preserved_but_not_validated() {
        let header = FileHeader::parse(&header_bytes(5, 9)).expect("header");
        assert_eq!(header.version, Version::new(5, 9));
    }

    #[test]
    fn short_input_is_a_truncated_header() {
        for len in 0..FILE_HEADER_LEN {
            let bytes = header_bytes(5, 0);
            let error = FileHeader::parse(&bytes[..len]).expect_err("must reject");
            assert!(matches!(error, Error::TruncatedHeader { .. }), "len {len}: {error}");
        }
    }

    #[test]
    fn wrong_padding_byte_is_a_bad_signature() {
        let mut bytes = header_bytes(5, 0);
        bytes[31] = 0xFF;
        assert_eq!(FileHeader::parse(&bytes), Err(Error::BadSignature));
    }

    #[test]
    fn version_and_block_header_sizes_are_per_spec() {
        assert_eq!(Version::new(3, 0).block_header_len(), 14);
        for major in 4..=7 {
            assert_eq!(Version::new(major, 0).block_header_len(), 10);
        }
        assert_eq!(Version::new(3, 0).application(), Some("Paint Shop Pro 5"));
        assert_eq!(Version::new(7, 0).application(), Some("Paint Shop Pro 9"));
        assert_eq!(Version::new(8, 0).application(), None);
        assert!(!Version::new(8, 0).is_supported());
    }
}
