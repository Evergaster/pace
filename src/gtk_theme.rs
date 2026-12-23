//! Resolves the active GTK4 / libadwaita system colors into a Pace theme.
//!
//! Sources, lowest priority first:
//!   1. Embedded libadwaita-like fallbacks (light/dark) so the theme always works.
//!   2. `accent-color` / `color-scheme` from GSettings (when `gsettings` is available).
//!   3. CSS colour definitions from the active GTK4 theme and the user's
//!      `~/.config/gtk-4.0/gtk.css` (including `@import`s, e.g. the file Noctalia
//!      generates): `@define-color` and `--custom-properties`.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use rune::Color;

use crate::theme::{
    Theme, accent_ink_color, color_contrast, ensure_contrast, fade_to_contrast, rgb, shift_srgb,
    swatch_ink_color,
};

const MAX_IMPORT_DEPTH: usize = 8;

/// GTK4 accent colors offered by libadwaita's `accent-color` setting.
fn gsettings_accent(name: &str) -> Option<u32> {
    match name.trim().trim_matches('\'') {
        "blue" => Some(0x3584e4),
        "teal" => Some(0x2190a4),
        "green" => Some(0x3a944a),
        "yellow" => Some(0xc88800),
        "orange" => Some(0xed5b00),
        "red" => Some(0xe62d42),
        "pink" => Some(0xd56199),
        "purple" => Some(0x9141ac),
        "slate" => Some(0x6f8396),
        _ => None,
    }
}

fn gsettings_get(schema: &str, key: &str) -> Option<String> {
    let out = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if s.is_empty() { None } else { Some(s) }
}

fn config_gtk_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("gtk-4.0")
}

fn detect_dark() -> bool {
    if let Some(scheme) = gsettings_get("org.gnome.desktop.interface", "color-scheme") {
        let s = scheme.to_lowercase();
        if s.contains("prefer-dark") {
            return true;
        }
        if s.contains("prefer-light") {
            return false;
        }
    }
    if let Ok(gtk_theme) = env::var("GTK_THEME")
        && !gtk_theme.trim().is_empty()
    {
        return gtk_theme.to_lowercase().contains("dark");
    }
    if let Ok(ini) = fs::read_to_string(config_gtk_dir().join("settings.ini")) {
        for line in ini.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix("gtk-application-prefer-dark-theme") {
                let v = v.trim_start_matches(['=', ' ']).trim();
                if matches!(v, "1" | "true" | "TRUE" | "True") {
                    return true;
                }
                if matches!(v, "0" | "false" | "FALSE" | "False") {
                    return false;
                }
            }
        }
    }
    false
}

fn base_defaults(dark: bool, accent: Option<u32>) -> HashMap<String, Color> {
    let mut m: HashMap<String, Color> = HashMap::new();
    let (bg, view, fg, card, accent_hex) = if dark {
        (0x222226u32, 0x1d1d20u32, 0xffffffu32, 0x2b2b2eu32, 0x3584e4)
    } else {
        (0xfafafau32, 0xffffffff, 0x000000, 0xf2f2f2, 0x3584e4)
    };
    let accent_hex = accent.unwrap_or(accent_hex);
    let mut put = |k: &str, v: u32| {
        m.insert(k.to_owned(), rgb(v));
    };
    put("window_bg_color", bg);
    put("window_fg_color", fg);
    put("view_bg_color", view);
    put("view_fg_color", fg);
    put("headerbar_bg_color", bg);
    put("headerbar_fg_color", fg);
    put("card_bg_color", card);
    put("card_fg_color", fg);
    put("popover_bg_color", card);
    put("popover_fg_color", fg);
    put("dialog_bg_color", bg);
    put("dialog_fg_color", fg);
    put("sidebar_bg_color", card);
    put("sidebar_fg_color", fg);
    put("accent_color", accent_hex);
    put("accent_bg_color", accent_hex);
    put("accent_fg_color", if dark { 0x000000 } else { 0xffffff });
    put("destructive_bg_color", 0xe01b24);
    put("destructive_fg_color", 0xffffff);
    put("error_bg_color", 0xe01b24);
    put("error_fg_color", 0xffffff);
    m
}

