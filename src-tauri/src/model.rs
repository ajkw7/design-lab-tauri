//! The styles and the state of the visualiser, without any drawing.
//!
//! Ported from design-lab-iced. This file and `styles.rs` are the same in
//! design-lab-slint and design-lab-tauri; what differs is in `toolkit.rs`.

use crate::styles::{self, Edits, Library, SavedStyle};
use crate::toolkit::{SATURATE, SHADOW_UNDER_FILL};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self::from_rgb(1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::from_rgb(0.0, 0.0, 0.0);
    pub const TRANSPARENT: Self = Self::from_rgba(0.0, 0.0, 0.0, 0.0);

    pub const fn from_rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn from_rgb(r: f32, g: f32, b: f32) -> Self {
        Self::from_rgba(r, g, b, 1.0)
    }

    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgb(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
        )
    }

    pub fn into_rgba8(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a].map(|v| (v * 255.0).round() as u8)
    }

    fn relative_luminance(self) -> f32 {
        let linear = |u: f32| {
            if u < 0.04045 {
                u / 12.92
            } else {
                ((u + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// The WCAG contrast ratio.
    pub fn relative_contrast(self, other: Self) -> f32 {
        let (a, b) = (self.relative_luminance(), other.relative_luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

/// The names are also the ones in the saved styles file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Material {
    // Glass family
    UltraThin,
    Thin,
    Regular,
    Thick,
    Dark,
    Light,
    Clear,
    Frosted,
    Tinted,
    Neon,
    // Other design languages
    Soft,
    Brutal,
    Pop,
    Flat,
    Elevated,
    Clay,
    Terminal,
    // Native desktop
    MacOs,
    MacSidebar,
    Win11,
    Acrylic,
}

pub const MATERIALS: [(Material, &str); 21] = [
    (Material::UltraThin, "Ultra Thin"),
    (Material::Thin, "Thin"),
    (Material::Regular, "Regular"),
    (Material::Thick, "Thick"),
    (Material::Dark, "Dark"),
    (Material::Light, "Light"),
    (Material::Clear, "Clear"),
    (Material::Frosted, "Frosted"),
    (Material::Tinted, "Tinted"),
    (Material::Neon, "Neon"),
    (Material::Soft, "Neumorphic"),
    (Material::Brutal, "Brutalist"),
    (Material::Pop, "Brutal Pop"),
    (Material::Flat, "Flat"),
    (Material::Elevated, "Material"),
    (Material::Clay, "Clay"),
    (Material::Terminal, "Terminal"),
    (Material::MacOs, "macOS Window"),
    (Material::MacSidebar, "macOS Sidebar"),
    (Material::Win11, "Windows 11"),
    (Material::Acrylic, "Win Acrylic"),
];

/// Everything a surface needs to paint itself.
#[derive(Debug, Clone, Copy)]
pub struct GlassStyle {
    pub fill: Color,
    pub border: Color,
    pub border_w: f32,
    /// Fraction by which the fill is lightened for a specular sheen.
    pub highlight: f32,
    pub shadow: Color,
    pub shadow_blur: f32,
    pub shadow_x: f32,
    pub shadow_y: f32,
    pub radius: f32,
    /// Hue (degrees) the fill is pushed towards, and how far (0..1).
    pub tint_hue: f32,
    pub tint_amt: f32,
    /// Alpha of a white shadow cast the opposite way to the main one
    /// (neumorphism). 0 disables it.
    pub emboss: f32,
    /// Solid scene colour this style is designed for.
    pub scene: Option<Color>,
    /// Text colour inside panels of this style.
    pub fg: Option<Color>,
    /// Colour of primary buttons; falls back to a generic blue.
    pub accent: Option<Color>,
    /// Blur of what is behind the surface, as a standard deviation in pixels.
    pub backdrop_blur: f32,
}

pub fn rgb(hex: u32) -> Color {
    Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

impl GlassStyle {
    /// The painted result as CSS declarations.
    pub fn to_css(self, text: Color) -> String {
        let mut shadow = format!(
            "{:.1}px {:.1}px {:.1}px {}",
            self.shadow_x,
            self.shadow_y,
            self.shadow_blur,
            css_color(self.shadow)
        );
        if self.emboss > 0.0 {
            shadow += &format!(
                ", {:.1}px {:.1}px {:.1}px {}",
                -self.shadow_x,
                -self.shadow_y,
                self.shadow_blur,
                css_color(alpha(Color::WHITE, self.emboss))
            );
        }
        let filter = match self.backdrop_blur {
            blur if blur <= 0.0 => None,
            blur if SATURATE == 1.0 => Some(format!("blur({blur:.1}px)")),
            blur => Some(format!(
                "blur({blur:.1}px) saturate({:.0}%)",
                SATURATE * 100.0
            )),
        };
        // Safari and the macOS webview need the prefix before version 18.
        let blur = filter.map_or(String::new(), |filter| {
            format!("-webkit-backdrop-filter: {filter};\nbackdrop-filter: {filter};\n")
        });
        // The border replaces the fill, it is not painted on top of it.
        format!(
            "color: {};\nbackground: {};\nbackground-clip: padding-box;\nborder: {:.1}px solid {};\nborder-radius: {:.1}px;\nbox-shadow: {shadow};\n{blur}",
            css_color(text),
            css_color(tinted_fill(self)),
            self.border_w,
            css_color(self.border),
            self.radius,
        )
    }

    /// Every slider value, plus the two colours worked out from them:
    /// `background` (the fill with tint and highlight) and `text`.
    pub fn to_json(self, text: Color) -> String {
        let color = |c: Color| {
            let [r, g, b, a] = c.into_rgba8();
            format!("\"#{r:02x}{g:02x}{b:02x}{a:02x}\"")
        };
        let opt = |c: Option<Color>| c.map_or("null".into(), color);
        format!(
            "{{\n  \"background\": {},\n  \"text\": {},\n  \"fill\": {},\n  \"border\": {},\n  \"border_w\": {:.1},\n  \"highlight\": {:.2},\n  \"shadow\": {},\n  \"shadow_blur\": {:.1},\n  \"shadow_x\": {:.1},\n  \"shadow_y\": {:.1},\n  \"radius\": {:.1},\n  \"tint_hue\": {:.0},\n  \"tint_amt\": {:.2},\n  \"emboss\": {:.2},\n  \"backdrop_blur\": {:.1},\n  \"scene\": {},\n  \"fg\": {},\n  \"accent\": {}\n}}\n",
            color(tinted_fill(self)),
            color(text),
            color(self.fill),
            color(self.border),
            self.border_w,
            self.highlight,
            color(self.shadow),
            self.shadow_blur,
            self.shadow_x,
            self.shadow_y,
            self.radius,
            self.tint_hue,
            self.tint_amt,
            self.emboss,
            self.backdrop_blur,
            opt(self.scene),
            opt(self.fg),
            opt(self.accent),
        )
    }
}

pub fn css_color(c: Color) -> String {
    let [r, g, b, _] = c.into_rgba8();
    format!("rgba({r}, {g}, {b}, {:.2})", c.a)
}

pub fn base_style() -> GlassStyle {
    GlassStyle {
        fill: Color::TRANSPARENT,
        border: Color::TRANSPARENT,
        border_w: 1.0,
        highlight: 0.0,
        shadow: Color::TRANSPARENT,
        shadow_blur: 0.0,
        shadow_x: 0.0,
        shadow_y: 0.0,
        radius: 12.0,
        tint_hue: 0.0,
        tint_amt: 0.0,
        emboss: 0.0,
        scene: None,
        fg: None,
        accent: None,
        backdrop_blur: 0.0,
    }
}

impl Material {
    #[cfg(test)]
    pub fn is_glass(self) -> bool {
        MATERIALS[..10].iter().any(|&(m, _)| m == self)
    }

    pub fn style(self, dark: bool) -> GlassStyle {
        GlassStyle {
            backdrop_blur: self.backdrop_blur(),
            ..self.paint(dark)
        }
    }

    /// Opaque and nearly opaque styles have nothing to blur.
    fn backdrop_blur(self) -> f32 {
        match self {
            Material::UltraThin => 12.0,
            Material::Thin | Material::Neon => 16.0,
            Material::Regular | Material::Tinted => 20.0,
            Material::Thick => 24.0,
            Material::Dark | Material::Light => 22.0,
            Material::Clear => 4.0,
            Material::Frosted => 40.0,
            Material::MacSidebar | Material::Acrylic => 30.0,
            _ => 0.0,
        }
    }

    // Kept by hand: the presets read as a table.
    #[rustfmt::skip]
    fn paint(self, dark: bool) -> GlassStyle {
        let base = if dark { rgb(0x14151a) } else { rgb(0xfafafc) };
        let white = Color::WHITE;
        let pick = |d: f32, l: f32| if dark { d } else { l };
        let pickc = |d: u32, l: u32| if dark { rgb(d) } else { rgb(l) };
        let shade = |a: f32| Color::from_rgba(0.0, 0.0, 0.0, a);
        let glass = |fill_a, border_a, highlight, shadow_a, blur, y, radius| GlassStyle {
            fill: alpha(base, fill_a),
            border: alpha(white, border_a),
            highlight,
            shadow: shade(shadow_a),
            shadow_blur: blur,
            shadow_y: y,
            radius,
            ..base_style()
        };
        match self {
            Material::UltraThin => glass(pick(0.12, 0.35), pick(0.10, 0.55), 0.14, 0.19, 10.0, 2.0, 16.0),
            Material::Thin => glass(pick(0.22, 0.48), pick(0.14, 0.65), 0.18, 0.25, 14.0, 3.0, 18.0),
            Material::Regular => glass(pick(0.36, 0.62), pick(0.18, 0.72), 0.22, 0.31, 18.0, 5.0, 20.0),
            Material::Thick => glass(pick(0.58, 0.80), pick(0.22, 0.78), 0.26, 0.38, 22.0, 6.0, 20.0),
            Material::Dark => GlassStyle {
                fill: alpha(rgb(0x14151a), 0.58),
                fg: Some(Color::WHITE),
                ..glass(0.58, 0.16, 0.20, 0.38, 20.0, 6.0, 20.0)
            },
            Material::Light => GlassStyle {
                fill: alpha(rgb(0xfafafc), 0.72),
                fg: Some(rgb(0x14151a)),
                ..glass(0.72, 0.85, 0.30, 0.19, 20.0, 6.0, 20.0)
            },
            Material::Clear => glass(pick(0.04, 0.12), pick(0.30, 0.90), 0.10, 0.10, 8.0, 1.0, 24.0),
            Material::Frosted => glass(pick(0.72, 0.88), pick(0.10, 0.50), 0.35, 0.30, 28.0, 10.0, 14.0),
            Material::Tinted => GlassStyle {
                tint_hue: 270.0,
                tint_amt: 0.45,
                ..glass(pick(0.45, 0.55), pick(0.25, 0.70), 0.22, 0.30, 18.0, 5.0, 22.0)
            },
            Material::Neon => GlassStyle {
                fill: alpha(rgb(0x05060a), 0.62),
                border: alpha(hsl(180.0, 1.0, 0.6), 0.85),
                shadow: alpha(hsl(180.0, 1.0, 0.5), 0.55),
                tint_hue: 180.0,
                tint_amt: 0.10,
                ..glass(0.62, 0.85, 0.08, 0.55, 26.0, 0.0, 10.0)
            },

            // Soft UI: opaque surface the same colour as the scene, lit from
            // the top-left by a pair of opposed shadows.
            Material::Soft => {
                let c = pickc(0x2b2e33, 0xe0e5ec);
                GlassStyle {
                    fill: c,
                    border_w: 0.0,
                    shadow: if dark { shade(0.60) } else { alpha(rgb(0xa3b1c6), 0.90) },
                    shadow_blur: 16.0,
                    shadow_x: 8.0,
                    shadow_y: 8.0,
                    radius: 22.0,
                    emboss: pick(0.07, 0.95),
                    scene: Some(c),
                    ..base_style()
                }
            }
            // Brutalism: flat saturated fill, thick border, hard shadow.
            Material::Brutal | Material::Pop => {
                let ink = pickc(0xf4efe4, 0x111111);
                GlassStyle {
                    fill: if self == Material::Brutal { rgb(0xffe14d) } else { rgb(0xff6bb5) },
                    border: ink,
                    border_w: 3.0,
                    shadow: ink,
                    shadow_x: 7.0,
                    shadow_y: 7.0,
                    radius: 0.0,
                    scene: Some(pickc(0x161616, 0xf4efe4)),
                    fg: Some(rgb(0x111111)),
                    ..base_style()
                }
            }
            // Flat: solid fill, hairline border, no shadow.
            Material::Flat => GlassStyle {
                fill: pickc(0x23252d, 0xffffff),
                border: if dark { alpha(white, 0.10) } else { shade(0.10) },
                radius: 10.0,
                scene: Some(pickc(0x16171c, 0xf3f4f7)),
                ..base_style()
            },
            // Material-style elevation: opaque card, soft ambient shadow.
            Material::Elevated => GlassStyle {
                fill: pickc(0x2d3038, 0xffffff),
                border_w: 0.0,
                shadow: shade(pick(0.55, 0.28)),
                shadow_blur: 16.0,
                shadow_y: 6.0,
                radius: 6.0,
                scene: Some(pickc(0x121317, 0xeceff1)),
                ..base_style()
            },
            // Clay: pastel, very round, puffy highlight plus coloured shadow.
            Material::Clay => GlassStyle {
                fill: pickc(0x6c5b9e, 0xffd6e8),
                border: alpha(white, 0.55),
                border_w: 2.0,
                shadow: if dark { shade(0.50) } else { alpha(rgb(0xb05a8a), 0.45) },
                shadow_blur: 22.0,
                shadow_x: 6.0,
                shadow_y: 6.0,
                radius: 36.0,
                emboss: pick(0.10, 0.70),
                scene: Some(pickc(0x2a2440, 0xf6e9f2)),
                ..base_style()
            },
            // macOS window: near-opaque system grey, hairline edge, large soft
            // window shadow, 10px corners.
            Material::MacOs => GlassStyle {
                fill: alpha(pickc(0x28282b, 0xececee), 0.94),
                border: if dark { alpha(white, 0.14) } else { shade(0.14) },
                highlight: 0.03,
                shadow: shade(pick(0.60, 0.32)),
                shadow_blur: 44.0,
                shadow_y: 22.0,
                radius: 10.0,
                accent: Some(rgb(0x0a84ff)),
                ..base_style()
            },
            // macOS sidebar: the same window but with vibrancy, so the
            // wallpaper shows through.
            Material::MacSidebar => GlassStyle {
                fill: alpha(pickc(0x1e1e21, 0xe4e4e8), 0.62),
                border: if dark { alpha(white, 0.10) } else { shade(0.10) },
                highlight: 0.05,
                shadow: shade(pick(0.55, 0.28)),
                shadow_blur: 40.0,
                shadow_y: 18.0,
                radius: 10.0,
                accent: Some(rgb(0x0a84ff)),
                ..base_style()
            },
            // Windows 11 Mica: dark grey surface, hairline edge, 8px corners,
            // teal-blue accent.
            Material::Win11 => GlassStyle {
                fill: alpha(pickc(0x202020, 0xf3f3f3), 0.97),
                border: if dark { alpha(white, 0.09) } else { shade(0.10) },
                highlight: 0.02,
                shadow: shade(pick(0.55, 0.30)),
                shadow_blur: 32.0,
                shadow_y: 12.0,
                radius: 8.0,
                accent: Some(rgb(0x1b6a82)),
                ..base_style()
            },
            // Windows 11 Acrylic: translucent flyout / menu material.
            Material::Acrylic => GlassStyle {
                fill: alpha(pickc(0x2c2c2c, 0xf3f3f3), 0.70),
                border: if dark { alpha(white, 0.12) } else { shade(0.10) },
                highlight: 0.04,
                shadow: shade(pick(0.50, 0.26)),
                shadow_blur: 24.0,
                shadow_y: 8.0,
                radius: 8.0,
                accent: Some(rgb(0x1b6a82)),
                ..base_style()
            },
            // Terminal: near-black, phosphor-green border, glow, square.
            Material::Terminal => {
                let green = rgb(0x33ff66);
                GlassStyle {
                    fill: alpha(rgb(0x03100a), 0.94),
                    border: green,
                    border_w: 2.0,
                    shadow: alpha(green, 0.5),
                    shadow_blur: 14.0,
                    radius: 0.0,
                    scene: Some(Color::BLACK),
                    fg: Some(green),
                    ..base_style()
                }
            }
        }
    }
}

/// Black or white, whichever reads better on `bg`.
pub fn contrast_text(bg: Color) -> Color {
    let luma = 0.299 * bg.r + 0.587 * bg.g + 0.114 * bg.b;
    if luma > 0.6 {
        rgb(0x111111)
    } else {
        Color::WHITE
    }
}

/// Text colour on light surfaces when the style has none of its own.
pub const INK: Color = Color {
    r: 20.0 / 255.0,
    g: 21.0 / 255.0,
    b: 26.0 / 255.0,
    a: 1.0,
};

/// WCAG AA for body text.
pub const AA: f32 = 4.5;

/// `top` painted over an opaque `under`. sRGB values are blended directly.
pub fn over(top: Color, under: Color) -> Color {
    let mix = |t: f32, u: f32| t * top.a + u * (1.0 - top.a);
    Color::from_rgb(
        mix(top.r, under.r),
        mix(top.g, under.g),
        mix(top.b, under.b),
    )
}

/// The lowest WCAG contrast ratio of `text` on `fill` over any `scene` colour.
pub fn worst_contrast(text: Color, fill: Color, scene: &[Color]) -> f32 {
    scene
        .iter()
        .map(|&under| text.relative_contrast(over(fill, under)))
        .fold(21.0, f32::min)
}

/// The text colour for `fill` over `scene`, and its worst contrast ratio.
/// A style's own colour is kept while it meets AA; otherwise the most
/// readable of it, white and dark ink wins.
pub fn readable_text(own: Option<Color>, fill: Color, scene: &[Color]) -> (Color, f32) {
    let rate = |c: Color| (c, worst_contrast(c, fill, scene));
    if let Some(kept) = own.map(rate).filter(|&(_, ratio)| ratio >= AA) {
        return kept;
    }
    let best = if rate(INK).1 > rate(Color::WHITE).1 {
        rate(INK)
    } else {
        rate(Color::WHITE)
    };
    own.map(rate)
        .filter(|kept| kept.1 >= best.1)
        .unwrap_or(best)
}

/// A contrast ratio with the WCAG level it reaches. Rounded down, so it
/// never shows a limit that was missed.
pub fn contrast_label(ratio: f32) -> String {
    let level = if ratio >= 7.0 {
        "AAA"
    } else if ratio >= AA {
        "AA"
    } else if ratio >= 3.0 {
        "AA for large text only"
    } else {
        "below AA"
    };
    format!("{:.2}:1 ({level})", (ratio * 100.0).floor() / 100.0)
}

pub const DEFAULT_ACCENT: Color = Color {
    r: 0.38,
    g: 0.45,
    b: 0.98,
    a: 1.0,
};

/// Lighten a colour towards white, keeping its alpha.
pub fn brighter(c: Color, amount: f32) -> Color {
    Color {
        r: c.r + (1.0 - c.r) * amount,
        g: c.g + (1.0 - c.g) * amount,
        b: c.b + (1.0 - c.b) * amount,
        a: c.a,
    }
}

pub fn tinted_fill(style: GlassStyle) -> Color {
    let t = hsl(style.tint_hue, 0.8, 0.55);
    let a = style.tint_amt.clamp(0.0, 1.0);
    let mixed = Color {
        r: style.fill.r + (t.r - style.fill.r) * a,
        g: style.fill.g + (t.g - style.fill.g) * a,
        b: style.fill.b + (t.b - style.fill.b) * a,
        a: style.fill.a,
    };
    brighter(mixed, style.highlight * 0.25)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Backdrop {
    Cards,
    Orbs,
    Stripes,
    Solid,
    /// The backdrop the operating system draws behind the window.
    Native,
}

/// The names are also the ones in the saved styles file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Param {
    Opacity,
    Border,
    BorderW,
    Highlight,
    ShadowAlpha,
    ShadowBlur,
    ShadowX,
    ShadowY,
    Radius,
    Emboss,
    TintHue,
    TintAmt,
    BackdropBlur,
}

/// Every slider in panel order, with its label and step.
pub const SLIDERS: [(Param, &str, f32); 13] = [
    (Param::Opacity, "Opacity", 0.01),
    (Param::Border, "Border", 0.01),
    (Param::BorderW, "Border px", 0.5),
    (Param::Highlight, "Highlight", 0.01),
    (Param::Radius, "Radius", 1.0),
    (Param::ShadowAlpha, "Shadow", 0.01),
    (Param::ShadowBlur, "Blur", 1.0),
    (Param::ShadowX, "Offset X", 1.0),
    (Param::ShadowY, "Offset Y", 1.0),
    (Param::Emboss, "Emboss", 0.01),
    (Param::TintHue, "Tint hue", 1.0),
    (Param::TintAmt, "Tint amt", 0.01),
    (Param::BackdropBlur, "Backdrop", 1.0),
];

impl Param {
    pub fn range(self) -> std::ops::RangeInclusive<f32> {
        match self {
            Param::Opacity
            | Param::Border
            | Param::Highlight
            | Param::ShadowAlpha
            | Param::Emboss
            | Param::TintAmt => 0.0..=1.0,
            Param::BorderW => 0.0..=8.0,
            Param::Radius => 0.0..=48.0,
            Param::ShadowBlur | Param::BackdropBlur => 0.0..=60.0,
            Param::ShadowX | Param::ShadowY => 0.0..=30.0,
            Param::TintHue => 0.0..=359.0,
        }
    }
}

impl GlassStyle {
    pub fn param(&mut self, param: Param) -> &mut f32 {
        match param {
            Param::Opacity => &mut self.fill.a,
            Param::Border => &mut self.border.a,
            Param::BorderW => &mut self.border_w,
            Param::Highlight => &mut self.highlight,
            Param::ShadowAlpha => &mut self.shadow.a,
            Param::ShadowBlur => &mut self.shadow_blur,
            Param::ShadowX => &mut self.shadow_x,
            Param::ShadowY => &mut self.shadow_y,
            Param::Radius => &mut self.radius,
            Param::Emboss => &mut self.emboss,
            Param::TintHue => &mut self.tint_hue,
            Param::TintAmt => &mut self.tint_amt,
            Param::BackdropBlur => &mut self.backdrop_blur,
        }
    }

    /// The sliders on which this style differs from `preset`.
    pub fn edits_from(mut self, mut preset: GlassStyle) -> Edits {
        SLIDERS
            .iter()
            .map(|&(param, ..)| (param, *self.param(param)))
            .filter(|&(param, value)| value != *preset.param(param))
            .collect()
    }

    pub fn with_edits(mut self, edits: &Edits) -> Self {
        for (&param, &value) in edits {
            *self.param(param) = value;
        }
        self
    }
}

/// The longest name a saved style can have, in characters.
pub const MAX_STYLE_NAME: usize = 32;

pub const HUES: [f32; 6] = [260.0, 200.0, 160.0, 20.0, 320.0, 40.0];

pub fn plain_scene(dark: bool) -> Color {
    if dark {
        rgb(0x101116)
    } else {
        rgb(0xf0f2f8)
    }
}

/// Background colour of a scene.
pub fn scene_base(kind: Backdrop, dark: bool, solid: Color) -> Color {
    if kind == Backdrop::Solid {
        solid
    } else {
        plain_scene(dark)
    }
}

/// Colour of the moving shapes with the given hue.
pub fn scene_shape(hue: f32, dark: bool) -> Color {
    let (sat, light) = if dark { (0.65, 0.45) } else { (0.75, 0.72) };
    hsl(hue, sat, light)
}

/// Every colour a scene can put behind a panel.
pub fn scene_colors(kind: Backdrop, dark: bool, solid: Color) -> Vec<Color> {
    let mut colors = vec![scene_base(kind, dark, solid)];
    if kind != Backdrop::Solid {
        colors.extend(HUES.map(|hue| scene_shape(hue, dark)));
    }
    colors
}

pub fn hsl(h: f32, s: f32, l: f32) -> Color {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    Color::from_rgb(r + m, g + m, b + m)
}

/// The CSS `saturate()` filter.
fn saturate(c: Color, amount: f32) -> Color {
    let grey = 0.213 * c.r + 0.715 * c.g + 0.072 * c.b;
    let push = |v: f32| (grey + (v - grey) * amount).clamp(0.0, 1.0);
    Color {
        r: push(c.r),
        g: push(c.g),
        b: push(c.b),
        a: c.a,
    }
}

/// The opacity of each of the two equal layers an embossed panel is painted
/// with where a surface has only one shadow. Together they are as opaque as
/// the fill.
pub fn layer_alpha(fill_alpha: f32) -> f32 {
    1.0 - (1.0 - fill_alpha).max(0.0).sqrt()
}

/// What a panel can look like behind its text, over any `scene` colour.
fn painted(style: GlassStyle, scene: &[Color]) -> Vec<Color> {
    let mut seen = scene.to_vec();
    if style.backdrop_blur > 0.0 {
        // A blur also mixes neighbouring colours.
        for (i, &a) in scene.iter().enumerate() {
            seen.extend(scene[i + 1..].iter().map(|&b| over(alpha(a, 0.5), b)));
        }
        seen.iter_mut().for_each(|c| *c = saturate(*c, SATURATE));
    }
    let fill = tinted_fill(style);
    let paint = |seen: &mut Vec<Color>, layer: Color, shadow: Color| {
        if SHADOW_UNDER_FILL {
            // The offset leaves an edge without shadow, so count both.
            let shadow = alpha(shadow, shadow.a * layer.a);
            let shaded: Vec<Color> = seen.iter().map(|&c| over(shadow, c)).collect();
            seen.extend(shaded);
        }
        seen.iter_mut().for_each(|c| *c = over(layer, *c));
    };
    if SHADOW_UNDER_FILL && style.emboss > 0.0 {
        let layer = alpha(fill, layer_alpha(fill.a));
        paint(&mut seen, layer, alpha(Color::WHITE, style.emboss));
        paint(&mut seen, layer, style.shadow);
    } else {
        paint(&mut seen, fill, style.shadow);
    }
    seen
}

/// Everything a button needs to paint itself.
#[derive(Debug, Clone, Copy)]
pub struct ButtonStyle {
    pub fill: Color,
    pub fill_hover: Color,
    pub label: Color,
    pub label_hover: Color,
    pub border: Color,
    pub border_w: f32,
    pub radius: f32,
    pub shadow: Color,
    pub shadow_blur: f32,
    pub shadow_x: f32,
    pub shadow_y: f32,
}

/// A button in `st`'s language. `text` is the label colour.
pub fn button_style(st: GlassStyle, text: Color, primary: bool) -> ButtonStyle {
    let fill = tinted_fill(st);
    let (normal, hover) = if primary {
        // The style's own accent, else its ink colour (so brutalist is
        // black-on-yellow inverted and terminal is solid green), else a
        // generic blue. The label is picked for contrast.
        let accent = st.accent.or(st.fg).unwrap_or(DEFAULT_ACCENT);
        let look = |c: Color| (alpha(c, fill.a.max(0.75)), contrast_text(c));
        (look(accent), look(brighter(accent, 0.12)))
    } else {
        ((fill, text), (brighter(fill, 0.2), text))
    };
    ButtonStyle {
        fill: normal.0,
        fill_hover: hover.0,
        label: normal.1,
        label_hover: hover.1,
        border: st.border,
        border_w: st.border_w,
        radius: st.radius.min(12.0),
        shadow: st.shadow,
        shadow_blur: st.shadow_blur * 0.4,
        shadow_x: st.shadow_x * 0.4,
        shadow_y: st.shadow_y * 0.4,
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Message {
    ToggleTheme,
    Select(Material),
    Backdrop(Backdrop),
    Set(Param, f32),
    Reset,
    /// The export with this index is on the clipboard.
    Copied(usize),
    StyleName(String),
    SaveStyle,
    LoadStyle(usize),
    DeleteStyle(usize),
}

pub struct App {
    pub dark: bool,
    pub selected: Material,
    /// The live, slider-editable style. Picking a preset overwrites it.
    pub custom: GlassStyle,
    pub backdrop: Backdrop,
    /// The operating system draws a backdrop behind the window.
    pub native: bool,
    /// The last export copied, while the style has not changed since.
    pub copied: Option<usize>,
    pub library: Library,
    pub style_name: String,
}

impl App {
    pub fn new() -> Self {
        Self {
            dark: true,
            selected: Material::Regular,
            custom: Material::Regular.style(true),
            backdrop: Backdrop::Cards,
            native: false,
            copied: None,
            library: Library::default(),
            style_name: String::new(),
        }
    }

    /// The app with the user's saved styles.
    pub fn open() -> Self {
        Self {
            library: Library::open(styles::default_path()),
            ..Self::new()
        }
    }

    /// The slider edits on top of the selected preset.
    pub fn edits(&self) -> Edits {
        self.custom.edits_from(self.selected.style(self.dark))
    }

    /// Load a preset, and move the backdrop to something it looks right on:
    /// non-glass styles want a solid scene, glass wants something behind it.
    fn load(&mut self, m: Material) {
        self.selected = m;
        self.custom = m.style(self.dark);
        if self.custom.scene.is_some() {
            self.backdrop = Backdrop::Solid;
        } else if self.backdrop == Backdrop::Solid {
            self.backdrop = if self.native {
                Backdrop::Native
            } else {
                Backdrop::Cards
            };
        }
    }

    pub fn update(&mut self, message: Message) {
        // Any edit makes the copied export stale.
        if !matches!(
            message,
            Message::StyleName(_) | Message::SaveStyle | Message::DeleteStyle(_)
        ) {
            self.copied = None;
        }
        match message {
            Message::ToggleTheme => {
                let edits = self.edits();
                self.dark = !self.dark;
                self.custom = self.selected.style(self.dark).with_edits(&edits);
            }
            Message::Select(m) => self.load(m),
            Message::Reset => self.custom = self.selected.style(self.dark),
            Message::Backdrop(Backdrop::Native) if !self.native => {}
            Message::Backdrop(b) => self.backdrop = b,
            Message::Set(param, value) => *self.custom.param(param) = value,
            Message::Copied(export) => self.copied = Some(export),
            Message::StyleName(name) => {
                self.style_name = name.chars().take(MAX_STYLE_NAME).collect()
            }
            Message::SaveStyle => {
                let name = self.style_name.trim().to_owned();
                if !name.is_empty() {
                    let style = SavedStyle {
                        name,
                        preset: self.selected,
                        edits: self.edits(),
                    };
                    self.library.save(style);
                }
            }
            Message::LoadStyle(index) => {
                if let Some(style) = self.library.styles.get(index).cloned() {
                    self.load(style.preset);
                    self.custom = self.custom.with_edits(&style.edits);
                    // Ready to be tweaked and saved again.
                    self.style_name = style.name;
                }
            }
            Message::DeleteStyle(index) => {
                if let Some(style) = self.library.styles.get(index).cloned() {
                    self.library.delete(&style.name);
                }
            }
        }
    }

    /// Text colour outside the preview.
    pub fn ink(&self) -> Color {
        if self.dark {
            Color::WHITE
        } else {
            INK
        }
    }

    /// Scene colour behind the live style when the backdrop is solid.
    pub fn solid(&self) -> Color {
        self.custom.scene.unwrap_or(plain_scene(self.dark))
    }

    /// Text colour on the live style, and its worst contrast ratio over
    /// everything the current backdrop can put behind it.
    pub fn panel_text(&self) -> (Color, f32) {
        let scene = if self.backdrop == Backdrop::Native {
            // Unknown, but the system tints it to the theme.
            vec![plain_scene(self.dark)]
        } else {
            scene_colors(self.backdrop, self.dark, self.solid())
        };
        readable_text(
            self.custom.fg,
            Color::TRANSPARENT,
            &painted(self.custom, &scene),
        )
    }

    pub fn contrast_note(&self) -> String {
        if self.backdrop == Backdrop::Native {
            return "text contrast is not measured over the native backdrop".into();
        }
        let ratio = contrast_label(self.panel_text().1);
        format!("text contrast {ratio}, at its lowest over this backdrop")
    }

    /// The numbers under the preview text.
    pub fn facts(&self) -> String {
        let c = self.custom;
        format!(
            "fill a={:.2}  border {:.0}px  radius={:.0}  shadow ({:.0},{:.0}) blur {:.0}  emboss {:.2}  backdrop blur {:.0}",
            c.fill.a, c.border_w, c.radius, c.shadow_x, c.shadow_y, c.shadow_blur, c.emboss, c.backdrop_blur
        )
    }

    /// Whether the name typed is that of a saved style.
    pub fn name_taken(&self) -> bool {
        self.library
            .styles
            .iter()
            .any(|style| style.name == self.style_name.trim())
    }

    /// Whether `style` is what the preview shows.
    pub fn shows(&self, style: &SavedStyle) -> bool {
        style.preset == self.selected && style.edits == self.edits()
    }

    #[cfg(test)]
    fn animated(&self) -> bool {
        !matches!(self.backdrop, Backdrop::Solid | Backdrop::Native)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thicker_materials_are_more_opaque() {
        for dark in [true, false] {
            let a: Vec<f32> = [
                Material::UltraThin,
                Material::Thin,
                Material::Regular,
                Material::Thick,
            ]
            .iter()
            .map(|m| m.style(dark).fill.a)
            .collect();
            assert!(a.windows(2).all(|w| w[0] < w[1]));
        }
    }

    #[test]
    fn light_appearance_needs_more_coverage() {
        for (m, _) in &MATERIALS[..4] {
            assert!(m.style(false).fill.a > m.style(true).fill.a);
        }
    }

    #[test]
    fn hsl_primaries() {
        let r = hsl(0.0, 1.0, 0.5);
        assert!((r.r - 1.0).abs() < 1e-6 && r.g < 1e-6 && r.b < 1e-6);
    }

    #[test]
    fn glass_family_is_the_first_ten_and_has_no_solid_scene() {
        for dark in [true, false] {
            for (m, _) in &MATERIALS {
                assert!(!m.is_glass() || m.style(dark).scene.is_none());
            }
        }
    }

    #[test]
    fn selecting_a_non_glass_style_switches_to_solid_and_back() {
        let mut app = App::new();
        app.update(Message::Select(Material::Brutal));
        assert_eq!(app.backdrop, Backdrop::Solid);
        app.update(Message::Select(Material::Thin));
        assert_eq!(app.backdrop, Backdrop::Cards);
    }

    #[test]
    fn primary_label_contrasts_with_its_fill() {
        for dark in [true, false] {
            for (m, _) in &MATERIALS {
                let st = m.style(dark);
                let acc = st.accent.or(st.fg).unwrap_or(DEFAULT_ACCENT);
                let label = contrast_text(acc);
                let l = |c: Color| 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
                assert!((l(acc) - l(label)).abs() > 0.3, "{m:?} dark={dark}");
            }
        }
    }

    #[test]
    fn solid_backdrop_stops_the_animation_clock() {
        let mut app = App::new();
        app.update(Message::Backdrop(Backdrop::Solid));
        assert!(!app.animated());
        app.update(Message::Backdrop(Backdrop::Orbs));
        assert!(app.animated());
    }

    #[test]
    fn copied_flag_clears_on_edit() {
        let mut app = App::new();
        app.update(Message::Copied(1));
        assert_eq!(app.copied, Some(1));
        app.update(Message::Set(Param::Radius, 3.0));
        assert_eq!(app.copied, None);
    }

    #[test]
    fn slider_edits_survive_a_theme_switch() {
        let mut app = App::new();
        app.update(Message::Set(Param::Radius, 3.0));
        app.update(Message::Set(Param::Opacity, 0.9));
        app.update(Message::ToggleTheme);
        let light = Material::Regular.style(false);
        assert_eq!((app.custom.radius, app.custom.fill.a), (3.0, 0.9));
        // What was not edited still follows the theme.
        assert_eq!(app.custom.border.a, light.border.a);
        assert_eq!(app.custom.fill.r, light.fill.r);

        app.update(Message::ToggleTheme);
        assert_eq!(
            app.edits(),
            Edits::from([(Param::Opacity, 0.9), (Param::Radius, 3.0)])
        );
        app.update(Message::Reset);
        assert!(app.edits().is_empty());
    }

    #[test]
    fn every_preset_fits_its_sliders() {
        for dark in [true, false] {
            for (m, _) in &MATERIALS {
                for (param, ..) in SLIDERS {
                    let value = *m.style(dark).param(param);
                    assert!(param.range().contains(&value), "{m:?} {param:?} {value}");
                }
            }
        }
    }

    #[test]
    fn a_saved_style_loads_in_the_next_session_in_either_theme() {
        let dir = std::env::temp_dir().join(format!("design_lab_app_{}", std::process::id()));
        let open = || App {
            library: Library::open(Some(dir.join("styles.json"))),
            ..App::new()
        };
        let mut app = open();
        app.update(Message::SaveStyle);
        assert!(app.library.styles.is_empty(), "a style needs a name");

        app.update(Message::Select(Material::Clay));
        app.update(Message::Set(Param::Radius, 5.0));
        app.update(Message::StyleName(" Soft card ".into()));
        app.update(Message::SaveStyle);

        let mut next = open();
        next.update(Message::ToggleTheme);
        next.update(Message::LoadStyle(0));
        assert_eq!(next.style_name, "Soft card");
        assert_eq!(
            (next.selected, next.backdrop),
            (Material::Clay, Backdrop::Solid)
        );
        assert_eq!(next.custom.radius, 5.0);
        assert_eq!(next.custom.fill, Material::Clay.style(false).fill);

        next.update(Message::DeleteStyle(0));
        assert!(open().library.styles.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A light clay panel at half opacity: embossed, translucent, tinted.
    fn sample() -> App {
        let mut app = App::new();
        app.update(Message::ToggleTheme);
        app.update(Message::Select(Material::Clay));
        app.update(Message::Set(Param::Opacity, 0.5));
        app.update(Message::Set(Param::TintAmt, 0.25));
        app
    }

    #[test]
    fn contrast_uses_the_blended_fill_and_the_worst_scene_colour() {
        let black = Color::BLACK;
        let white = Color::WHITE;
        assert!((worst_contrast(white, black, &[white]) - 21.0).abs() < 0.01);
        // The usual example of a grey that just passes AA on white.
        assert!((worst_contrast(rgb(0x767676), white, &[black]) - 4.54).abs() < 0.01);
        // Half-transparent white over black is mid grey, not white.
        let half = worst_contrast(black, alpha(white, 0.5), &[black]);
        assert!((half - 5.28).abs() < 0.01, "{half}");
        assert_eq!(
            half,
            worst_contrast(black, alpha(white, 0.5), &[white, black])
        );

        assert_eq!(contrast_label(4.499), "4.49:1 (AA for large text only)");
        assert_eq!(contrast_label(4.5), "4.50:1 (AA)");
    }

    #[test]
    fn text_colour_follows_the_blended_fill() {
        let scene = [rgb(0x101116)];
        let fill = |a| alpha(Color::WHITE, a);
        assert_eq!(readable_text(None, fill(0.0), &scene).0, Color::WHITE);
        assert_eq!(readable_text(None, fill(1.0), &scene).0, INK);
        // A style's own colour stays while it is readable.
        let green = rgb(0x33ff66);
        assert_eq!(readable_text(Some(green), fill(0.0), &scene).0, green);
        assert_eq!(readable_text(Some(green), fill(1.0), &scene).0, INK);
    }

    #[test]
    fn styles_with_their_own_scene_meet_aa() {
        for dark in [true, false] {
            for (m, _) in &MATERIALS {
                let mut app = App::new();
                if !dark {
                    app.update(Message::ToggleTheme);
                }
                app.update(Message::Select(*m));
                let (_, ratio) = app.panel_text();
                assert!(
                    app.custom.scene.is_none() || ratio >= AA,
                    "{m:?} dark={dark}: {ratio}"
                );
            }
        }
    }

    #[test]
    fn forced_dark_and_light_glass_keep_readable_fg() {
        let luma = |c: Color| 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
        let dark_in_light = Material::Dark.style(false);
        assert!(luma(dark_in_light.fg.expect("Dark sets fg")) > 0.7);
        let light_in_dark = Material::Light.style(true);
        assert!(luma(light_in_dark.fg.expect("Light sets fg")) < 0.3);
    }

    #[test]
    fn css_and_json_exports_carry_the_live_style() {
        let mut app = App::new();
        app.update(Message::Select(Material::Brutal));
        let text = app.panel_text().0;
        assert_eq!(
            app.custom.to_css(text),
            "color: rgba(17, 17, 17, 1.00);\nbackground: rgba(255, 225, 77, 1.00);\nbackground-clip: padding-box;\nborder: 3.0px solid rgba(244, 239, 228, 1.00);\nborder-radius: 0.0px;\nbox-shadow: 7.0px 7.0px 0.0px rgba(244, 239, 228, 1.00);\n"
        );
        let json = app.custom.to_json(text);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["background"], "#ffe14dff");
        assert_eq!(value["text"], "#111111ff");
        assert_eq!(value["border_w"], 3.0);
        assert_eq!(value["backdrop_blur"], 0.0);
        assert!(value["accent"].is_null());

        // The emboss is a second shadow the other way.
        let css = sample().custom.to_css(INK);
        assert!(
            css.contains(", -6.0px -6.0px 22.0px rgba(255, 255, 255, 0.70);"),
            "{css}"
        );
        // Glass blurs what is behind it.
        let css = Material::Regular.style(true).to_css(INK);
        assert!(css.contains("\nbackdrop-filter: blur(20.0px)"), "{css}");
        // For Safari and the macOS webview before version 18.
        assert!(
            css.contains("\n-webkit-backdrop-filter: blur(20.0px)"),
            "{css}"
        );
    }

    #[test]
    fn the_two_layers_of_an_embossed_panel_add_up_to_its_fill() {
        for a in [0.0, 0.3, 0.94, 1.0] {
            let layer = alpha(Color::WHITE, layer_alpha(a));
            let both = over(layer, over(layer, Color::BLACK));
            assert!((both.r - a).abs() < 1e-5, "{a}: {both:?}");
        }
    }

    #[test]
    fn painted_colours_include_blur_mixes_only_when_there_is_blur() {
        let scene = [Color::BLACK, Color::WHITE];
        let mut style = base_style();
        assert!(painted(style, &scene).iter().all(|c| scene.contains(c)));
        style.backdrop_blur = 10.0;
        assert!(painted(style, &scene).contains(&Color::from_rgb(0.5, 0.5, 0.5)));
        // An opaque fill hides everything behind it.
        style.fill = Color::BLACK;
        style.shadow = Color::WHITE;
        assert!(painted(style, &scene).iter().all(|&c| c == Color::BLACK));
    }

    #[test]
    fn the_native_backdrop_needs_the_system_and_is_where_glass_returns_to() {
        let mut app = App::new();
        app.update(Message::Backdrop(Backdrop::Native));
        assert_eq!(app.backdrop, Backdrop::Cards);
        app.native = true;
        app.update(Message::Select(Material::Brutal));
        app.update(Message::Select(Material::Thin));
        assert_eq!(app.backdrop, Backdrop::Native);
        assert!(app.contrast_note().contains("not measured"));
    }
}
