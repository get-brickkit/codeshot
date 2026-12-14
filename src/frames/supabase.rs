//! ray.so's supabase frame: SupabaseFrame.module.css (the header it styles is never rendered).

use super::{Background, Look, hex};
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let (frame, border, window) = if dark { ("#121212", "#292929", "#171717") } else { ("#fcfcfc", "#dfdfdf", "#f8f8f8") };
    let s = &mut look.style;
    s.radius = 6.0;
    s.bar = 0.0;
    s.dot_r = 0.0;
    s.window = hex(window);
    // A 1px border inside the 16px editor padding, drawn as an inner ring.
    s.rings = vec![(-0.5, 1.0, hex(border))];
    s.shadows.clear();
    s.pad_top = 17.0;
    s.pad_x = 17.0;
    s.pad_bottom = 17.0;
    look.background = Background::Solid(hex(frame));
    look
}