fn strip_css_comments(css: &str) -> String {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            if let Some(end) = css[i + 2..].find("*/") {
                i += 2 + end + 2;
                out.push(' ');
                continue;
            }
            break;
        }
        let ch = css[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Collects raw (unresolved) colour definitions from GTK4 CSS, following
/// `@import` statements relative to the importing file.
fn collect_raw_defs(
    path: &Path,
    raw: &mut HashMap<String, String>,
    seen: &mut Vec<PathBuf>,
    depth: usize,
) {
    if depth > MAX_IMPORT_DEPTH {
        return;
    }
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if seen.contains(&canonical) {
        return;
    }
    let Ok(css) = fs::read_to_string(path) else {
        return;
    };
    seen.push(canonical);
    let base_dir = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let css = strip_css_comments(&css);

    let mut rest = css.as_str();
    while let Some(pos) = rest.find(['@', '-']) {
        let tail = &rest[pos..];
        if let Some(after) = tail.strip_prefix("@import") {
            if let Some(semi) = after.find(';') {
                let stmt = &after[..semi];
                if let Some(name) = extract_url_target(stmt) {
                    let import_path = if name.starts_with("file://") {
                        PathBuf::from(name.trim_start_matches("file://"))
                    } else {
                        let p = PathBuf::from(&name);
                        if p.is_absolute() { p } else { base_dir.join(p) }
                    };
                    collect_raw_defs(&import_path, raw, seen, depth + 1);
                }
                rest = &after[semi + 1..];
                continue;
            }
        } else if let Some(after) = tail.strip_prefix("@define-color") {
            if let Some(semi) = after.find(';') {
                let body = &after[..semi];
                let mut parts = body.trim().splitn(2, char::is_whitespace);
                if let (Some(name), Some(value)) = (parts.next(), parts.next()) {
                    let name = name.trim();
                    if !name.is_empty() {
                        raw.insert(name.to_owned(), value.trim().to_owned());
                    }
                }
                rest = &after[semi + 1..];
                continue;
            }
        } else if tail.starts_with("--")
            && let Some((name, value)) = parse_custom_property(tail)
        {
            raw.insert(name, value);
            rest = &tail[1..];
            continue;
        }
        // Advance one character past the marker.
        let step = rest[pos..].chars().next().map_or(1, char::len_utf8);
        rest = &rest[pos + step..];
    }
}

fn extract_url_target(stmt: &str) -> Option<String> {
    let s = stmt.trim();
    if let Some(open) = s.find('"') {
        let rest = &s[open + 1..];
        rest.find('"').map(|end| rest[..end].to_owned())
    } else if let Some(open) = s.find('\'') {
        let rest = &s[open + 1..];
        rest.find('\'').map(|end| rest[..end].to_owned())
    } else {
        None
    }
}

fn parse_custom_property(text: &str) -> Option<(String, String)> {
    let colon = text.find(':')?;
    let name = text[..colon].trim();
    if !name.starts_with("--") || name.len() <= 2 {
        return None;
    }
    let after = &text[colon + 1..];
    let semi = after.find(';')?;
    let value = after[..semi].trim();
    if value.is_empty() {
        return None;
    }
    let key = name.trim_start_matches("--").replace('-', "_");
    Some((key, value.to_owned()))
}

fn parse_hex(s: &str) -> Option<Color> {
    let hex = s.strip_prefix('#')?;
    let n = hex.len();
    if !matches!(n, 3 | 4 | 6 | 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize, len: usize| -> u8 {
        let start = i * len;
        let part = &hex[start..start + len];
        let v = u32::from_str_radix(part, 16).ok().unwrap_or(0);
        if len == 1 { (v * 17) as u8 } else { v as u8 }
    };
    let (r, g, b, a) = match n {
        3 => (byte(0, 1), byte(1, 1), byte(2, 1), 255),
        4 => (byte(0, 1), byte(1, 1), byte(2, 1), byte(3, 1)),
        6 => (byte(0, 2), byte(1, 2), byte(2, 2), 255),
        _ => (byte(0, 2), byte(1, 2), byte(2, 2), byte(3, 2)),
    };
    Some(Color::srgba_u8(r, g, b, a))
}

fn parse_number_channel(s: &str, max: f32) -> Option<f32> {
    let s = s.trim();
    if let Some(p) = s.strip_suffix('%') {
        p.trim().parse::<f32>().ok().map(|v| v / 100.0 * max)
    } else {
        s.parse::<f32>().ok()
    }
}

fn parse_rgb_fn(body: &str) -> Option<Color> {
    let parts: Vec<&str> = body
        .split([',', '/'])
        .flat_map(|p| p.split_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() < 3 {
        return None;
    }
    let r = parse_number_channel(parts[0], 255.0)?;
    let g = parse_number_channel(parts[1], 255.0)?;
    let b = parse_number_channel(parts[2], 255.0)?;
    let a = match parts.get(3) {
        Some(v) => parse_number_channel(v, 1.0)?,
        None => 1.0,
    };
    let clamp_u8 = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    Some(Color::srgba_u8(
        clamp_u8(r),
        clamp_u8(g),
        clamp_u8(b),
        clamp_u8(a * 255.0),
    ))
}

fn resolve_color(raw: &HashMap<String, String>, key: &str, depth: usize) -> Option<Color> {
    if depth > 12 {
        return None;
    }
    let value = raw.get(key)?.trim();
    resolve_color_value(raw, value, depth + 1)
}

fn resolve_color_value(raw: &HashMap<String, String>, value: &str, depth: usize) -> Option<Color> {
    if depth > 12 {
        return None;
    }
    let v = value.trim();
    if let Some(name) = v.strip_prefix('@') {
        let name = name.trim();
        return resolve_color(raw, name, depth + 1);
    }
    if let Some(inner) = v.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        let mut parts = inner.splitn(2, ',');
        let var = parts.next().unwrap_or("").trim();
        if let Some(name) = var.strip_prefix("--") {
            let key = name.replace('-', "_");
            if let Some(c) = resolve_color(raw, &key, depth + 1) {
                return Some(c);
            }
        }
        if let Some(fallback) = parts.next() {
            return resolve_color_value(raw, fallback, depth + 1);
        }
        return None;
    }
    if let Some(hex) = v.strip_prefix('#') {
        return parse_hex(&format!("#{hex}"));
    }
    let lower = v.to_ascii_lowercase();
    if let Some(body) = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))
        .and_then(|s| s.strip_suffix(')'))
    {
        // Re-read from the original string for case preservation of `var`.
        let orig = &v[v.find('(').map_or(0, |i| i + 1)..v.rfind(')').unwrap_or(v.len())];
        let _ = body;
        return parse_rgb_fn(orig);
    }
    if let Some(inner) = lower
        .strip_prefix("alpha(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let mut parts = inner.splitn(2, ',');
        let name = parts.next()?.trim();
        let factor = parse_number_channel(parts.next()?, 1.0)?;
        let base = resolve_color_value(raw, name, depth + 1)?;
        return Some(base.alpha(base.a * factor));
    }
    if let Some(inner) = lower
        .strip_prefix("shade(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let mut parts = inner.splitn(2, ',');
        let name = parts.next()?.trim();
        let factor = parse_number_channel(parts.next()?, 1.0)?;
        let base = resolve_color_value(raw, name, depth + 1)?;
        return Some(rgb_from_color(shift_srgb(base, (factor - 1.0) * 0.3)));
    }
    match lower.as_str() {
        "white" => Some(rgb(0xffffff)),
        "black" => Some(rgb(0x000000)),
        "transparent" => Some(Color::srgba_u8(0, 0, 0, 0)),
        "red" => Some(rgb(0xff0000)),
        "green" => Some(rgb(0x008000)),
        "blue" => Some(rgb(0x0000ff)),
        "gray" | "grey" => Some(rgb(0x808080)),
        _ => None,
    }
}

