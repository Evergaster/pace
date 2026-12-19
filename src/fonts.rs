use std::collections::BTreeMap;
use std::fs;
use std::process::Command;

use rune::tok::{Family, TextStyle};

pub const DEFAULT_FONT_STACK: &str =
    "\"JetBrainsMono Nerd Font\", \"JetBrains Mono\", ui-monospace, monospace";
pub const DEFAULT_FONT_LABEL: &str = "Default (JetBrainsMono NF)";
pub const DEFAULT_CHAR_WIDTH_RATIO: f32 = 0.60;

const FALLBACK_MONO_FONTS: &[&str] = &[
    "Cascadia Mono",
    "Consolas",
    "DejaVu Sans Mono",
    "Fira Code",
    "Iosevka",
    "JetBrains Mono",
    "JetBrainsMono Nerd Font",
    "Liberation Mono",
    "Menlo",
    "SF Mono",
];

#[inline]
pub fn style(family: Family, size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(family)
}

pub fn sanitize_font_name(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '\'' | ',' | '\\' | ';'))
        .take(96)
        .collect::<String>()
        .trim()
        .to_owned()
}

pub fn family_for(configured: &str) -> Family {
    let clean = sanitize_font_name(configured);
    if clean.is_empty() {
        Family::Mono
    } else {
        Family::intern(&format!("\"{clean}\", {DEFAULT_FONT_STACK}"))
    }
}

pub fn display_label(configured: &str) -> String {
    let clean = sanitize_font_name(configured);
    if clean.is_empty() {
        DEFAULT_FONT_LABEL.to_owned()
    } else {
        clean
    }
}

fn is_non_text_font(name: &str) -> bool {
    let lower = name.to_lowercase();
    const SKIP: &[&str] = &[
        "emoji",
        "signwriting",
        "material design",
        "icons",
        "symbol",
        "wingding",
        "webding",
        "braille",
        "mtx",
    ];
    SKIP.iter().any(|bad| lower.contains(bad))
}

fn parse_fc_list_output(stdout: &str) -> Vec<String> {
    let mut unique: BTreeMap<String, String> = BTreeMap::new();
    for line in stdout.lines() {
        let first = line.split(',').next().unwrap_or("");
        let clean = sanitize_font_name(first);
        if clean.is_empty() || is_non_text_font(&clean) {
            continue;
        }
        unique.entry(clean.to_lowercase()).or_insert(clean);
    }
    unique.into_values().collect()
}

pub fn list_system_mono_fonts() -> Vec<String> {
    if let Ok(output) = Command::new("fc-list")
        .args([":spacing=100", "family"])
        .output()
        && output.status.success()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        let parsed = parse_fc_list_output(&text);
        if !parsed.is_empty() {
            return parsed;
        }
    }
    FALLBACK_MONO_FONTS.iter().map(|s| (*s).to_owned()).collect()
}

/// Measures the `'n'` advance-width-to-em ratio for the selected monospace font so
/// the typing caret and Justify breaker stay locked to rendered glyph positions.
pub fn measure_char_width_ratio(configured: &str) -> f32 {
    let clean = sanitize_font_name(configured);
    if clean.is_empty() {
        return DEFAULT_CHAR_WIDTH_RATIO;
    }
    let query = format!("{clean}:spacing=100:style=Regular");
    let path = Command::new("fc-match")
        .args(["-f", "%{file}\n", &query])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|p| !p.is_empty());
    let Some(path) = path else {
        return DEFAULT_CHAR_WIDTH_RATIO;
    };
    let Ok(bytes) = fs::read(&path) else {
        return DEFAULT_CHAR_WIDTH_RATIO;
    };
    parse_advance_ratio(&bytes, 'n').unwrap_or(DEFAULT_CHAR_WIDTH_RATIO)
}

