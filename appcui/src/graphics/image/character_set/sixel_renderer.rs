use crate::backend::utils::sixel_encoder::{SixelEncoder, TRANSPARENT};
use crate::graphics::{CellSize, CharFlags, Character, Color, Image, Pixel, Size, Surface};
use crate::prelude::RenderOptions;

// NBSP renders blank, but unlike a space it lets occlusion checks tell placeholder cells apart from regular content
pub(crate) const PLACEHOLDER: char = '\u{A0}';

pub(crate) fn size(image: &Image, render_options: &RenderOptions) -> Size {
    footprint(image, render_options.scale() as u32, CellSize::current())
}

pub(crate) fn paint(surface: &mut Surface, image: &Image, x: i32, y: i32, render_options: &RenderOptions) {
    let size = footprint(image, render_options.scale() as u32, surface.cell_size());
    let placeholder = Character::new(PLACEHOLDER, Color::Transparent, Color::Transparent, CharFlags::None);
    for cy in 0..size.height as i32 {
        for cx in 0..size.width as i32 {
            surface.write_char(x + cx, y + cy, placeholder);
        }
    }
    surface.set_sixel_region(x, y, size.width as i32, size.height as i32, image, render_options);
}

pub(crate) fn generate_sixel(image: &Image, render_options: &RenderOptions) -> String {
    let pixels = SixelPixels::new(image, render_options.scale() as u32);
    SixelEncoder::encode(&pixels.data, pixels.width, pixels.height)
}

pub(crate) fn valid_cell_size(cell_size: CellSize) -> CellSize {
    if cell_size.is_valid() {
        cell_size
    } else {
        CellSize::default()
    }
}

fn footprint(image: &Image, scale: u32, cell_size: CellSize) -> Size {
    let cell_size = valid_cell_size(cell_size);
    let scale = scale.max(1);
    let width = image.width().div_ceil(scale);
    let height = image.height().div_ceil(scale);
    Size::new(
        width.div_ceil(cell_size.width as u32).max(1),
        height.div_ceil(cell_size.height as u32).max(1),
    )
}

pub(crate) struct SixelPixels {
    width: u32,
    height: u32,
    data: Vec<u32>,
}

impl SixelPixels {
    pub(crate) fn new(image: &Image, scale: u32) -> Self {
        let scale = scale.max(1);
        let width = image.width().div_ceil(scale);
        let height = image.height().div_ceil(scale);
        let mut data = Vec::with_capacity((width as usize) * (height as usize));
        for y in 0..height {
            for x in 0..width {
                data.push(if scale == 1 {
                    Self::to_sixel_pixel(image.pixel(x, y).unwrap_or_default())
                } else {
                    Self::average(image, x * scale, y * scale, scale)
                });
            }
        }
        Self { width, height, data }
    }

    #[inline(always)]
    fn to_sixel_pixel(pixel: Pixel) -> u32 {
        if pixel.alpha < 128 {
            TRANSPARENT
        } else {
            ((pixel.red as u32) << 16) | ((pixel.green as u32) << 8) | (pixel.blue as u32)
        }
    }

    fn average(image: &Image, x: u32, y: u32, scale: u32) -> u32 {
        let (mut r, mut g, mut b, mut a, mut count) = (0u32, 0u32, 0u32, 0u32, 0u32);
        for py in y..(y + scale).min(image.height()) {
            for px in x..(x + scale).min(image.width()) {
                if let Some(p) = image.pixel(px, py) {
                    let alpha = p.alpha as u32;
                    r += p.red as u32 * alpha;
                    g += p.green as u32 * alpha;
                    b += p.blue as u32 * alpha;
                    a += alpha;
                    count += 1;
                }
            }
        }
        if count == 0 || a / count < 128 {
            TRANSPARENT
        } else {
            ((r / a) << 16) | ((g / a) << 8) | (b / a)
        }
    }

    pub(crate) fn encode_cells(&self, cell_x: u32, cell_y: u32, cols: u32, rows: u32, cell_size: CellSize, hidden: Option<&[bool]>) -> Option<String> {
        let cell_size = valid_cell_size(cell_size);
        let (cell_w, cell_h) = (cell_size.width as u32, cell_size.height as u32);
        let x0 = cell_x.checked_mul(cell_w)?;
        let y0 = cell_y.checked_mul(cell_h)?;
        if x0 >= self.width || y0 >= self.height {
            return None;
        }
        let width = cols.saturating_mul(cell_w).min(self.width - x0);
        let height = rows.saturating_mul(cell_h).min(self.height - y0);
        let mut data = Vec::with_capacity((width as usize) * (height as usize));
        let mut visible = false;
        for y in 0..height {
            let row = ((y0 + y) as usize) * (self.width as usize) + x0 as usize;
            let mask_row = ((y / cell_h) * cols) as usize;
            for x in 0..width {
                let p = match hidden {
                    Some(mask) if mask[mask_row + (x / cell_w) as usize] => TRANSPARENT,
                    _ => self.data[row + x as usize],
                };
                visible |= p != TRANSPARENT;
                data.push(p);
            }
        }
        if visible {
            Some(SixelEncoder::encode(&data, width, height))
        } else {
            None
        }
    }
}
