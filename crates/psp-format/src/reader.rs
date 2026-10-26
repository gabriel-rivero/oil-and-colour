//! A bounds-checked little-endian cursor over a borrowed chunk.
//!
//! Every read is input-derived, so nothing indexes: reads go through
//! `get`/`try_into` and report [`Error::Truncated`] with the chunk name and the
//! offset that failed.

use crate::error::Error;
use crate::info::Rect;

/// A read position inside one chunk payload.
pub(crate) struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
    what: &'static str,
}

impl<'a> Cursor<'a> {
    /// Starts reading `bytes`, naming the chunk in error messages.
    pub(crate) fn new(bytes: &'a [u8], what: &'static str) -> Self {
        Self { bytes, pos: 0, what }
    }

    /// Bytes consumed so far.
    pub(crate) fn position(&self) -> usize {
        self.pos
    }

    /// Bytes left.
    pub(crate) fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    /// The bytes after the current position, without consuming them.
    pub(crate) fn rest(&self) -> &'a [u8] {
        self.bytes.get(self.pos..).unwrap_or(&[])
    }

    fn truncated(&self, needed: usize) -> Error {
        Error::Truncated { what: self.what, offset: self.pos, needed, found: self.remaining() }
    }

    /// Takes the next `n` bytes.
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let end = self.pos.checked_add(n).ok_or_else(|| self.truncated(n))?;
        let out = self.bytes.get(self.pos..end).ok_or_else(|| self.truncated(n))?;
        self.pos = end;
        Ok(out)
    }

    /// Takes the next `N` bytes as a fixed array.
    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let bytes = self.take(N)?;
        bytes.try_into().map_err(|_| self.truncated(N))
    }

    /// Reads a `BYTE`.
    pub(crate) fn u8(&mut self) -> Result<u8, Error> {
        let byte = self.take(1)?;
        byte.first().copied().ok_or_else(|| self.truncated(1))
    }

    /// Reads a little-endian `WORD`.
    pub(crate) fn u16(&mut self) -> Result<u16, Error> {
        let bytes = self.take(2)?;
        let word: [u8; 2] = bytes.try_into().map_err(|_| self.truncated(2))?;
        Ok(u16::from_le_bytes(word))
    }

    /// Reads a little-endian `DWORD`.
    pub(crate) fn u32(&mut self) -> Result<u32, Error> {
        let bytes = self.take(4)?;
        let word: [u8; 4] = bytes.try_into().map_err(|_| self.truncated(4))?;
        Ok(u32::from_le_bytes(word))
    }

    /// Reads a little-endian `LONG`.
    pub(crate) fn i32(&mut self) -> Result<i32, Error> {
        let bytes = self.take(4)?;
        let word: [u8; 4] = bytes.try_into().map_err(|_| self.truncated(4))?;
        Ok(i32::from_le_bytes(word))
    }

    /// Reads a little-endian `DOUBLE`.
    pub(crate) fn f64(&mut self) -> Result<f64, Error> {
        let bytes = self.take(8)?;
        let word: [u8; 8] = bytes.try_into().map_err(|_| self.truncated(8))?;
        Ok(f64::from_le_bytes(word))
    }

    /// Reads a `RECT`: four `LONG`s, upper-left x/y then lower-right x/y.
    pub(crate) fn rect(&mut self) -> Result<Rect, Error> {
        Ok(Rect { left: self.i32()?, top: self.i32()?, right: self.i32()?, bottom: self.i32()? })
    }
}
