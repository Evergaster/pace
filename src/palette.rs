use std::borrow::Cow;

use rune::{
    Anim, Color, Cursor, El, Key, KeyEvent, ScrollSpec, Transition, Tx, col, el, icon, row, text,
    text_input,
};

use crate::config::{CaretStyle, PRESET_FONT_SIZES, PRESET_UI_SCALES, TestWidth, TextAlign};
use crate::engine::{
    SUPPORTED_LANGUAGES, TIME_LIMITS, TestMode, WORD_LIMITS, format_language_label,
};
use crate::fonts;
use crate::icons;
use crate::theme::themes;
use crate::{AppState, Page};

#[derive(Clone)]
pub enum CommandAction {
    SetTheme(&'static str),
    SetWordLimit(usize),
    SetTimeLimit(usize),
    SetLanguage(&'static str),
    TogglePunctuation,
    ToggleNumbers,
    SetMinAccuracy(u32),
    SetSmoothCaret(bool),
    SetCaretStyle(CaretStyle),
    SetFontFamily(String),
    SetFontSize(u32),
    SetUiScale(u32),
    SetShowKeytips(bool),
    SetTransparentBg(bool),
    SetTextAlign(TextAlign),
    SetTestWidth(TestWidth),
    SetSoundPack(&'static str),
    SetSoundVolume(u32),
    SetCheckUpdates(bool),
    SetShowChangelog(bool),
    CheckForUpdates,
    OpenChangelog,
    NextTest,
    RepeatTest,
    ToggleStats,
    ToggleSettings,
}

#[derive(Clone)]
pub struct CommandItem {
    pub id: Cow<'static, str>,
    pub title: String,
    pub subtitle: String,
    pub category: &'static str,
    pub swatch: Option<Color>,
    pub action: CommandAction,
}

fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.'
}

fn contains_word(haystack: &str, token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let bytes = haystack.as_bytes();
    let mut start = 0;
    while let Some(rel) = haystack[start..].find(token) {
        let idx = start + rel;
        let before_ok = idx == 0 || !is_word_char(bytes[idx - 1]);
        let after = idx + token.len();
        let after_ok = after >= bytes.len() || !is_word_char(bytes[after]);
        if before_ok && after_ok {
            return true;
        }
        let step = haystack[idx..].chars().next().map_or(1, char::len_utf8);
        start = idx + step;
    }
    false
}

impl CommandItem {
    pub fn score(&self, query: &str) -> Option<i32> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        let title_l = self.title.to_lowercase();
        let key = format!(
            "{} {} {} {}",
            self.title, self.subtitle, self.category, self.id
        )
        .to_lowercase();
        let mut result = if key.starts_with(&q) {
            100
        } else if key.contains(&q) {
            50
        } else {
            0
        };
        for token in q.split_whitespace() {
            if !key.contains(token) {
                return None;
            }
            result += 20;
            if title_l.contains(token) {
                result += 10;
            }
            if contains_word(&title_l, token) {
                result += 25;
            } else if contains_word(&key, token) {
                result += 15;
            }
        }
        Some(result)
    }

    pub fn is_active(&self, s: &AppState) -> bool {
        match &self.action {
            CommandAction::SetTheme(id) => s.config.theme_id == *id,
            CommandAction::SetWordLimit(l) => {
                s.engine.mode == TestMode::Words && s.engine.mode_limit == *l
            }
            CommandAction::SetTimeLimit(l) => {
                s.engine.mode == TestMode::Time && s.engine.mode_limit == *l
            }
            CommandAction::SetLanguage(lang) => s.engine.language == *lang,
            CommandAction::TogglePunctuation => s.engine.punctuation_enabled,
            CommandAction::ToggleNumbers => s.engine.numbers_enabled,
            CommandAction::SetMinAccuracy(acc) => s.engine.min_accuracy == *acc,
            CommandAction::SetSmoothCaret(on) => s.config.smooth_caret == *on,
            CommandAction::SetCaretStyle(st) => s.config.caret_style == *st,
            CommandAction::SetFontFamily(name) => {
                if name.is_empty() {
                    s.config.font_family.is_empty()
                } else {
                    s.config.font_family.eq_ignore_ascii_case(name)
                }
            }
            CommandAction::SetFontSize(sz) => {
                (*sz == crate::config::DEFAULT_FONT_SIZE && s.config.font_size == 0)
                    || s.config.font_size == *sz
            }
            CommandAction::SetUiScale(pct) => s.config.ui_scale == *pct,
            CommandAction::SetShowKeytips(on) => s.config.show_keytips == *on,
            CommandAction::SetTransparentBg(on) => s.config.transparent_bg == *on,
            CommandAction::SetTextAlign(a) => s.config.text_align == *a,
            CommandAction::SetTestWidth(w) => s.config.test_width == *w,
            CommandAction::SetSoundPack(p) => s.sound.pack == *p,
            CommandAction::SetSoundVolume(v) => (s.sound.volume * 100.0).round() as u32 == *v,
            CommandAction::SetCheckUpdates(on) => s.config.check_updates == *on,
            CommandAction::SetShowChangelog(on) => s.config.show_changelog == *on,
            CommandAction::CheckForUpdates
            | CommandAction::OpenChangelog
            | CommandAction::NextTest
            | CommandAction::RepeatTest
            | CommandAction::ToggleStats
            | CommandAction::ToggleSettings => false,
        }
    }
}

fn font_slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    if out.ends_with('-') {
        out.pop();
    }
    out
}

