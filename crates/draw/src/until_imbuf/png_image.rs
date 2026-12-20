// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! PNG files as 8-bit RGBA, bottom row first as the original keeps images.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn read(bytes: &[u8]) -> Result<ByteImage, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; reader.output_buffer_size().ok_or("image too big")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (width, height) = (info.width, info.height);
    let pixels = width as usize * height as usize;
    let top_down: Vec<[u8; 4]> = match info.color_type {
        png::ColorType::Rgba => buf.as_chunks::<4>().0.to_vec(),
        png::ColorType::Rgb => buf.as_chunks::<3>().0.iter().map(|&[r, g, b]| [r, g, b, 255]).collect(),
        png::ColorType::Grayscale => buf.iter().map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().map(|&[g, a]| [g, g, g, a]).collect(),
        png::ColorType::Indexed => return Err("indexed PNG not expanded".into()),
    };
    let rows = top_down.get(..pixels).ok_or("short image")?.chunks_exact(width.max(1) as usize);
    Ok(ByteImage { width, height, rgba: rows.rev().flatten().flatten().copied().collect() })
}
