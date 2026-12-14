//! Explicit, package-only static PNG admission. No file or network access.
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    fmt,
    io::{Cursor, Write},
};

pub const MAX_IMAGE_REFERENCES: usize = 8;
pub const MAX_DIMENSION: u32 = 512;
pub const MAX_PIXELS: usize = 512 * 512;
pub const MAX_ENCODED: usize = 512 * 1024;
pub const MAX_EMBEDDED_HTML: usize = 2 * 1024 * 1024;
const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaError {
    Missing,
    Format,
    Limit,
    Decode,
    Encode,
}
impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "referenced package image is missing",
            Self::Format => "unsupported image format or PNG profile",
            Self::Limit => "image resource limit exceeded",
            Self::Decode => "invalid PNG data",
            Self::Encode => "PNG normalization failed",
        })
    }
}
impl std::error::Error for MediaError {}

#[derive(Debug)]
pub(crate) struct Image {
    width: u32,
    height: u32,
    png: Vec<u8>,
}

// Narrow framing allowlist before decoding: no ancillary metadata, palette,
// animation or alternate critical chunks. The PNG library checks CRC/data.
fn preflight(data: &[u8]) -> Result<(), MediaError> {
    if data.len() > crate::package::MAX_RESOURCE {
        return Err(MediaError::Limit);
    }
    if !data.starts_with(SIGNATURE) {
        return Err(MediaError::Format);
    }
    let mut offset = 8usize;
    let mut count = 0;
    let mut saw_idat = false;
    while offset < data.len() {
        count += 1;
        if count > 128 {
            return Err(MediaError::Limit);
        }
        let header = data.get(offset..offset + 8).ok_or(MediaError::Format)?;
        let len =
            u32::from_be_bytes(header[..4].try_into().map_err(|_| MediaError::Format)?) as usize;
        let end = offset
            .checked_add(12)
            .and_then(|n| n.checked_add(len))
            .ok_or(MediaError::Limit)?;
        if end > data.len() {
            return Err(MediaError::Format);
        }
        let kind = &header[4..8];
        match kind {
            b"IHDR" if count == 1 && len == 13 => {
                let h = &data[offset + 8..offset + 21];
                let w = u32::from_be_bytes(h[..4].try_into().map_err(|_| MediaError::Format)?);
                let hgt = u32::from_be_bytes(h[4..8].try_into().map_err(|_| MediaError::Format)?);
                if w == 0 || hgt == 0 || w > MAX_DIMENSION || hgt > MAX_DIMENSION {
                    return Err(MediaError::Limit);
                }
                if h[8] != 8 || !matches!(h[9], 2 | 6) || h[10..13] != [0, 0, 0] {
                    return Err(MediaError::Format);
                }
            }
            b"IDAT" if count > 1 => saw_idat = true,
            b"IEND" if saw_idat && len == 0 && end == data.len() => return Ok(()),
            _ => return Err(MediaError::Format),
        }
        offset = end;
    }
    Err(MediaError::Format)
}
struct Bounded(Vec<u8>);
impl Write for Bounded {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if data.len() > MAX_ENCODED.saturating_sub(self.0.len()) {
            return Err(std::io::Error::other("normalized image exceeds limit"));
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
pub(crate) fn admit(data: &[u8]) -> Result<Image, MediaError> {
    preflight(data)?;
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.set_limits(png::Limits {
        bytes: 4 * 1024 * 1024,
    });
    let mut reader = decoder.read_info().map_err(|_| MediaError::Decode)?;
    let size = reader.output_buffer_size().ok_or(MediaError::Limit)?;
    if size > MAX_PIXELS * 4 {
        return Err(MediaError::Limit);
    }
    let mut pixels = vec![0; size];
    let info = reader
        .next_frame(&mut pixels)
        .map_err(|_| MediaError::Decode)?;
    reader.finish().map_err(|_| MediaError::Decode)?;
    if info.bit_depth != png::BitDepth::Eight
        || !matches!(info.color_type, png::ColorType::Rgb | png::ColorType::Rgba)
    {
        return Err(MediaError::Format);
    }
    let mut bounded = Bounded(Vec::new());
    {
        let mut encoder = png::Encoder::new(&mut bounded, info.width, info.height);
        encoder.set_color(info.color_type);
        encoder.set_depth(info.bit_depth);
        let mut writer = encoder.write_header().map_err(|_| MediaError::Encode)?;
        writer
            .write_image_data(&pixels[..info.buffer_size()])
            .map_err(|_| MediaError::Encode)?;
        writer.finish().map_err(|_| MediaError::Encode)?;
    }
    preflight(&bounded.0)?;
    Ok(Image {
        width: info.width,
        height: info.height,
        png: bounded.0,
    })
}
fn attribute(s: &str) -> String {
    let mut result = String::new();
    for c in s.chars() {
        match c {
            '&' => result.push_str("&amp;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#39;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            _ => result.push(c),
        }
    }
    result
}
impl Image {
    pub(crate) fn native_data(&self) -> (u32, u32, String) {
        (self.width, self.height, STANDARD.encode(&self.png))
    }

    pub(crate) fn markup(&self, alt: &str) -> String {
        format!(
            "<img src=\"data:image/png;base64,{}\" width=\"{}\" height=\"{}\" alt=\"{}\">",
            STANDARD.encode(&self.png),
            self.width,
            self.height,
            attribute(alt)
        )
    }
}