pub fn build_commands(system_fonts: &[String]) -> Vec<CommandItem> {
    let mut items = Vec::with_capacity(80 + system_fonts.len());

    for t in themes() {
        items.push(CommandItem {
            id: Cow::Borrowed(t.id),
            title: format!("Theme > {}", t.name),
            subtitle: t.description.to_owned(),
            category: "Theme",
            swatch: Some(t.accent),
            action: CommandAction::SetTheme(t.id),
        });
    }

    for &limit in &WORD_LIMITS {
        items.push(CommandItem {
            id: Cow::Borrowed(match limit {
                10 => "words-10",
                25 => "words-25",
                50 => "words-50",
                _ => "words-100",
            }),
            title: format!("Mode > {limit} words"),
            subtitle: format!("Switch to {limit} words typing test"),
            category: "Mode",
            swatch: None,
            action: CommandAction::SetWordLimit(limit),
        });
    }

    for &limit in &TIME_LIMITS {
        items.push(CommandItem {
            id: Cow::Borrowed(match limit {
                15 => "time-15",
                30 => "time-30",
                60 => "time-60",
                _ => "time-120",
            }),
            title: format!("Mode > {limit} seconds"),
            subtitle: format!("Switch to {limit} seconds timed test"),
            category: "Mode",
            swatch: None,
            action: CommandAction::SetTimeLimit(limit),
        });
    }

    let lang_meta: [(&str, &str); 4] = [
        ("lang-english-200", "200 common English words (Monkeytype)"),
        ("lang-english-1k", "1000 common English words (Monkeytype)"),
        ("lang-english-5k", "5000 common English words (Monkeytype)"),
        (
            "lang-english-10k",
            "~10,000 common English words (Monkeytype)",
        ),
    ];
    for (code, (id, desc)) in SUPPORTED_LANGUAGES.iter().zip(lang_meta) {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Language > {}", format_language_label(code)),
            subtitle: desc.to_owned(),
            category: "Language",
            swatch: None,
            action: CommandAction::SetLanguage(code),
        });
    }

    items.push(CommandItem {
        id: Cow::Borrowed("mod-punctuation-toggle"),
        title: "Typing > Punctuation".to_owned(),
        subtitle: "Toggle capitalization, periods, commas, and quotes".to_owned(),
        category: "Typing",
        swatch: None,
        action: CommandAction::TogglePunctuation,
    });
    items.push(CommandItem {
        id: Cow::Borrowed("mod-numbers-toggle"),
        title: "Typing > Numbers".to_owned(),
        subtitle: "Toggle digits and numbers intermixed with words".to_owned(),
        category: "Typing",
        swatch: None,
        action: CommandAction::ToggleNumbers,
    });

    for (acc, id) in [
        (0, "min-accuracy-0"),
        (90, "min-accuracy-90"),
        (95, "min-accuracy-95"),
        (98, "min-accuracy-98"),
        (100, "min-accuracy-100"),
    ] {
        let title = match acc {
            0 => "Min accuracy > off".to_owned(),
            100 => "Min accuracy > 100% (master)".to_owned(),
            _ => format!("Min accuracy > {acc}%"),
        };
        let subtitle = if acc == 0 {
            "Do not fail test on low accuracy".to_owned()
        } else {
            format!("Fail test immediately if accuracy falls below {acc}%")
        };
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title,
            subtitle,
            category: "Typing",
            swatch: None,
            action: CommandAction::SetMinAccuracy(acc),
        });
    }

    for (on, id, label) in [
        (true, "caret-smooth-on", "on"),
        (false, "caret-smooth-off", "off"),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Smooth caret > {label}"),
            subtitle: "Glide or snap between characters".to_owned(),
            category: "Caret",
            swatch: None,
            action: CommandAction::SetSmoothCaret(on),
        });
    }

    for (style, id) in [
        (CaretStyle::Block, "caret-style-block"),
        (CaretStyle::Line, "caret-style-line"),
        (CaretStyle::Underline, "caret-style-underline"),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Caret style > {}", style.as_str()),
            subtitle: "Cursor shape".to_owned(),
            category: "Caret",
            swatch: None,
            action: CommandAction::SetCaretStyle(style),
        });
    }

    items.push(CommandItem {
        id: Cow::Borrowed("font-family-default"),
        title: format!("Font family > {}", fonts::DEFAULT_FONT_LABEL),
        subtitle: "Use bundled default monospace font stack".to_owned(),
        category: "Appearance",
        swatch: None,
        action: CommandAction::SetFontFamily(String::new()),
    });
    for (idx, name) in system_fonts.iter().enumerate() {
        let slug = font_slug(name);
        items.push(CommandItem {
            id: Cow::Owned(if slug.is_empty() {
                format!("font-family-{idx}")
            } else {
                format!("font-family-{idx}-{slug}")
            }),
            title: format!("Font family > {name}"),
            subtitle: "Switch monospace typeface".to_owned(),
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetFontFamily(name.clone()),
        });
    }

    let font_meta: [(&str, &str, &str); 5] = [
        ("font-1", "1 (26px)", "Compact typing text size"),
        (
            "font-1.25",
            "1.25 (30px - default)",
            "Default typing text size",
        ),
        ("font-1.5", "1.5 (36px)", "Large typing text size"),
        ("font-2", "2 (42px)", "Extra large typing text size"),
        ("font-2.5", "2.5 (52px)", "Huge typing text size"),
    ];
    for (&sz, (id, title, desc)) in PRESET_FONT_SIZES.iter().zip(font_meta) {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Font size > {title}"),
            subtitle: desc.to_owned(),
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetFontSize(sz),
        });
    }

    for &pct in &PRESET_UI_SCALES {
        let (id, label, desc) = match pct {
            0 => (
                "ui-scale-auto",
                "Auto".to_owned(),
                "Follow OS text scaling".to_owned(),
            ),
            _ => (
                match pct {
                    100 => "ui-scale-100",
                    110 => "ui-scale-110",
                    125 => "ui-scale-125",
                    _ => "ui-scale-150",
                },
                format!("{pct}%"),
                format!("Lock interface zoom to {pct}%"),
            ),
        };
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("UI scale > {label}"),
            subtitle: desc,
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetUiScale(pct),
        });
    }

    for (on, id, label) in [
        (true, "keytips-show", "show"),
        (false, "keytips-hide", "hide"),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Shortcut hints > {label}"),
            subtitle: "Show or hide esc and tab hints on the homepage".to_owned(),
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetShowKeytips(on),
        });
    }

    for (on, id, label, desc) in [
        (
            true,
            "transparent-bg-on",
            "on",
            "Show the desktop behind Pace with translucent compositor blur",
        ),
        (
            false,
            "transparent-bg-off",
            "off",
            "Use an opaque theme background",
        ),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Transparent background > {label}"),
            subtitle: desc.to_owned(),
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetTransparentBg(on),
        });
    }

    for (align, id, title, desc) in [
        (
            TextAlign::Left,
            "text-align-left",
            "Left (default)",
            "Align typing test text to the left",
        ),
        (
            TextAlign::Center,
            "text-align-center",
            "Center",
            "Center typing test text horizontally",
        ),
        (
            TextAlign::Right,
            "text-align-right",
            "Right",
            "Align typing test text to the right",
        ),
        (
            TextAlign::Justify,
            "text-align-justify",
            "Justify",
            "Justify typing test text evenly across lines",
        ),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Text align > {title}"),
            subtitle: desc.to_owned(),
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetTextAlign(align),
        });
    }

    for (width, id, title, desc) in [
        (
            TestWidth::Normal,
            "test-width-normal",
            "Normal (960px - default)",
            "Standard compact typing text width",
        ),
        (
            TestWidth::Wide,
            "test-width-wide",
            "Wide (1250px)",
            "Wider typing text area for larger displays",
        ),
        (
            TestWidth::Max,
            "test-width-max",
            "Max (1600px)",
            "Maximum typing text width for ultrawide screens",
        ),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Test width > {title}"),
            subtitle: desc.to_owned(),
            category: "Appearance",
            swatch: None,
            action: CommandAction::SetTestWidth(width),
        });
    }

    for (pack, id, title, desc) in [
        (
            "nk_creams",
            "sound-nk-creams",
            "NK Creams (mechanical)",
            "Play NovelKeys Cream mechanical switch sound on key press",
        ),
        (
            "akko_lavenders",
            "sound-akko-lavenders",
            "Akko Lavenders (mechanical)",
            "Play Akko Lavender Purple mechanical switch sound on key press",
        ),
        ("off", "sound-off", "Off", "Disable key click sounds"),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Sound > {title}"),
            subtitle: desc.to_owned(),
            category: "Sound",
            swatch: None,
            action: CommandAction::SetSoundPack(pack),
        });
    }

    for (vol, id) in [
        (25, "sound-volume-25"),
        (50, "sound-volume-50"),
        (75, "sound-volume-75"),
        (100, "sound-volume-100"),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Sound Volume > {vol}%"),
            subtitle: "Adjust sound effects volume".to_owned(),
            category: "Sound",
            swatch: None,
            action: CommandAction::SetSoundVolume(vol),
        });
    }

    items.push(CommandItem {
        id: Cow::Borrowed("updates-check"),
        title: "Updates > Check for updates".to_owned(),
        subtitle: "Check GitHub Releases for newer versions".to_owned(),
        category: "Updates",
        swatch: None,
        action: CommandAction::CheckForUpdates,
    });
    for (on, id, label, desc) in [
        (
            true,
            "updates-auto-on",
            "on",
            "Look for new releases in the background at startup",
        ),
        (
            false,
            "updates-auto-off",
            "off",
            "Disable automatic background update checks",
        ),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Auto update check > {label}"),
            subtitle: desc.to_owned(),
            category: "Updates",
            swatch: None,
            action: CommandAction::SetCheckUpdates(on),
        });
    }
    for (on, id, label, desc) in [
        (
            true,
            "updates-changelog-on",
            "on",
            "Display What's new once on launch after upgrading",
        ),
        (
            false,
            "updates-changelog-off",
            "off",
            "Hide What's new popup after updates",
        ),
    ] {
        items.push(CommandItem {
            id: Cow::Borrowed(id),
            title: format!("Show changelog > {label}"),
            subtitle: desc.to_owned(),
            category: "Updates",
            swatch: None,
            action: CommandAction::SetShowChangelog(on),
        });
    }
    items.push(CommandItem {
        id: Cow::Borrowed("about-whats-new"),
        title: "About > What's new".to_owned(),
        subtitle: "Review release notes included in this version".to_owned(),
        category: "About",
        swatch: None,
        action: CommandAction::OpenChangelog,
    });

    items.push(CommandItem {
        id: Cow::Borrowed("action-next"),
        title: "Action > Next test".to_owned(),
        subtitle: "Start a new test with shuffled words".to_owned(),
        category: "Action",
        swatch: None,
        action: CommandAction::NextTest,
    });
    items.push(CommandItem {
        id: Cow::Borrowed("action-repeat"),
        title: "Action > Repeat test".to_owned(),
        subtitle: "Repeat the same word test".to_owned(),
        category: "Action",
        swatch: None,
        action: CommandAction::RepeatTest,
    });
    items.push(CommandItem {
        id: Cow::Borrowed("view-stats"),
        title: "Stats > View statistics & history".to_owned(),
        subtitle: "View all-time metrics, personal bests, and test history".to_owned(),
        category: "Stats",
        swatch: None,
        action: CommandAction::ToggleStats,
    });
    items.push(CommandItem {
        id: Cow::Borrowed("view-settings"),
        title: "Settings > Open settings".to_owned(),
        subtitle: "Themes, font size, caret style, alignment, sounds, and shortcuts".to_owned(),
        category: "Settings",
        swatch: None,
        action: CommandAction::ToggleSettings,
    });

    items
}

