//! ray.so's browserbase frame. Not ported yet: draws the default window.

use super::Look;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    super::rayso(theme, dark)
}
