use raylib::{
    drawing::{RaylibDraw, RaylibDrawHandle},
    ffi::Texture2D,
};

use crate::error::{AppError, Result};
use std::{
    ffi::c_void,
    hint::unreachable_unchecked,
    io::{Read, Seek},
};

pub(crate) struct Header {
    magic: [u8; 4],
    pub(crate) width: u32,
    pub(crate) height: u32,
    channels: u8,
    colorspace: u8,
}

impl Header {
    pub(crate) fn new<R: Read>(src: &mut R) -> Result<Self> {
        let mut magic = [0u8; 4];
        let mut width = [0u8; 4];
        let mut height = [0u8; 4];
        let mut channels = [0u8; 1];
        let mut colorspace = [0u8; 1];

        src.read_exact(&mut magic)?;
        src.read_exact(&mut width)?;
        src.read_exact(&mut height)?;
        src.read_exact(&mut channels)?;
        src.read_exact(&mut colorspace)?;

        let width = u32::from_be_bytes(width);
        let height = u32::from_be_bytes(height);

        dbg!(width);
        dbg!(height);

        if magic != *b"qoif" {
            return Err(AppError::WrongFileType);
        }

        Ok(Self {
            magic,
            width,
            height,
            channels: channels[0],
            colorspace: colorspace[0],
        })
    }
    pub(crate) fn decode<R: Read>(&self, src: &mut R) -> Result<Vec<(u8, u8, u8, u8)>> {
        let mut pixels = Vec::new();

        let mut table = [(0u8, 0u8, 0u8, 0u8); 64];
        let default_pixel = (0u8, 0u8, 0u8, 255u8);
        let total = self.width as u64 * self.height as u64;

        while (pixels.len() as u64) < total {
            let mut indicator = [0u8; 1];
            src.read_exact(&mut indicator)?;
            let byte = indicator[0];

            match byte {
                // INDEX
                0x00..=0x3F => {
                    pixels.push(table[byte as usize]);
                }
                // DIFF
                0x40..=0x7F => {
                    let r_diff = (byte >> 4) & 3;
                    let g_diff = (byte >> 2) & 3;
                    let b_diff = byte & 3;

                    let (r, g, b, alpha) = pixels.last().copied().unwrap_or(default_pixel);

                    let r = r.wrapping_add(r_diff).wrapping_sub(2);
                    let g = g.wrapping_add(g_diff).wrapping_sub(2);
                    let b = b.wrapping_add(b_diff).wrapping_sub(2);

                    pixels.push((r, g, b, alpha));
                }
                // LUMA
                0x80..=0xBF => {
                    let g_diff = (byte & 0b0011_1111).wrapping_sub(32);
                    let (r, g, b, alpha) = pixels.last().copied().unwrap_or(default_pixel);

                    let g = g_diff.wrapping_add(g);

                    let mut sec_byte = [0u8; 1];
                    src.read_exact(&mut sec_byte)?;

                    let sec_byte = sec_byte[0];
                    let red_diff = sec_byte >> 4;

                    let r = r
                        .wrapping_add(red_diff)
                        .wrapping_add(g_diff)
                        .wrapping_sub(8);

                    let b_diff = sec_byte & 0b0000_1111;
                    let b = b.wrapping_add(b_diff).wrapping_add(g_diff).wrapping_sub(8);

                    pixels.push((r, g, b, alpha));
                }
                // RGB
                0xFE => {
                    let mut rgb = [0u8; 3];
                    src.read_exact(&mut rgb)?;

                    let (_, _, _, alpha) = pixels.last().copied().unwrap_or(default_pixel);

                    pixels.push((rgb[0], rgb[1], rgb[2], alpha));
                }
                // RGBA
                0xFF => {
                    let mut rgba = [0u8; 4];
                    src.read_exact(&mut rgba)?;

                    pixels.push((rgba[0], rgba[1], rgba[2], rgba[3]));
                }
                // RUN
                0xC0..=0xFD => {
                    let repeat = (byte & 0b0011_1111) + 1;
                    let last_pixel = pixels.last().copied().unwrap_or(default_pixel);

                    if pixels.len() as u64 + repeat as u64 > total {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Invalid QOI run",
                        )
                        .into());
                    }

                    for _i in 0..repeat {
                        pixels.push(last_pixel);
                    }
                }
            }

            let (r, g, b, a) = *pixels.last().unwrap();

            let index = (r as usize * 3 + g as usize * 5 + b as usize * 7 + a as usize * 11) % 64;

            table[index] = (r, g, b, a);
        }

        dbg!(&pixels[..pixels.len().min(10)]);
        dbg!(pixels.len());

        Ok(pixels)
    }
}

pub(crate) fn upload_image(
    width: i32,
    height: i32,
    image: &[(u8, u8, u8, u8)],
) -> raylib::prelude::Texture2D {
    let rgba = image
        .iter()
        .flat_map(|&(r, g, b, a)| [r, g, b, a])
        .collect::<Vec<u8>>();

    let id = unsafe {
        raylib::ffi::rlLoadTexture(
            rgba.as_ptr().cast::<std::ffi::c_void>(),
            width,
            height,
            7,
            1,
        )
    };
    assert_ne!(id, 0, "texture upload failed");

    let texture = unsafe {
        raylib::prelude::Texture2D::from_raw(raylib::ffi::Texture {
            id,
            width,
            height,
            mipmaps: 1,
            format: 7,
        })
    };
    texture
}
