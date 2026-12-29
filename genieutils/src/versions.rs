use std::io::{Read, Seek, Write};

use binrw::{BinRead, BinResult, BinWrite, Endian};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

#[derive(Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(test, derive(Debug))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
//#[cfg_attr( feature = "pyo3", derive(IntoPyObject, FromPyObject))]
#[cfg_attr(
    feature = "pyo3",
    pyclass(module = "genieutils_rspy", eq, eq_int, from_py_object)
)]
pub enum Version {
    Ver66 = 66,
    Ver71 = 71,
    Ver72 = 72,
    Ver73 = 73,
    Ver74 = 74,
    Ver75 = 75,
    Ver76 = 76,
    Ver77 = 77,
    Ver78 = 78,
    Ver79 = 79,
    Ver80 = 80,
    Ver81 = 81,
    Ver82 = 82,
    Ver83 = 83,
    Ver84 = 84,
    Ver85 = 85,
    Ver86 = 86,
    Ver87 = 87,
    Ver88 = 88,
    Ver89 = 89,
}

#[derive(Debug)]
/// The file starts with a version that this library does not know how to parse
pub struct UnsupportedVersion([u8; 8]);

impl std::fmt::Display for UnsupportedVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "unsupported dat version \"{}\"", self.0.escape_ascii())
    }
}

impl std::error::Error for UnsupportedVersion {}

impl Version {
    const ALL: [Self; 20] = [
        Self::Ver66,
        Self::Ver71,
        Self::Ver72,
        Self::Ver73,
        Self::Ver74,
        Self::Ver75,
        Self::Ver76,
        Self::Ver77,
        Self::Ver78,
        Self::Ver79,
        Self::Ver80,
        Self::Ver81,
        Self::Ver82,
        Self::Ver83,
        Self::Ver84,
        Self::Ver85,
        Self::Ver86,
        Self::Ver87,
        Self::Ver88,
        Self::Ver89,
    ];

    fn magic(self) -> &'static [u8; 8] {
        match self {
            Self::Ver66 => b"VER 6.6\0",
            Self::Ver71 => b"VER 7.1\0",
            Self::Ver72 => b"VER 7.2\0",
            Self::Ver73 => b"VER 7.3\0",
            Self::Ver74 => b"VER 7.4\0",
            Self::Ver75 => b"VER 7.5\0",
            Self::Ver76 => b"VER 7.6\0",
            Self::Ver77 => b"VER 7.7\0",
            Self::Ver78 => b"VER 7.8\0",
            Self::Ver79 => b"VER 7.9\0",
            Self::Ver80 => b"VER 8.0\0",
            Self::Ver81 => b"VER 8.1\0",
            Self::Ver82 => b"VER 8.2\0",
            Self::Ver83 => b"VER 8.3\0",
            Self::Ver84 => b"VER 8.4\0",
            Self::Ver85 => b"VER 8.5\0",
            Self::Ver86 => b"VER 8.6\0",
            Self::Ver87 => b"VER 8.7\0",
            Self::Ver88 => b"VER 8.8\0",
            Self::Ver89 => b"VER 8.9\0",
        }
    }

    fn from_magic(magic: &[u8; 8]) -> Result<Self, UnsupportedVersion> {
        Self::ALL
            .into_iter()
            .find(|version| version.magic() == magic)
            .ok_or(UnsupportedVersion(*magic))
    }
}

impl BinRead for Version {
    type Args<'a> = ();

    fn read_options<R: Read + Seek>(reader: &mut R, endian: Endian, _: ()) -> BinResult<Self> {
        let pos = reader.stream_position()?;
        let magic = <[u8; 8]>::read_options(reader, endian, ())?;
        Self::from_magic(&magic).map_err(|err| binrw::Error::Custom {
            pos,
            err: Box::new(err),
        })
    }
}

impl BinWrite for Version {
    type Args<'a> = ();

    fn write_options<W: Write + Seek>(&self, writer: &mut W, _: Endian, _: ()) -> BinResult<()> {
        Ok(writer.write_all(self.magic())?)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.magic()[..7].escape_ascii())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn version_roundtrip() {
        for version in Version::ALL {
            let mut out = Cursor::new(Vec::new());
            version.write_le(&mut out).unwrap();
            assert_eq!(out.get_ref(), version.magic());
            out.set_position(0);
            assert_eq!(Version::read_le(&mut out).unwrap(), version);
        }
        assert_eq!(Version::Ver89.to_string(), "VER 8.9");
    }

    #[test]
    fn unsupported_version_is_an_error() {
        let err = Version::read_le(&mut Cursor::new(b"VER 1.1\0"))
            .err()
            .unwrap();
        assert!(err
            .to_string()
            .contains("unsupported dat version \"VER 1.1\\x00\""));
    }
}
