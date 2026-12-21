use std::sync::OnceLock;

use rune::Color;

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub bg: Color,
    pub surface: Color,
    pub sub_surface: Color,
    pub border: Color,
    pub card_bg: Color,
    pub card_hover_bg: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_subtle: Color,
    pub accent: Color,
    pub accent_fg: Color,
    pub subtle_fg: Color,
    pub swatch_fg: Color,
    pub error: Color,
    pub overflow: Color,
}

pub fn lin_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_to_lin(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Steps a color in sRGB lightness while preserving its hue/saturation (unlike linear `Color::mix`).
pub fn shift_srgb(c: Color, delta: f32) -> Color {
    Color {
        r: srgb_to_lin(lin_to_srgb(c.r) + delta),
        g: srgb_to_lin(lin_to_srgb(c.g) + delta),
        b: srgb_to_lin(lin_to_srgb(c.b) + delta),
        a: c.a,
    }
}

pub fn color_luminance(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

fn relative_luminance(hex: u32) -> f32 {
    let r = srgb_to_lin(((hex >> 16) & 0xFF) as f32 / 255.0);
    let g = srgb_to_lin(((hex >> 8) & 0xFF) as f32 / 255.0);
    let b = srgb_to_lin((hex & 0xFF) as f32 / 255.0);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast_ratio(l1: f32, l2: f32) -> f32 {
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn accent_ink(accent: u32, bg: u32) -> Color {
    let la = relative_luminance(accent);
    let lb = relative_luminance(bg);
    if contrast_ratio(la, lb) >= 4.5 {
        return rgb(bg);
    }
    let dark = 0x16181a;
    let light = 0xf8f8f2;
    if contrast_ratio(la, relative_luminance(dark)) >= contrast_ratio(la, relative_luminance(light))
    {
        rgb(dark)
    } else {
        rgb(light)
    }
}

fn rgb(hex: u32) -> Color {
    Color::srgb_u8(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

fn rgba(hex: u32, a: f32) -> Color {
    Color::srgba_u8(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn mix_srgb(a: u32, b: u32, weight_b: f32) -> Color {
    let wa = 1.0 - weight_b;
    let ch = |shift: u32| -> u8 {
        let ca = ((a >> shift) & 0xFF) as f32;
        let cb = ((b >> shift) & 0xFF) as f32;
        (ca * wa + cb * weight_b).round().clamp(0.0, 255.0) as u8
    };
    Color::srgb_u8(ch(16), ch(8), ch(0))
}

fn swatch_ink(text: u32, bg: u32) -> Color {
    let lt = relative_luminance(text);
    let lb = relative_luminance(bg);
    if contrast_ratio(lt, lb) >= 4.0 {
        return rgb(text);
    }
    let dark = 0x16181a;
    let light = 0xf8f8f2;
    if contrast_ratio(lb, relative_luminance(dark)) >= contrast_ratio(lb, relative_luminance(light))
    {
        rgb(dark)
    } else {
        rgb(light)
    }
}

#[allow(clippy::too_many_arguments)]
fn make_theme(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    bg: u32,
    surface: u32,
    sub_surface: u32,
    border_hex: u32,
    border_alpha: f32,
    text: u32,
    text_muted: u32,
    text_subtle: u32,
    accent: u32,
    error: u32,
    overflow: u32,
) -> Theme {
    Theme {
        id,
        name,
        description,
        bg: rgb(bg),
        surface: rgb(surface),
        sub_surface: rgb(sub_surface),
        border: rgba(border_hex, border_alpha),
        card_bg: mix_srgb(bg, surface, 0.28),
        card_hover_bg: mix_srgb(bg, surface, 0.55),
        text: rgb(text),
        text_muted: rgb(text_muted),
        text_subtle: rgb(text_subtle),
        accent: rgb(accent),
        accent_fg: accent_ink(accent, bg),
        subtle_fg: accent_ink(text_subtle, bg),
        swatch_fg: swatch_ink(text, bg),
        error: rgb(error),
        overflow: rgb(overflow),
    }
}

pub fn themes() -> &'static [Theme; 15] {
    static CACHE: OnceLock<[Theme; 15]> = OnceLock::new();
    CACHE.get_or_init(|| {
        [
            make_theme(
                "monochrome",
                "Monochrome",
                "Soft matte charcoal and brushed silver grayscale",
                0x1b1b1b,
                0x242424,
                0x303030,
                0xd4d4d4,
                0.10,
                0xdcdcdc,
                0x6e6e6e,
                0x8c8c8c,
                0xc8c8c8,
                0xc27070,
                0xb56868,
            ),
            make_theme(
                "serika-dark",
                "Serika Dark",
                "Classic Monkeytype yellow gold on charcoal",
                0x1e1e1e,
                0x2c2e31,
                0x3b3e42,
                0xffffff,
                0.08,
                0xe6e6e6,
                0x646669,
                0x7f849c,
                0xe2b714,
                0xe06c75,
                0xca4754,
            ),
            make_theme(
                "tokyo-night",
                "Tokyo Night",
                "Dark indigo theme celebrating downtown Tokyo",
                0x1a1b26,
                0x24283b,
                0x2f3549,
                0x7aa2f7,
                0.18,
                0xc0caf5,
                0x565f89,
                0x7aa2f7,
                0x7aa2f7,
                0xf7768e,
                0xdb4b4b,
            ),
            make_theme(
                "catppuccin-mocha",
                "Catppuccin Mocha",
                "Soothing pastel dark theme with lavender mauve accent",
                0x1e1e2e,
                0x313244,
                0x45475a,
                0xcdd6f4,
                0.12,
                0xcdd6f4,
                0x6c7086,
                0xa6adc8,
                0xcba6f7,
                0xf38ba8,
                0xeba0ac,
            ),
            make_theme(
                "one-dark-pro",
                "One Dark Pro",
                "Atom-inspired iconic developer theme with deep dark and blue tint",
                0x21252b,
                0x232a36,
                0x2c3545,
                0x61afef,
                0.18,
                0xabb2bf,
                0x5c6370,
                0x7f849c,
                0x61afef,
                0xe06c75,
                0xbe5046,
            ),
            make_theme(
                "dracula",
                "Dracula",
                "Famous dark theme with electric purple and vibrant pink",
                0x282a36,
                0x343746,
                0x44475a,
                0xbd93f9,
                0.18,
                0xf8f8f2,
                0x6272a4,
                0x8be9fd,
                0xbd93f9,
                0xff5555,
                0xff5555,
            ),
            make_theme(
                "nord",
                "Nord",
                "Arctic, north-bluish clean and elegant color palette",
                0x2e3440,
                0x3b4252,
                0x434c5e,
                0x88c0d0,
                0.18,
                0xeceff4,
                0x6c7a96,
                0x8ca9c7,
                0x88c0d0,
                0xe5828b,
                0xd08770,
            ),
            make_theme(
                "gruvbox-dark",
                "Gruvbox Dark",
                "Retro groove warm colors with sunny gold accent",
                0x282828,
                0x3c3836,
                0x504945,
                0xfabd2f,
                0.18,
                0xebdbb2,
                0x928374,
                0xa89984,
                0xfabd2f,
                0xfb604b,
                0xe05246,
            ),
            make_theme(
                "everforest",
                "Everforest",
                "Warm green-tinted forest palette designed for calm readability",
                0x2d353b,
                0x343f44,
                0x3d484d,
                0xa7c080,
                0.18,
                0xd3c6aa,
                0x7a8478,
                0x9da9a0,
                0xa7c080,
                0xe67e80,
                0xe69875,
            ),
            make_theme(
                "rose-pine",
                "Rosé Pine",
                "All natural pine, faux fur and cozy dark warmth",
                0x191724,
                0x1f1d2e,
                0x26233a,
                0xebbcba,
                0.18,
                0xe0def4,
                0x6e6a86,
                0x908caa,
                0xebbcba,
                0xeb6f92,
                0xb4637a,
            ),
            make_theme(
                "github",
                "GitHub Dark",
                "GitHub's classic dark theme with vibrant emerald green",
                0x212830,
                0x2d333b,
                0x373e47,
                0x41ce5c,
                0.18,
                0xccdae6,
                0x788386,
                0x8b949e,
                0x41ce5c,
                0xe86b66,
                0xd95f5a,
            ),
            make_theme(
                "iceberg-dark",
                "Iceberg Dark",
                "Crisp cold slate with frosty icy blue accent",
                0x161821,
                0x1e2132,
                0x272c42,
                0x84a0c6,
                0.18,
                0xc6c8d1,
                0x595e76,
                0x6b7089,
                0x84a0c6,
                0xe27878,
                0xe2a478,
            ),
            make_theme(
                "lime",
                "Lime",
                "Punchy fresh lime green on sleek industrial slate",
                0x242a2e,
                0x2f373c,
                0x3b444a,
                0x93c247,
                0.22,
                0xe6edf3,
                0x7c8a94,
                0x9aa8b2,
                0x93c247,
                0xf2705a,
                0xd9534f,
            ),
            make_theme(
                "superuser",
                "Superuser",
                "Cyberpunk hacker dark with glowing neon mint accent",
                0x262a33,
                0x1f232c,
                0x2d323d,
                0x43ffaf,
                0.18,
                0xe5f7ef,
                0x5a7080,
                0x738b9e,
                0x43ffaf,
                0xff5f5f,
                0xe85858,
            ),
            make_theme(
                "terminal",
                "Terminal",
                "Vintage UNIX console with classic phosphor green",
                0x191a1b,
                0x222425,
                0x2c2e30,
                0x79a617,
                0.18,
                0xe7eae0,
                0x5c5f63,
                0x808489,
                0x79a617,
                0xe05a5a,
                0xc44b4b,
            ),
        ]
    })
}

pub fn find_theme(id: &str) -> &'static Theme {
    let list = themes();
    list.iter().find(|t| t.id == id).unwrap_or(&list[0])
}

pub fn next_theme_id(current_id: &str) -> &'static str {
    let list = themes();
    let idx = list.iter().position(|t| t.id == current_id).unwrap_or(0);
    list[(idx + 1) % list.len()].id
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color_contrast(a: Color, b: Color) -> f32 {
        contrast_ratio(color_luminance(a), color_luminance(b))
    }

    #[test]
    fn srgb_helpers_should_round_trip_and_shift_lightness() {
        for v in [0.0_f32, 0.02, 0.25, 0.5, 0.85, 1.0] {
            let rt = srgb_to_lin(lin_to_srgb(v));
            assert!((rt - v).abs() < 1e-5, "round trip mismatch for {v}: {rt}");
        }
        let base = Color::srgb_u8(40, 44, 52);
        assert!(color_luminance(shift_srgb(base, 0.05)) > color_luminance(base));
        assert!(color_luminance(shift_srgb(base, -0.05)) < color_luminance(base));
    }

    #[test]
    fn all_themes_should_meet_minimum_wcag_contrast_floors() {
        for t in themes() {
            let text_cr = color_contrast(t.text, t.bg);
            let muted_cr = color_contrast(t.text_muted, t.bg);
            let subtle_cr = color_contrast(t.text_subtle, t.bg);
            let accent_cr = color_contrast(t.accent, t.bg);
            let error_cr = color_contrast(t.error, t.bg);
            let overflow_cr = color_contrast(t.overflow, t.bg);
            let accent_fg_cr = color_contrast(t.accent_fg, t.accent);
            let subtle_fg_cr = color_contrast(t.subtle_fg, t.text_subtle);
            let swatch_fg_cr = color_contrast(t.swatch_fg, t.bg);
            let surface_text_cr = color_contrast(t.text, t.surface);

            assert!(text_cr >= 4.5, "{}: text/bg {text_cr:.2} < 4.5", t.id);
            assert!(
                surface_text_cr >= 4.5,
                "{}: text/surface {surface_text_cr:.2} < 4.5",
                t.id
            );
            assert!(muted_cr >= 2.5, "{}: muted/bg {muted_cr:.2} < 2.5", t.id);
            assert!(subtle_cr >= 3.5, "{}: subtle/bg {subtle_cr:.2} < 3.5", t.id);
            assert!(accent_cr >= 4.5, "{}: accent/bg {accent_cr:.2} < 4.5", t.id);
            assert!(error_cr >= 4.5, "{}: error/bg {error_cr:.2} < 4.5", t.id);
            assert!(
                overflow_cr >= 3.0,
                "{}: overflow/bg {overflow_cr:.2} < 3.0",
                t.id
            );
            assert!(
                accent_fg_cr >= 4.5,
                "{}: accent_fg/accent {accent_fg_cr:.2} < 4.5",
                t.id
            );
            assert!(
                subtle_fg_cr >= 4.5,
                "{}: subtle_fg/text_subtle {subtle_fg_cr:.2} < 4.5",
                t.id
            );
            assert!(
                swatch_fg_cr >= 4.0,
                "{}: swatch_fg/bg {swatch_fg_cr:.2} < 4.0",
                t.id
            );
        }
    }
}
