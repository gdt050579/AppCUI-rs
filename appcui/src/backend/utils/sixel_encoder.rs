use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::fmt::Write;

pub(crate) const TRANSPARENT: u32 = u32::MAX;
const MAX_PALETTE_COLORS: usize = 256;
const NO_COLOR: u16 = u16::MAX;

pub(crate) struct SixelEncoder;

impl SixelEncoder {
    pub(crate) fn encode(pixels: &[u32], width: u32, height: u32) -> String {
        let width = width as usize;
        let height = height as usize;
        let mut output = String::new();
        if width == 0 || height == 0 || pixels.len() < width * height {
            return output;
        }
        let pixels = &pixels[..width * height];
        let (palette, indices) = build_palette(pixels);

        // DCS P1 ; P2 ; P3 q
        // P1 = pixel aspect ratio (0 = let terminal decide)
        // P2 = background select (0 = device default, 1 = don't clear, 2 = set to color 0)
        // P3 = horizontal grid size (0 = no grid)
        // P2=1 keeps transparent pixels untouched; the raster attributes ("1;1;W;H) force a 1:1 pixel aspect ratio
        let _ = write!(output, "\x1bP0;1;0q\"1;1;{width};{height}");
        for (index, &color) in palette.iter().enumerate() {
            // #Pc;Pu;Px;Py;Pz - define color Pc using color system Pu (2=RGB)
            let _ = write!(
                output,
                "#{index};2;{};{};{}",
                to_percent(color >> 16),
                to_percent(color >> 8),
                to_percent(color)
            );
        }
        encode_bands(&mut output, &indices, width, height, palette.len());
        output.push_str("\x1b\\");
        output
    }
}

#[inline(always)]
fn to_percent(channel: u32) -> u32 {
    ((channel & 0xFF) * 100 + 127) / 255
}

#[inline(always)]
fn cube_level(channel: u32) -> u32 {
    ((channel & 0xFF) + 25) / 51
}

fn build_palette(pixels: &[u32]) -> (Vec<u32>, Vec<u16>) {
    let mut exact: HashMap<u32, u16> = HashMap::new();
    let mut palette: Vec<u32> = Vec::new();
    let mut fits = true;
    let mut last = TRANSPARENT;
    for &p in pixels {
        if p == TRANSPARENT || p == last {
            continue;
        }
        last = p;
        if let Entry::Vacant(entry) = exact.entry(p) {
            if palette.len() == MAX_PALETTE_COLORS {
                fits = false;
                break;
            }
            entry.insert(palette.len() as u16);
            palette.push(p);
        }
    }
    if fits {
        let mut last = (TRANSPARENT, NO_COLOR);
        let indices = pixels
            .iter()
            .map(|&p| {
                if p == TRANSPARENT {
                    NO_COLOR
                } else if p == last.0 {
                    last.1
                } else {
                    let index = exact[&p];
                    last = (p, index);
                    index
                }
            })
            .collect();
        return (palette, indices);
    }

    palette.clear();
    let mut cube_to_palette = [NO_COLOR; 216];
    let indices = pixels
        .iter()
        .map(|&p| {
            if p == TRANSPARENT {
                return NO_COLOR;
            }
            let (r, g, b) = (cube_level(p >> 16), cube_level(p >> 8), cube_level(p));
            let cube = (r * 36 + g * 6 + b) as usize;
            if cube_to_palette[cube] == NO_COLOR {
                cube_to_palette[cube] = palette.len() as u16;
                palette.push(((r * 51) << 16) | ((g * 51) << 8) | (b * 51));
            }
            cube_to_palette[cube]
        })
        .collect();
    (palette, indices)
}