fn rgb_from_color(c: Color) -> Color {
    Color {
        r: c.r,
        g: c.g,
        b: c.b,
        a: 1.0,
    }
}

fn user_css_colors() -> HashMap<String, Color> {
    let gtk_dir = config_gtk_dir();
    let mut raw: HashMap<String, String> = HashMap::new();
    let mut seen: Vec<PathBuf> = Vec::new();
    let gtk_css = gtk_dir.join("gtk.css");
    if gtk_css.is_file() {
        collect_raw_defs(&gtk_css, &mut raw, &mut seen, 0);
    }
    let mut out: HashMap<String, Color> = HashMap::new();
    for key in raw.keys() {
        if let Some(c) = resolve_color(&raw, key, 0) {
            out.insert(key.clone(), c);
        }
    }
    out
}

fn get_color(map: &HashMap<String, Color>, names: &[&str], fallback: Color) -> Color {
    for name in names {
        if let Some(&c) = map.get(*name) {
            return c;
        }
    }
    fallback
}

fn opaque(c: Color) -> Color {
    Color {
        r: c.r,
        g: c.g,
        b: c.b,
        a: 1.0,
    }
}

/// Builds a Pace [`Theme`] from a resolved GTK4 colour map, enforcing the same
/// WCAG contrast floors as the built-in themes.
pub fn theme_from_colors(colors: &HashMap<String, Color>) -> Theme {
    let bg = opaque(get_color(
        colors,
        &["window_bg_color", "view_bg_color"],
        rgb(0x222226),
    ));
    let dark = crate::theme::color_luminance(bg) < 0.25;
    let dir = if dark { 1.0 } else { -1.0 };

    let mut surface = opaque(get_color(
        colors,
        &["card_bg_color", "popover_bg_color", "sidebar_bg_color"],
        shift_srgb(bg, dir * 0.04),
    ));
    if color_contrast(surface, bg) < 1.08 {
        surface = shift_srgb(bg, dir * 0.045);
    }
    let text_base = opaque(get_color(
        colors,
        &["window_fg_color", "view_fg_color"],
        rgb(0xffffff),
    ));
    let text = ensure_contrast(text_base, bg, 4.6);
    let text = ensure_contrast(text, surface, 4.6);

    let muted = fade_to_contrast(text, bg, 2.7);
    let subtle = fade_to_contrast(text, bg, 3.7);

    let accent_base = opaque(get_color(
        colors,
        &["accent_bg_color", "accent_color", "theme_selected_bg_color"],
        rgb(0x3584e4),
    ));
    let accent = ensure_contrast(accent_base, bg, 4.6);
    let accent_fg_raw = opaque(get_color(
        colors,
        &["accent_fg_color"],
        accent_ink_color(accent, bg),
    ));
    let accent_fg = if color_contrast(accent_fg_raw, accent) >= 4.5 {
        accent_fg_raw
    } else {
        accent_ink_color(accent, bg)
    };

    let error_base = opaque(get_color(
        colors,
        &["error_bg_color", "destructive_bg_color"],
        rgb(0xe01b24),
    ));
    let error = ensure_contrast(error_base, bg, 4.6);
    let overflow_base = opaque(get_color(
        colors,
        &["destructive_bg_color", "error_bg_color"],
        error,
    ));
    let overflow = ensure_contrast(overflow_base, bg, 3.1);

    Theme {
        id: "gtk",
        name: "GTK4 (Sistema)",
        description: "Uses the active GTK4 system colors",
        bg,
        surface,
        sub_surface: shift_srgb(surface, dir * 0.04),
        border: text.alpha(if dark { 0.12 } else { 0.10 }),
        card_bg: surface,
        card_hover_bg: shift_srgb(surface, dir * 0.075),
        text,
        text_muted: muted,
        text_subtle: subtle,
        accent,
        accent_fg,
        subtle_fg: accent_ink_color(subtle, bg),
        swatch_fg: swatch_ink_color(text, bg),
        error,
        overflow,
    }
}