pub fn filtered_command_indices(commands: &[CommandItem], query: &str) -> Vec<usize> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut ranked: Vec<(usize, i32)> = commands
        .iter()
        .enumerate()
        .filter_map(|(i, cmd)| cmd.score(trimmed).map(|sc| (i, sc)))
        .collect();
    ranked.sort_by_key(|a| std::cmp::Reverse(a.1));
    ranked.into_iter().take(15).map(|(i, _)| i).collect()
}

pub fn execute_command(s: &mut AppState, action: CommandAction, tx: &mut Tx) {
    s.close_palette(tx);
    match action {
        CommandAction::SetTheme(id) => s.set_theme(id),
        CommandAction::SetWordLimit(l) => s.set_word_limit(l, tx),
        CommandAction::SetTimeLimit(l) => s.set_time_limit(l, tx),
        CommandAction::SetLanguage(lang) => s.set_language(lang, tx),
        CommandAction::TogglePunctuation => s.toggle_punctuation(tx),
        CommandAction::ToggleNumbers => s.toggle_numbers(tx),
        CommandAction::SetMinAccuracy(acc) => s.set_min_accuracy(acc, tx),
        CommandAction::SetSmoothCaret(on) => s.set_smooth_caret(on),
        CommandAction::SetCaretStyle(st) => s.set_caret_style(st),
        CommandAction::SetFontFamily(name) => s.set_font_family(&name),
        CommandAction::SetFontSize(sz) => s.set_font_size(sz, true),
        CommandAction::SetUiScale(pct) => s.set_ui_scale(pct),
        CommandAction::SetShowKeytips(on) => s.set_show_keytips(on),
        CommandAction::SetTransparentBg(on) => s.set_transparent_bg(on),
        CommandAction::SetTextAlign(a) => s.set_text_align(a),
        CommandAction::SetTestWidth(w) => s.set_test_width(w),
        CommandAction::SetSoundPack(pack) => s.set_sound_pack(pack),
        CommandAction::SetSoundVolume(vol) => s.set_sound_volume(vol, true),
        CommandAction::SetCheckUpdates(on) => s.set_check_updates(on),
        CommandAction::SetShowChangelog(on) => s.set_show_changelog(on),
        CommandAction::CheckForUpdates => s.check_updates_manual(tx),
        CommandAction::OpenChangelog => s.open_changelog(tx),
        CommandAction::NextTest => s.restart_test(tx),
        CommandAction::RepeatTest => s.repeat_test(tx),
        CommandAction::ToggleStats => {
            if s.page == Page::Stats {
                s.close_stats(tx);
            } else {
                s.show_stats(tx);
            }
        }
        CommandAction::ToggleSettings => s.toggle_settings(tx),
    }
}

