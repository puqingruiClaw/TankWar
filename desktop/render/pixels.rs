//! Small bitmap alphabet and drawing primitives shared by the arcade screens.
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSPoint, NSRect, NSSize};

pub(super) type Color = u32;
pub(super) const BG: Color = 0x101612;
pub(super) const PANEL: Color = 0x1b251e;
pub(super) const EDGE: Color = 0x38473a;
pub(super) const INK: Color = 0x10150f;
pub(super) const WHITE: Color = 0xf0f0dc;
pub(super) const SUB: Color = 0xa9bcaa;
pub(super) const YELLOW: Color = 0xffd357;
pub(super) const GREEN: Color = 0x9bd780;
pub(super) const RED: Color = 0xfa866b;

pub(super) struct Pixels<'a> {
    context: &'a CGContext,
    color: Option<Color>,
    spans: Vec<NSRect>,
}

pub(super) fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

impl<'a> Pixels<'a> {
    pub(super) fn new(context: &'a CGContext) -> Self {
        Self {
            context,
            color: None,
            spans: Vec::with_capacity(500),
        }
    }

    fn paint(&mut self, color: Color) {
        if self.color == Some(color) {
            return;
        }
        let component = |shift: u32| f64::from((color >> shift) & 255) / 255.;
        CGContext::set_rgb_fill_color(
            Some(self.context),
            component(16),
            component(8),
            component(0),
            1.,
        );
        self.color = Some(color);
    }

    pub(super) fn fill(&mut self, x: f64, y: f64, width: f64, height: f64, color: Color) {
        self.paint(color);
        CGContext::fill_rect(Some(self.context), rect(x, y, width, height));
    }

    pub(super) fn clipped(&mut self, bounds: NSRect, draw: impl FnOnce(&mut Self)) {
        CGContext::save_g_state(Some(self.context));
        CGContext::clip_to_rect(Some(self.context), bounds);
        let previous = self.color;
        draw(self);
        CGContext::restore_g_state(Some(self.context));
        self.color = previous;
    }

    pub(super) fn dim(&mut self, bounds: NSRect) {
        CGContext::set_rgb_fill_color(Some(self.context), 0.03, 0.05, 0.04, 0.77);
        CGContext::fill_rect(Some(self.context), bounds);
        self.color = None;
    }

    pub(super) fn span(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.spans.push(rect(x, y, width, height));
    }

    pub(super) fn flush(&mut self, color: Color) {
        if self.spans.is_empty() {
            return;
        }
        self.paint(color);
        // SAFETY: the slice is contiguous and valid for the duration of the call.
        unsafe { CGContext::fill_rects(Some(self.context), self.spans.as_ptr(), self.spans.len()) };
        self.spans.clear();
    }

    pub(super) fn text(&mut self, x: f64, y: f64, scale: f64, value: &str, color: Color) {
        for (i, ch) in value.bytes().enumerate() {
            let left = x + i as f64 * 6. * scale;
            for (row, pattern) in glyph(ch.to_ascii_uppercase()).into_iter().enumerate() {
                let mut col = 0;
                while col < 5 {
                    if pattern & (16 >> col) == 0 {
                        col += 1;
                        continue;
                    }
                    let start = col;
                    while col < 5 && pattern & (16 >> col) != 0 {
                        col += 1;
                    }
                    self.span(
                        left + f64::from(start) * scale,
                        y + row as f64 * scale,
                        f64::from(col - start) * scale,
                        scale,
                    );
                }
            }
        }
        self.flush(color);
    }

    pub(super) fn centered(&mut self, center: f64, y: f64, scale: f64, value: &str, color: Color) {
        self.text(
            (center - width(value, scale) / 2.).round(),
            y,
            scale,
            value,
            color,
        );
    }
    pub(super) fn right(&mut self, right: f64, y: f64, scale: f64, value: &str, color: Color) {
        self.text(right - width(value, scale), y, scale, value, color);
    }
}

pub(super) fn width(value: &str, scale: f64) -> f64 {
    (value.len() * 6).saturating_sub(1) as f64 * scale
}

// Five bits per row. Keeping the alphabet local makes the UI reproducible offline.
fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [31, 4, 4, 4, 4, 4, 31],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 27, 17],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'.' => [0, 0, 0, 0, 0, 0, 4],
        b':' => [0, 4, 0, 0, 4, 0, 0],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b'?' => [14, 17, 1, 2, 4, 0, 4],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'<' => [1, 2, 4, 8, 4, 2, 1],
        b'>' => [16, 8, 4, 2, 4, 8, 16],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'=' => [0, 0, 31, 0, 31, 0, 0],
        b',' => [0, 0, 0, 0, 0, 4, 8],
        b'\'' => [4, 4, 8, 0, 0, 0, 0],
        _ => [0; 7],
    }
}