fn read_u16_be(bytes: &[u8], off: usize) -> Option<u16> {
    let slice = bytes.get(off..off + 2)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_u32_be(bytes: &[u8], off: usize) -> Option<u32> {
    let slice = bytes.get(off..off + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_i16_be(bytes: &[u8], off: usize) -> Option<i16> {
    let slice = bytes.get(off..off + 2)?;
    Some(i16::from_be_bytes([slice[0], slice[1]]))
}

fn font_table_offset(bytes: &[u8], dir_off: usize, target: &[u8; 4]) -> Option<(usize, usize)> {
    let num_tables = read_u16_be(bytes, dir_off + 4)? as usize;
    let records_off = dir_off + 12;
    for i in 0..num_tables {
        let rec = records_off + i * 16;
        let tag = bytes.get(rec..rec + 4)?;
        if tag == target {
            let offset = read_u32_be(bytes, rec + 8)? as usize;
            let len = read_u32_be(bytes, rec + 12)? as usize;
            if offset.checked_add(len)? <= bytes.len() {
                return Some((offset, len));
            }
            return None;
        }
    }
    None
}

fn cmap_glyph_id(cmap: &[u8], ch: char) -> Option<u16> {
    let code = ch as u32;
    let num_subtables = read_u16_be(cmap, 2)? as usize;
    let mut format4_off = None;
    let mut format12_off = None;
    for i in 0..num_subtables {
        let rec = 4 + i * 8;
        let platform = read_u16_be(cmap, rec)?;
        let encoding = read_u16_be(cmap, rec + 2)?;
        let sub_off = read_u32_be(cmap, rec + 4)? as usize;
        if sub_off + 2 > cmap.len() {
            continue;
        }
        let is_unicode = platform == 0 || (platform == 3 && matches!(encoding, 1 | 10));
        if !is_unicode {
            continue;
        }
        let fmt = read_u16_be(cmap, sub_off)?;
        if fmt == 12 {
            format12_off = Some(sub_off);
        } else if fmt == 4 && format4_off.is_none() {
            format4_off = Some(sub_off);
        }
    }

    if let Some(sub) = format12_off {
        let num_groups = read_u32_be(cmap, sub + 12)? as usize;
        for g in 0..num_groups {
            let rec = sub + 16 + g * 12;
            let start = read_u32_be(cmap, rec)?;
            let end = read_u32_be(cmap, rec + 4)?;
            let start_gid = read_u32_be(cmap, rec + 8)?;
            if code >= start && code <= end {
                return u16::try_from(start_gid + (code - start)).ok();
            }
        }
    }

    if let Some(sub) = format4_off
        && code <= 0xFFFF
    {
        let c = code as u16;
        let seg_count = (read_u16_be(cmap, sub + 6)? / 2) as usize;
        let end_codes_off = sub + 14;
        let start_codes_off = end_codes_off + seg_count * 2 + 2;
        let id_deltas_off = start_codes_off + seg_count * 2;
        let id_range_off = id_deltas_off + seg_count * 2;
        for i in 0..seg_count {
            let end = read_u16_be(cmap, end_codes_off + i * 2)?;
            if c > end {
                continue;
            }
            let start = read_u16_be(cmap, start_codes_off + i * 2)?;
            if c < start {
                return None;
            }
            let delta = read_i16_be(cmap, id_deltas_off + i * 2)?;
            let range_pos = id_range_off + i * 2;
            let range = read_u16_be(cmap, range_pos)?;
            if range == 0 {
                return Some((c as i32 + delta as i32) as u16);
            }
            let glyph_off = range_pos + range as usize + (c - start) as usize * 2;
            let gid = read_u16_be(cmap, glyph_off)?;
            if gid == 0 {
                return None;
            }
            return Some((gid as i32 + delta as i32) as u16);
        }
    }
    None
}

fn parse_advance_ratio(bytes: &[u8], ch: char) -> Option<f32> {
    let tag = bytes.get(0..4)?;
    let dir_off = if tag == b"ttcf" {
        read_u32_be(bytes, 12)? as usize
    } else if tag == b"\x00\x01\x00\x00" || tag == b"OTTO" || tag == b"true" {
        0
    } else {
        return None;
    };

    let (head_off, _) = font_table_offset(bytes, dir_off, b"head")?;
    let (hhea_off, _) = font_table_offset(bytes, dir_off, b"hhea")?;
    let (cmap_off, cmap_len) = font_table_offset(bytes, dir_off, b"cmap")?;
    let (hmtx_off, _) = font_table_offset(bytes, dir_off, b"hmtx")?;

    let units_per_em = read_u16_be(bytes, head_off + 18)? as f32;
    let num_hmetrics = read_u16_be(bytes, hhea_off + 34)? as usize;
    if units_per_em <= 0.0 || num_hmetrics == 0 {
        return None;
    }

    let cmap = bytes.get(cmap_off..cmap_off + cmap_len)?;
    let gid = cmap_glyph_id(cmap, ch)? as usize;
    let metric_idx = gid.min(num_hmetrics - 1);
    let advance = read_u16_be(bytes, hmtx_off + metric_idx * 4)? as f32;
    let ratio = advance / units_per_em;
    (ratio.is_finite() && (0.35..=0.85).contains(&ratio)).then_some(ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_fc_list_should_deduplicate_and_filter_non_text_fonts() {
        let sample = "\
JetBrainsMono Nerd Font,JetBrainsMono NF
jetbrainsmono nerd font
Material Design Icons Desktop
Noto Color Emoji
Maple Mono,Maple Mono Light
";
        let list = parse_fc_list_output(sample);
        assert_eq!(list, vec!["JetBrainsMono Nerd Font", "Maple Mono"]);
    }

    #[test]
    fn sanitize_font_name_should_strip_css_delimiters() {
        assert_eq!(
            sanitize_font_name("  \"Maple Mono\", sans-serif;\n"),
            "Maple Mono sans-serif"
        );
    }

    #[test]
    fn parse_advance_ratio_should_reject_invalid_bytes() {
        assert_eq!(parse_advance_ratio(b"not a font", 'n'), None);
        assert_eq!(parse_advance_ratio(&[], 'n'), None);
    }
}
