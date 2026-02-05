use ftui::{Buffer, Cell, PackedRgba};

use crate::doom_bridge::{DOOM_HEIGHT, DOOM_WIDTH};

pub fn render_framebuffer(doom_fb: &[u32], buffer: &mut Buffer) {
    let term_w = buffer.width() as usize;
    let term_h = buffer.height() as usize;

    // Each terminal cell represents 2 vertical pixels via half-block character
    let doom_rows_per_cell = 2;

    for cy in 0..term_h {
        for cx in 0..term_w {
            // Map terminal cell to doom framebuffer coordinates (nearest-neighbor)
            let src_x = cx * DOOM_WIDTH / term_w;
            let top_src_y = (cy * doom_rows_per_cell) * DOOM_HEIGHT / (term_h * doom_rows_per_cell);
            let bot_src_y =
                (cy * doom_rows_per_cell + 1) * DOOM_HEIGHT / (term_h * doom_rows_per_cell);

            let top_px = doom_fb
                .get(top_src_y * DOOM_WIDTH + src_x)
                .copied()
                .unwrap_or(0);
            let bot_px = doom_fb
                .get(bot_src_y * DOOM_WIDTH + src_x)
                .copied()
                .unwrap_or(0);

            let top_color = argb_to_rgb(top_px);
            let bot_color = argb_to_rgb(bot_px);

            let cell = Cell::from_char('▀')
                .with_fg(top_color)
                .with_bg(bot_color);

            buffer.set_raw(cx as u16, cy as u16, cell);
        }
    }
}

fn argb_to_rgb(px: u32) -> PackedRgba {
    let r = ((px >> 16) & 0xFF) as u8;
    let g = ((px >> 8) & 0xFF) as u8;
    let b = (px & 0xFF) as u8;
    PackedRgba::rgb(r, g, b)
}
