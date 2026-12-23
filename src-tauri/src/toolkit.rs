//! What this app does differently from its siblings.

/// The directory for saved styles.
pub const NAME: &str = "design-lab-tauri";

/// How much `backdrop-filter` saturates the blurred backdrop.
pub const SATURATE: f32 = 1.6;

/// CSS cuts a box shadow out under the box, so it never shows through.
pub const SHADOW_UNDER_FILL: bool = false;

use crate::model::Backdrop;

pub const BACKDROPS: [(Backdrop, &str); 4] = [
    (Backdrop::Cards, "Cards"),
    (Backdrop::Orbs, "Orbs"),
    (Backdrop::Stripes, "Stripes"),
    (Backdrop::Solid, "Solid"),
];