pub fn palette_view(s: &AppState) -> El {
    let t = s.theme();
    let font = s.active_family;
    let query_str = s.palette_query.text.as_str();
    let matches = filtered_command_indices(&s.commands, query_str);
    let selected = if matches.is_empty() {
        0
    } else {
        s.palette_selected.min(matches.len() - 1)
    };

    let search_style = fonts::style(font, 13.0, 400.0).lh(20.0);
    let input = text_input(&s.palette_query, search_style)
        .key("palette-query")
        .label("Search commands")
        .single_line()
        .grow(1.0)
        .color(t.text)
        .caret_color(t.accent)
        .placeholder("Search...", t.text_muted)
        .on_edit(|s: &mut AppState| &mut s.palette_query)
        .on_input_key(|s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| {
            let matches = filtered_command_indices(&s.commands, &s.palette_query.text);
            let count = matches.len();
            match ev.key {
                Key::Escape => {
                    s.close_palette(tx);
                    true
                }
                Key::Down if count > 0 => {
                    let cur = s.palette_selected.min(count - 1);
                    s.palette_selected = (cur + 1) % count;
                    let id = &s.commands[matches[s.palette_selected]].id;
                    tx.scroll_into_view(format!("cmd-{id}"));
                    true
                }
                Key::Up if count > 0 => {
                    let cur = s.palette_selected.min(count - 1);
                    s.palette_selected = (cur + count - 1) % count;
                    let id = &s.commands[matches[s.palette_selected]].id;
                    tx.scroll_into_view(format!("cmd-{id}"));
                    true
                }
                Key::Enter if count > 0 => {
                    let pick = s.palette_selected.min(count - 1);
                    let action = s.commands[matches[pick]].action.clone();
                    execute_command(s, action, tx);
                    true
                }
                Key::Tab => {
                    s.close_palette(tx);
                    true
                }
                Key::Command('k') => {
                    s.close_palette(tx);
                    true
                }
                _ => false,
            }
        });

    let search_box = row()
        .w_full()
        .h(42.0)
        .px(14.0)
        .gap(10.0)
        .items_center()
        .child(icon(&icons::SEARCH, 15.0).color(t.accent.alpha(0.72)))
        .child(input);

    let mut card = col()
        .key("palette-card")
        .w(540.0)
        .radius(10.0)
        .fill(t.surface)
        .shadow(20.0, 45.0, Color::BLACK.alpha(0.55))
        .transition(Transition::none())
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .on_press(|_: &mut AppState| {})
        .child(search_box);

    if !query_str.trim().is_empty() {
        let mut list = col()
            .key("palette-list")
            .w_full()
            .gap(2.0)
            .transition(Transition::none())
            .child_exit(Transition::none())
            .child_exit_motion(Anim::INSTANT);
        if matches.is_empty() {
            list = list.child(
                row().w_full().px(16.0).py(10.0).child(
                    text("No matching commands")
                        .font(fonts::style(font, 12.5, 400.0))
                        .color(t.text_muted),
                ),
            );
        } else {
            for (row_idx, &cmd_idx) in matches.iter().enumerate() {
                let item = &s.commands[cmd_idx];
                let is_sel = row_idx == selected;
                let active = item.is_active(s);
                let display_title = if active {
                    if let Some(sep) = item.title.find(" > ") {
                        format!("{}✓ {}", &item.title[..sep + 3], &item.title[sep + 3..])
                    } else {
                        format!("✓ {}", item.title)
                    }
                } else {
                    item.title.clone()
                };
                let fg = if is_sel { t.surface } else { t.text };
                let bg = if is_sel { t.text } else { Color::TRANSPARENT };
                let action = item.action.clone();
                let swatch = item.swatch.unwrap_or(Color::TRANSPARENT);

                let row_el = row()
                    .key(format!("cmd-{}", item.id))
                    .h(34.0)
                    .mx(6.0)
                    .px(10.0)
                    .gap(10.0)
                    .radius(6.0)
                    .items_center()
                    .fill(bg)
                    .hover(if is_sel { t.text } else { t.sub_surface })
                    .hover_motion(Anim::INSTANT, Anim::INSTANT)
                    .cursor(Cursor::Pointer)
                    .child(
                        el().size(12.0, 12.0)
                            .center()
                            .child(el().size(8.0, 8.0).radius(4.0).fill(swatch)),
                    )
                    .child(
                        text(display_title)
                            .font(fonts::style(font, 12.5, 500.0))
                            .color(fg)
                            .truncate(),
                    )
                    .on_press(move |s: &mut AppState, tx: &mut Tx| {
                        execute_command(s, action.clone(), tx);
                    });
                list = list.child(row_el);
            }
        }
        card = card
            .pb(6.0)
            .child(list.scroll(ScrollSpec::default()).max_h(300.0).min_h(0.0));
    }

    el().key("palette-backdrop")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(Color::BLACK.alpha(0.52))
        .transition(Transition::none())
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .instant_changes()
        .child(
            col()
                .w_full()
                .h_full()
                .items_center()
                .pt(140.0)
                .pb(16.0)
                .child(card),
        )
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            s.close_palette(tx);
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_commands_should_include_all_non_slider_settings_and_fonts() {
        let fonts = vec!["Maple Mono".to_owned(), "Iosevka Term".to_owned()];
        let cmds = build_commands(&fonts);
        let ids: Vec<&str> = cmds.iter().map(|c| c.id.as_ref()).collect();

        for expected in [
            "everforest",
            "font-family-default",
            "font-family-0-maple-mono",
            "font-family-1-iosevka-term",
            "ui-scale-auto",
            "ui-scale-100",
            "ui-scale-110",
            "ui-scale-125",
            "ui-scale-150",
            "transparent-bg-on",
            "transparent-bg-off",
            "updates-check",
            "updates-auto-on",
            "updates-auto-off",
            "updates-changelog-on",
            "updates-changelog-off",
            "about-whats-new",
        ] {
            assert!(ids.contains(&expected), "missing command id: {expected}");
        }

        // Background opacity slider stays out of the command palette.
        assert!(
            !cmds
                .iter()
                .any(|c| c.title.to_lowercase().contains("opacity"))
        );

        let blur_hits = filtered_command_indices(&cmds, "blur");
        assert!(blur_hits.iter().any(|&i| cmds[i].id == "transparent-bg-on"));
    }
}