/// Resolves the system GTK4 colours and returns the Pace theme for them.
pub fn system_theme() -> Theme {
    let dark = detect_dark();
    let accent = gsettings_get("org.gnome.desktop.interface", "accent-color")
        .and_then(|v| gsettings_accent(&v));
    let mut map = base_defaults(dark, accent);
    for (k, v) in user_css_colors() {
        map.insert(k, v);
    }
    theme_from_colors(&map)
}

/// Exposed for tests: parses a CSS file's `@define-color`/custom properties.
#[cfg(test)]
pub fn parse_css_file(path: &Path) -> HashMap<String, Color> {
    let mut raw = HashMap::new();
    let mut seen = Vec::new();
    collect_raw_defs(path, &mut raw, &mut seen, 0);
    let mut out = HashMap::new();
    for k in raw.keys() {
        if let Some(c) = resolve_color(&raw, k, 0) {
            out.insert(k.clone(), c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::theme_contrast_ok;

    #[test]
    fn parses_define_color_imports_refs_and_custom_props() {
        let dir = env::temp_dir().join(format!("pace-gtk-css-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("gtk.css"),
            "@import url(\"palette.css\");\n@define-color window_bg_color #102030;\n",
        )
        .unwrap();
        fs::write(
            dir.join("palette.css"),
            "/* comment */\n@define-color accent_bg_color #8a9a7b;\n@define-color accent_fg_color alpha(@window_bg_color, 1.0);\n@define-color card_bg_color rgba(40, 39, 39, 1);\n:root { --window-fg-color: #c5c9c5; --ref-color: var(--window-fg-color); }\n",
        )
        .unwrap();
        let colors = parse_css_file(&dir.join("gtk.css"));
        assert_eq!(colors.get("accent_bg_color"), Some(&rgb(0x8a9a7b)));
        assert_eq!(colors.get("window_bg_color"), Some(&rgb(0x102030)));
        assert_eq!(colors.get("card_bg_color"), Some(&rgb(0x282727)));
        assert_eq!(colors.get("window_fg_color"), Some(&rgb(0xc5c9c5)));
        assert_eq!(colors.get("ref_color"), Some(&rgb(0xc5c9c5)));
        assert_eq!(colors.get("accent_fg_color"), Some(&rgb(0x102030)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_from_colors_enforces_contrast_floors_even_for_bad_palettes() {
        let mut colors = HashMap::new();
        colors.insert("window_bg_color".to_owned(), rgb(0x202020));
        colors.insert("window_fg_color".to_owned(), rgb(0x242424));
        colors.insert("card_bg_color".to_owned(), rgb(0x212121));
        colors.insert("accent_bg_color".to_owned(), rgb(0x2a2a2a));
        colors.insert("error_bg_color".to_owned(), rgb(0x302020));
        let theme = theme_from_colors(&colors);
        assert!(
            theme_contrast_ok(&theme),
            "bad palette must be clamped: {theme:?}"
        );
        assert_eq!(theme.id, "gtk");
    }
}