fn encode_bands(output: &mut String, indices: &[u16], width: usize, height: usize, colors: usize) {
    let mut rows = vec![0u8; colors * width];
    let mut used = vec![false; colors];
    let mut band_colors: Vec<usize> = Vec::with_capacity(colors);
    for band_y in (0..height).step_by(6) {
        if band_y > 0 {
            // Move to next sixel band
            output.push('-');
        }
        for dy in 0..(height - band_y).min(6) {
            let line = &indices[(band_y + dy) * width..(band_y + dy + 1) * width];
            for (x, &color) in line.iter().enumerate() {
                if color == NO_COLOR {
                    continue;
                }
                let color = color as usize;
                if !used[color] {
                    used[color] = true;
                    band_colors.push(color);
                }
                rows[color * width + x] |= 1 << dy;
            }
        }
        for (i, &color) in band_colors.iter().enumerate() {
            if i > 0 {
                // Carriage return to start of band
                output.push('$');
            }
            let _ = write!(output, "#{color}");
            let row = &mut rows[color * width..(color + 1) * width];
            write_rle(output, row);
            row.fill(0);
            used[color] = false;
        }
        band_colors.clear();
    }
}

fn write_rle(output: &mut String, row: &[u8]) {
    let end = row.iter().rposition(|&v| v != 0).map_or(0, |p| p + 1);
    let mut i = 0;
    while i < end {
        let value = row[i];
        let mut count = 1;
        while i + count < end && row[i + count] == value {
            count += 1;
        }
        let ch = (value + 0x3F) as char;
        if count > 3 {
            // Use RLE: !<count><char>
            let _ = write!(output, "!{count}{ch}");
        } else {
            for _ in 0..count {
                output.push(ch);
            }
        }
        i += count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(output: &str) -> &str {
        let start = output.find('"').unwrap();
        &output[start..output.len() - 2]
    }

    #[test]
    fn check_header_and_footer() {
        let output = SixelEncoder::encode(&[0xFF0000; 4], 2, 2);
        assert!(output.starts_with("\x1bP0;1;0q\"1;1;2;2"));
        assert!(output.ends_with("\x1b\\"));
    }

    #[test]
    fn check_palette_percentages_are_rounded() {
        let output = SixelEncoder::encode(&[0xFF7F00], 1, 1);
        assert!(output.contains("#0;2;100;50;0"));
    }

    #[test]
    fn check_single_band_encoding() {
        let output = SixelEncoder::encode(&[0x000000, 0xFFFFFF, 0x000000, 0xFFFFFF], 2, 2);
        assert_eq!(body(&output), "\"1;1;2;2#0;2;0;0;0#1;2;100;100;100#0B$#1?B");
    }

    #[test]
    fn check_no_trailing_band_separator() {
        let output = SixelEncoder::encode(&[0x112233; 12], 1, 12);
        assert_eq!(body(&output), "\"1;1;1;12#0;2;7;13;20#0~-#0~");
    }

    #[test]
    fn check_rle_and_trailing_transparency() {
        let mut pixels = vec![0x808080; 10];
        pixels.extend([TRANSPARENT; 5]);
        let output = SixelEncoder::encode(&pixels, 15, 1);
        assert_eq!(body(&output), "\"1;1;15;1#0;2;50;50;50#0!10@");
    }

    #[test]
    fn check_transparent_pixels_are_skipped() {
        let output = SixelEncoder::encode(&[TRANSPARENT, 0x0000FF, TRANSPARENT, TRANSPARENT], 2, 2);
        assert_eq!(body(&output), "\"1;1;2;2#0;2;0;0;100#0?@");
    }

    #[test]
    fn check_more_than_256_colors_uses_color_cube() {
        let pixels: Vec<u32> = (0..1024u32).map(|i| (i * 0x3F7) & 0xFFFFFF).collect();
        let output = SixelEncoder::encode(&pixels, 32, 32);
        let colors = output.matches(";2;").count();
        assert!(colors > 0 && colors <= 216);
        assert!(output.ends_with("\x1b\\"));
    }

    #[test]
    fn check_cube_rounds_to_nearest_level() {
        let pixels: Vec<u32> = (0..300u32).map(|i| if i == 0 { 0xFEFEFE } else { i }).collect();
        let output = SixelEncoder::encode(&pixels, 300, 1);
        assert!(output.contains(";2;100;100;100"));
    }

    #[test]
    fn check_invalid_input() {
        assert!(SixelEncoder::encode(&[], 0, 0).is_empty());
        assert!(SixelEncoder::encode(&[0; 3], 2, 2).is_empty());
    }
}
