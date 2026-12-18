use rune::tok::TextStyle;
use rune::text_input;
use rune::{
    Color, Curve, Cursor, Easing, El, Family, Key, KeyEvent, ScrollSpec, Span, Transition, Tx, col,
    el, rich, row, text,
};

use crate::config::{CaretStyle, PRESET_FONT_SIZES, TestWidth, TextAlign};
use crate::engine::{SUPPORTED_LANGUAGES, TIME_LIMITS, TestMode, WORD_LIMITS, format_language_label};
use crate::icons::icon_search;
use crate::theme::{Theme, themes};
use crate::AppState;

// Keep monospace strictly for the live typing sample and config path; all UI uses Inter.
const MONO_FAMILY: Family = Family::Named("\"JetBrainsMono Nerd Font\", \"JetBrains Mono\", monospace");
const EASE_OUT: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);

const CATEGORIES: [(&str, &str); 7] = [
    ("all", "All"),
    ("theme", "Theme"),
    ("appearance", "Appearance"),
    ("caret", "Caret"),
    ("typing", "Typing"),
    ("sound", "Sound"),
    ("shortcuts", "Shortcuts"),
];

fn nav_tactile(e: El) -> El {
    e.press_scale(0.96).press_motion(
        Curve::tween(0.08, EASE_OUT),
        Curve::tween(0.14, EASE_OUT),
    )
}

fn matches_query(query: &str, terms: &[&str]) -> bool {
    if query.is_empty() {
        return true;
    }
    for tok in query.split_whitespace() {
        let found = terms.iter().any(|t| t.to_lowercase().contains(tok));
        if !found {
            return false;
        }
    }
    true
}

fn group_card(title: &str, meta: Option<String>, theme: &Theme, rows: Vec<El>) -> El {
    let mut header = row()
        .w_full()
        .px(2.0)
        .pb(8.0)
        .items_center()
        .justify_between()
        .child(
            text(title.to_owned())
                .font(TextStyle::new(12.0, 600.0))
                .color(theme.text_subtle),
        );
    if let Some(m) = meta {
        header = header.child(
            text(m)
                .font(TextStyle::new(11.5, 400.0).features("'tnum' 1"))
                .color(theme.text_subtle.alpha(0.7)),
        );
    }

    let mut box_el = col()
        .w_full()
        .px(18.0)
        .radius(12.0)
        .fill(theme.surface.alpha(0.34))
        .border(1.0, Color::WHITE.alpha(0.06));

    let count = rows.len();
    for (idx, r) in rows.into_iter().enumerate() {
        let mut wrap = el().w_full().py(13.0);
        if idx + 1 < count {
            wrap = wrap.border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.045));
        }
        box_el = box_el.child(wrap.child(r));
    }

    col().w_full().gap(0.0).child(header).child(box_el)
}

fn setting_row(label: &str, desc: &str, control: El, theme: &Theme) -> El {
    row()
        .w_full()
        .gap(20.0)
        .items_center()
        .justify_between()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(label.to_owned())
                        .font(TextStyle::new(13.5, 500.0))
                        .color(theme.text),
                )
                .child(
                    text(desc.to_owned())
                        .font(TextStyle::new(12.0, 400.0))
                        .color(theme.text_subtle.alpha(0.8)),
                ),
        )
        .child(control)
}

fn pill_group(children: Vec<El>) -> El {
    let mut g = row().gap(5.0).items_center();
    for c in children {
        g = g.child(c);
    }
    g
}

fn pill(
    key: String,
    label: &str,
    active: bool,
    tnum: bool,
    theme: &Theme,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let base = TextStyle::new(12.0, if active { 600.0 } else { 500.0 });
    let style = if tnum { base.features("'tnum' 1") } else { base };
    let bg = if active {
        theme.accent
    } else {
        Color::WHITE.alpha(0.055)
    };
    let fg = if active {
        theme.accent_fg
    } else {
        theme.text_subtle
    };
    row()
        .key(key)
        .h(28.0)
        .px(11.0)
        .radius(7.0)
        .items_center()
        .justify_center()
        .fill(bg)
        .hover(if active {
            theme.accent
        } else {
            Color::WHITE.alpha(0.10)
        })
        .cursor(Cursor::Pointer)
        .child(text(label.to_owned()).font(style).color(fg).nowrap())
        .on_press(on_press)
}

fn live_preview_card(s: &AppState, theme: &Theme) -> El {
    let fs = s.config.effective_font_size() as f32;
    let preview_fs = (fs * 0.66).clamp(17.0, 28.0);
    let line_h = (preview_fs * 1.32).round();
    let char_w = preview_fs * 0.60;
    let style = TextStyle::new(preview_fs, 400.0).family(MONO_FAMILY).lh(line_h);

    let typed = "the qui";
    let active = "c";
    let rest = "k brown fox";
    let full = format!("{typed}{active}{rest}");
    let spans = vec![
        Span::new(0, typed.len()).color(theme.text),
        Span::new(typed.len(), typed.len() + 1).color(if s.config.caret_style == CaretStyle::Block {
            theme.bg
        } else {
            theme.text_muted
        }),
        Span::new(typed.len() + 1, full.len()).color(theme.text_muted),
    ];

    let caret_x = typed.len() as f32 * char_w;
    let (cx, cy, cw, ch, cr) = match s.config.caret_style {
        CaretStyle::Line => (caret_x, 2.0, 2.5, line_h - 4.0, 1.25),
        CaretStyle::Block => (caret_x, 2.0, char_w, line_h - 4.0, 3.0),
        CaretStyle::Underline => (caret_x, line_h - 4.0, char_w, 2.5, 1.25),
    };

    let sample_w = full.len() as f32 * char_w;
    let sample = el()
        .w(sample_w)
        .h(line_h)
        .child(
            el().size(cw, ch)
                .radius(cr)
                .fill(theme.accent)
                .absolute(cx, cy),
        )
        .child(el().absolute(0.0, 0.0).child(rich(full, spans).font(style).nowrap()));

    let mut stage = row()
        .w_full()
        .px(20.0)
        .py(18.0)
        .radius(12.0)
        .fill(theme.bg)
        .border(1.0, Color::WHITE.alpha(0.07))
        .items_center();

    stage = match s.config.text_align {
        TextAlign::Center => stage.justify_center(),
        TextAlign::Right => stage.justify_end(),
        TextAlign::Left | TextAlign::Justify => stage.justify_start(),
    };

    col()
        .w_full()
        .gap(0.0)
        .child(
            row()
                .w_full()
                .px(2.0)
                .pb(8.0)
                .justify_between()
                .items_center()
                .child(
                    text("Live preview")
                        .font(TextStyle::new(12.0, 600.0))
                        .color(theme.text_subtle),
                )
                .child(
                    text(format!(
                        "{} · {}px · {} · {}",
                        theme.name,
                        s.config.effective_font_size(),
                        s.config.text_align.as_str(),
                        s.config.caret_style.as_str(),
                    ))
                    .font(TextStyle::new(11.5, 400.0).features("'tnum' 1"))
                    .color(theme.text_subtle.alpha(0.7)),
                ),
        )
        .child(stage.child(sample))
}

fn theme_grid_group(
    s: &AppState,
    matching: &[&'static Theme],
    content_w: f32,
    theme: &Theme,
    show_cycle_filler: bool,
) -> El {
    let gap = 8.0_f32;
    let cols = if content_w >= 760.0 { 5 } else { 3 };
    let chip_w = (content_w - (cols - 1) as f32 * gap) / cols as f32;

    let mut grid = col().w_full().gap(gap);
    for chunk in matching.chunks(cols) {
        let mut r = row().w_full().gap(gap).items_center();
        for item in chunk {
            let active = s.config.theme_id == item.id;
            let tid = item.id;
            let dots = row()
                .gap(3.5)
                .items_center()
                .child(el().size(8.0, 8.0).radius(4.0).fill(item.text_muted))
                .child(el().size(8.0, 8.0).radius(4.0).fill(item.accent))
                .child(el().size(8.0, 8.0).radius(4.0).fill(item.text));

            let chip = row()
                .key(format!("set-theme-{tid}"))
                .w(chip_w)
                .h(40.0)
                .px(10.0)
                .gap(6.0)
                .radius(9.0)
                .items_center()
                .justify_between()
                .fill(item.bg)
                .border(
                    if active { 1.5 } else { 1.0 },
                    if active {
                        item.accent
                    } else {
                        Color::WHITE.alpha(0.08)
                    },
                )
                .cursor(Cursor::Pointer)
                .child(
                    text(item.name.to_owned())
                        .font(TextStyle::new(11.5, if active { 600.0 } else { 500.0 }))
                        .color(item.swatch_fg)
                        .truncate(),
                )
                .child(dots)
                .on_press(move |s: &mut AppState, _tx: &mut Tx| s.set_theme(tid));

            r = r.child(chip);
        }

        let rem = cols - chunk.len();
        if rem > 0 {
            if show_cycle_filler {
                let filler_w = rem as f32 * chip_w + (rem - 1) as f32 * gap;
                r = r.child(
                    nav_tactile(
                        row()
                            .key("set-theme-cycle")
                            .w(filler_w)
                            .h(40.0)
                            .px(12.0)
                            .radius(9.0)
                            .items_center()
                            .justify_center()
                            .fill(theme.surface.alpha(0.36))
                            .border(1.0, Color::WHITE.alpha(0.06))
                            .hover(theme.surface.alpha(0.7))
                            .cursor(Cursor::Pointer)
                            .child(
                                text("Next theme · Shift+Tab →")
                                    .font(TextStyle::new(12.0, 500.0))
                                    .color(theme.text_subtle)
                                    .nowrap(),
                            ),
                    )
                    .on_press(|s: &mut AppState, _tx: &mut Tx| {
                        let next = crate::theme::next_theme_id(&s.config.theme_id);
                        s.set_theme(next);
                    }),
                );
            } else {
                for _ in 0..rem {
                    r = r.child(el().w(chip_w).h(40.0));
                }
            }
        }
        grid = grid.child(r);
    }

    let meta = if show_cycle_filler {
        format!("{} · Shift+Tab to cycle", theme.name)
    } else {
        format!("{} matching", matching.len())
    };

    col()
        .w_full()
        .gap(0.0)
        .child(
            row()
                .w_full()
                .px(2.0)
                .pb(8.0)
                .items_center()
                .justify_between()
                .child(
                    text("Theme")
                        .font(TextStyle::new(12.0, 600.0))
                        .color(theme.text_subtle),
                )
                .child(
                    text(meta)
                        .font(TextStyle::new(11.5, 400.0).features("'tnum' 1"))
                        .color(theme.text_subtle.alpha(0.7)),
                ),
        )
        .child(grid)
}

fn shortcut_pair(keys: &str, desc: &str, theme: &Theme) -> El {
    row()
        .grow(1.0)
        .min_w(0.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .child(
            text(desc.to_owned())
                .font(TextStyle::new(12.5, 400.0))
                .color(theme.text_subtle)
                .truncate(),
        )
        .child(
            el().px(8.0)
                .py(3.0)
                .radius(5.0)
                .fill(Color::WHITE.alpha(0.06))
                .border(1.0, Color::WHITE.alpha(0.08))
                .child(
                    text(keys.to_owned())
                        .font(TextStyle::new(11.0, 600.0))
                        .color(theme.text)
                        .nowrap(),
                ),
        )
}

pub fn settings_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let content_w = (win_w - 64.0).clamp(580.0, 920.0);
    let raw_query = s.settings_query.text.trim().to_lowercase();
    let is_searching = !raw_query.is_empty();
    let active_cat = s.settings_category;

    let nav_bar = row()
        .key("settings-nav")
        .w(content_w)
        .pb(14.0)
        .items_center()
        .justify_between()
        .child(
            nav_tactile(
                row()
                    .key("settings-back")
                    .px(10.0)
                    .py(6.0)
                    .gap(6.0)
                    .radius(7.0)
                    .items_center()
                    .cursor(Cursor::Pointer)
                    .hover(Color::WHITE.alpha(0.06))
                    .child(
                        text("← Back")
                            .font(TextStyle::new(13.0, 500.0))
                            .color(theme.text_subtle),
                    )
                    .child(
                        text("esc")
                            .font(TextStyle::new(11.0, 500.0))
                            .color(theme.text_subtle.alpha(0.5)),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.close_settings(tx)),
        )
        .child(
            text("Settings")
                .font(TextStyle::new(15.5, 600.0))
                .color(theme.text),
        )
        .child(
            nav_tactile(
                row()
                    .key("settings-reset")
                    .px(10.0)
                    .py(6.0)
                    .radius(7.0)
                    .fill(if s.reset_confirming {
                        theme.error.alpha(0.18)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(if s.reset_confirming {
                        theme.error.alpha(0.24)
                    } else {
                        Color::WHITE.alpha(0.06)
                    })
                    .cursor(Cursor::Pointer)
                    .child(
                        text(if s.reset_confirming {
                            "Confirm reset?"
                        } else {
                            "Reset defaults"
                        })
                        .font(TextStyle::new(12.5, 500.0))
                        .color(if s.reset_confirming {
                            theme.error
                        } else {
                            theme.text_subtle
                        }),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.click_reset_settings(tx)),
        );

    // Sleek Dribbble-style hero search bar.
    let search_input = text_input(&s.settings_query, TextStyle::new(14.0, 400.0).lh(22.0))
        .key("settings-query")
        .label("Search settings")
        .single_line()
        .grow(1.0)
        .color(theme.text)
        .caret_color(theme.accent)
        .placeholder("Search settings, themes, or shortcuts...", theme.text_muted)
        .on_edit(|s: &mut AppState| &mut s.settings_query)
        .on_input_key(|s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| match ev.key {
            Key::Escape => {
                if !s.settings_query.text.is_empty() {
                    s.clear_settings_query(tx);
                } else {
                    s.close_settings(tx);
                }
                true
            }
            _ => false,
        });

    // Gather filtered themes.
    let include_theme = is_searching || active_cat == "all" || active_cat == "theme";
    let matched_themes: Vec<&'static Theme> = if include_theme {
        themes()
            .iter()
            .filter(|t| {
                if !is_searching {
                    return true;
                }
                matches_query(&raw_query, &["theme", "color", "palette", t.name, t.id, t.description])
            })
            .collect()
    } else {
        Vec::new()
    };

    // Build setting controls.
    let mode_ctrl = pill_group(vec![
        pill("set-mode-words".into(), "Words", s.config.mode == TestMode::Words, false, theme, |s, tx| {
            s.set_mode(TestMode::Words, tx);
        }),
        pill("set-mode-time".into(), "Time", s.config.mode == TestMode::Time, false, theme, |s, tx| {
            s.set_mode(TestMode::Time, tx);
        }),
    ]);

    let limit_ctrl = if s.config.mode == TestMode::Words {
        pill_group(
            WORD_LIMITS
                .iter()
                .map(|&l| {
                    pill(format!("set-limit-w-{l}"), &l.to_string(), s.config.word_limit == l, true, theme, move |s, tx| {
                        s.set_word_limit(l, tx);
                    })
                })
                .collect(),
        )
    } else {
        pill_group(
            TIME_LIMITS
                .iter()
                .map(|&l| {
                    pill(format!("set-limit-t-{l}"), &format!("{l}s"), s.config.time_limit == l, true, theme, move |s, tx| {
                        s.set_time_limit(l, tx);
                    })
                })
                .collect(),
        )
    };

    let lang_ctrl = pill_group(
        SUPPORTED_LANGUAGES
            .iter()
            .map(|&code| {
                let short = code.replace("english_", "EN ");
                pill(format!("set-lang-{code}"), &short, s.config.language == code, true, theme, move |s, tx| {
                    s.set_language(code, tx);
                })
            })
            .collect(),
    );

    let punc_ctrl = pill_group(vec![
        pill("set-punc-off".into(), "Off", !s.config.punctuation, false, theme, |s, tx| {
            if s.config.punctuation {
                s.toggle_punctuation(tx);
            }
        }),
        pill("set-punc-on".into(), "On", s.config.punctuation, false, theme, |s, tx| {
            if !s.config.punctuation {
                s.toggle_punctuation(tx);
            }
        }),
    ]);

    let num_ctrl = pill_group(vec![
        pill("set-num-off".into(), "Off", !s.config.numbers, false, theme, |s, tx| {
            if s.config.numbers {
                s.toggle_numbers(tx);
            }
        }),
        pill("set-num-on".into(), "On", s.config.numbers, false, theme, |s, tx| {
            if !s.config.numbers {
                s.toggle_numbers(tx);
            }
        }),
    ]);

    let min_acc_ctrl = pill_group(
        [0u32, 90, 95, 98, 100]
            .iter()
            .map(|&acc| {
                let lbl = if acc == 0 { "Off".to_owned() } else { format!("{acc}%") };
                pill(format!("set-min-acc-{acc}"), &lbl, s.config.min_accuracy == acc, true, theme, move |s, tx| {
                    s.set_min_accuracy(acc, tx);
                })
            })
            .collect(),
    );

    let cur_fs = s.config.effective_font_size();
    let font_ctrl = pill_group(
        PRESET_FONT_SIZES
            .iter()
            .map(|&sz| {
                pill(format!("set-font-{sz}"), &sz.to_string(), cur_fs == sz, true, theme, move |s, _tx| {
                    s.set_font_size(sz);
                })
            })
            .collect(),
    );

    let align_ctrl = pill_group(
        [
            (TextAlign::Left, "Left"),
            (TextAlign::Center, "Center"),
            (TextAlign::Right, "Right"),
            (TextAlign::Justify, "Justify"),
        ]
        .iter()
        .map(|&(a, lbl)| {
            pill(format!("set-align-{}", a.as_str()), lbl, s.config.text_align == a, false, theme, move |s, _tx| {
                s.set_text_align(a);
            })
        })
        .collect(),
    );

    let width_ctrl = pill_group(
        [
            (TestWidth::Normal, "Normal"),
            (TestWidth::Wide, "Wide"),
            (TestWidth::Max, "Max"),
        ]
        .iter()
        .map(|&(w, lbl)| {
            pill(format!("set-width-{}", w.as_str()), lbl, s.config.test_width == w, false, theme, move |s, _tx| {
                s.set_test_width(w);
            })
        })
        .collect(),
    );

    let caret_style_ctrl = pill_group(
        [
            (CaretStyle::Block, "Block"),
            (CaretStyle::Line, "Line"),
            (CaretStyle::Underline, "Underline"),
        ]
        .iter()
        .map(|&(st, lbl)| {
            pill(format!("set-caret-{}", st.as_str()), lbl, s.config.caret_style == st, false, theme, move |s, _tx| {
                s.set_caret_style(st);
            })
        })
        .collect(),
    );

    let smooth_ctrl = pill_group(vec![
        pill("set-smooth-off".into(), "Off", !s.config.smooth_caret, false, theme, |s, _tx| {
            s.set_smooth_caret(false);
        }),
        pill("set-smooth-on".into(), "On", s.config.smooth_caret, false, theme, |s, _tx| {
            s.set_smooth_caret(true);
        }),
    ]);

    let sound_ctrl = pill_group(
        [
            ("nk_creams", "NK Creams"),
            ("akko_lavenders", "Akko Lavenders"),
            ("off", "Off"),
        ]
        .iter()
        .map(|&(id, lbl)| {
            pill(format!("set-sound-{id}"), lbl, s.sound.pack == id, false, theme, move |s, _tx| {
                s.set_sound_pack(id);
            })
        })
        .collect(),
    );

    let cur_vol = (s.sound.volume * 100.0).round() as u32;
    let vol_ctrl = pill_group(
        [25u32, 50, 75, 100]
            .iter()
            .map(|&v| {
                pill(format!("set-vol-{v}"), &format!("{v}%"), cur_vol == v, true, theme, move |s, _tx| {
                    s.set_sound_volume(v);
                })
            })
            .collect(),
    );

    // Filter each section's rows dynamically.
    let mut appearance_rows = Vec::new();
    if is_searching || active_cat == "all" || active_cat == "appearance" {
        if matches_query(&raw_query, &["appearance", "font", "size", "scale", "text", "zoom"]) {
            appearance_rows.push(setting_row(
                "Font size",
                "Typing arena text size in px (Ctrl+= / - / 0)",
                font_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["appearance", "text", "align", "left", "center", "right", "justify"]) {
            appearance_rows.push(setting_row(
                "Text align",
                "Horizontal alignment across typing lines",
                align_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["appearance", "width", "normal", "wide", "max", "layout", "column"]) {
            appearance_rows.push(setting_row(
                "Test width",
                "Normal 960px · Wide 1250px · Max 1600px",
                width_ctrl,
                theme,
            ));
        }
    }

    let mut caret_rows = Vec::new();
    if is_searching || active_cat == "all" || active_cat == "caret" {
        if matches_query(&raw_query, &["caret", "cursor", "style", "block", "line", "underline"]) {
            caret_rows.push(setting_row(
                "Caret style",
                "Block, vertical line, or underline cursor",
                caret_style_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["caret", "cursor", "smooth", "glide", "animation", "motion"]) {
            caret_rows.push(setting_row(
                "Smooth caret",
                "Glide smoothly between characters while typing",
                smooth_ctrl,
                theme,
            ));
        }
    }

    let mut typing_rows = Vec::new();
    if is_searching || active_cat == "all" || active_cat == "typing" {
        if matches_query(&raw_query, &["typing", "mode", "words", "time", "default", "test"]) {
            typing_rows.push(setting_row(
                "Default mode",
                "Count by words or countdown timer",
                mode_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["typing", "length", "limit", "count", "duration", "seconds", "words", "time"]) {
            typing_rows.push(setting_row(
                "Length",
                "Target word count or duration in seconds",
                limit_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["typing", "language", "english", "dictionary", "words", "vocab", "200", "1k", "5k", "10k"]) {
            typing_rows.push(setting_row(
                "Language",
                &format!("Active list: {}", format_language_label(&s.config.language)),
                lang_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["typing", "punctuation", "comma", "period", "capital", "quotes"]) {
            typing_rows.push(setting_row(
                "Punctuation",
                "Capitalization, commas, periods, and quotes",
                punc_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["typing", "numbers", "digits", "numeric"]) {
            typing_rows.push(setting_row(
                "Numbers",
                "Mix numeric tokens into the word stream",
                num_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["typing", "accuracy", "min", "fail", "threshold", "strict"]) {
            typing_rows.push(setting_row(
                "Min accuracy",
                "Fail test immediately if accuracy drops below threshold",
                min_acc_ctrl,
                theme,
            ));
        }
    }

    let mut sound_rows = Vec::new();
    if is_searching || active_cat == "all" || active_cat == "sound" {
        if matches_query(&raw_query, &["sound", "audio", "click", "switch", "pack", "creams", "lavenders", "mute", "mechanical"]) {
            sound_rows.push(setting_row(
                "Sound pack",
                "Mechanical switch clicks — plays a sample on change",
                sound_ctrl,
                theme,
            ));
        }
        if matches_query(&raw_query, &["sound", "audio", "volume", "gain", "loud", "quiet"]) {
            sound_rows.push(setting_row(
                "Volume",
                "Output gain for keystroke click audio",
                vol_ctrl,
                theme,
            ));
        }
    }

    let all_shortcuts = [
        ("Tab / Ctrl+K", "Command palette"),
        ("Shift+Tab", "Cycle next theme"),
        ("Ctrl+,", "Open or close settings"),
        ("Esc", "Restart test / go back"),
        ("Ctrl+Backspace", "Delete current word"),
        ("Ctrl+= / - / 0", "Scale or reset font size"),
        ("S / P / Enter", "Stats / practice / repeat"),
    ];
    let matched_shortcuts: Vec<(&str, &str)> = if is_searching || active_cat == "all" || active_cat == "shortcuts" {
        all_shortcuts
            .iter()
            .copied()
            .filter(|&(k, d)| matches_query(&raw_query, &["shortcut", "keyboard", "hotkey", "key", k, d]))
            .collect()
    } else {
        Vec::new()
    };

    let total_hits = matched_themes.len()
        + appearance_rows.len()
        + caret_rows.len()
        + typing_rows.len()
        + sound_rows.len()
        + matched_shortcuts.len();

    let mut search_bar = row()
        .key("settings-search-bar")
        .w(content_w)
        .h(46.0)
        .px(16.0)
        .gap(12.0)
        .radius(12.0)
        .items_center()
        .fill(theme.surface.alpha(0.68))
        .border(1.0, Color::WHITE.alpha(0.09))
        .shadow(0.0, 10.0, Color::BLACK.alpha(0.20))
        .child(icon_search(16.0, theme.text_subtle))
        .child(search_input);

    if is_searching {
        let count_lbl = if total_hits == 1 {
            "1 result".to_owned()
        } else {
            format!("{total_hits} results")
        };
        search_bar = search_bar
            .child(
                text(count_lbl)
                    .font(TextStyle::new(11.5, 500.0).features("'tnum' 1"))
                    .color(theme.text_subtle.alpha(0.75))
                    .nowrap(),
            )
            .child(
                el().key("settings-search-clear")
                    .size(22.0, 22.0)
                    .radius(11.0)
                    .center()
                    .fill(Color::WHITE.alpha(0.08))
                    .hover(Color::WHITE.alpha(0.14))
                    .cursor(Cursor::Pointer)
                    .child(
                        text("×")
                            .font(TextStyle::new(13.0, 600.0).lh(14.0))
                            .color(theme.text_subtle),
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_settings_query(tx)),
            );
    }

    let mut cat_strip = row()
        .key("settings-categories")
        .w(content_w)
        .gap(6.0)
        .items_center()
        .opacity(if is_searching { 0.45 } else { 1.0 });
    for (id, label) in CATEGORIES {
        let selected = !is_searching && active_cat == id;
        let cid = id;
        cat_strip = cat_strip.child(
            row()
                .key(format!("set-cat-{id}"))
                .h(30.0)
                .px(12.0)
                .radius(8.0)
                .items_center()
                .fill(if selected {
                    theme.accent.alpha(0.14)
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    1.0,
                    if selected {
                        theme.accent.alpha(0.32)
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .hover(if selected {
                    theme.accent.alpha(0.18)
                } else {
                    Color::WHITE.alpha(0.05)
                })
                .cursor(Cursor::Pointer)
                .child(
                    text(label)
                        .font(TextStyle::new(12.5, if selected { 600.0 } else { 500.0 }))
                        .color(if selected {
                            theme.accent
                        } else {
                            theme.text_subtle
                        })
                        .nowrap(),
                )
                .on_press(move |s: &mut AppState, _tx: &mut Tx| s.set_settings_category(cid)),
        );
    }

    let mut body = col().w(content_w).pt(8.0).pb(48.0).gap(24.0);

    let show_preview = if is_searching {
        !matched_themes.is_empty() || !appearance_rows.is_empty() || !caret_rows.is_empty()
    } else {
        matches!(active_cat, "all" | "theme" | "appearance" | "caret")
    };
    if show_preview {
        body = body.child(live_preview_card(s, theme).key("sec-preview"));
    }

    if !matched_themes.is_empty() {
        body = body.child(
            theme_grid_group(
                s,
                &matched_themes,
                content_w,
                theme,
                !is_searching && matched_themes.len() == themes().len(),
            )
            .key("sec-theme"),
        );
    }
    if !appearance_rows.is_empty() {
        body = body.child(group_card("Appearance", None, theme, appearance_rows).key("sec-appearance"));
    }
    if !caret_rows.is_empty() {
        body = body.child(group_card("Caret", None, theme, caret_rows).key("sec-caret"));
    }
    if !typing_rows.is_empty() {
        body = body.child(group_card("Typing", None, theme, typing_rows).key("sec-typing"));
    }
    if !sound_rows.is_empty() {
        body = body.child(group_card("Sound", None, theme, sound_rows).key("sec-sound"));
    }
    if !matched_shortcuts.is_empty() {
        let mut sc_rows = Vec::new();
        for pair in matched_shortcuts.chunks(2) {
            let mut r = row().w_full().gap(28.0);
            r = r.child(shortcut_pair(pair[0].0, pair[0].1, theme));
            if pair.len() > 1 {
                r = r.child(shortcut_pair(pair[1].0, pair[1].1, theme));
            } else {
                r = r.child(el().grow(1.0).min_w(0.0));
            }
            sc_rows.push(r);
        }
        body = body.child(group_card("Shortcuts", None, theme, sc_rows).key("sec-shortcuts"));
    }

    if total_hits == 0 {
        body = body.child(
            col()
                .key("sec-empty")
                .w_full()
                .py(56.0)
                .gap(12.0)
                .items_center()
                .child(
                    text(format!("No settings match \"{}\"", s.settings_query.text.trim()))
                        .font(TextStyle::new(14.5, 500.0))
                        .color(theme.text),
                )
                .child(
                    text("Try searching for \"font\", \"caret\", \"sound\", \"dracula\", or \"accuracy\".")
                        .font(TextStyle::new(12.5, 400.0))
                        .color(theme.text_subtle),
                )
                .child(
                    nav_tactile(
                        row()
                            .key("settings-empty-clear")
                            .mt(4.0)
                            .h(32.0)
                            .px(14.0)
                            .radius(8.0)
                            .items_center()
                            .fill(theme.surface.alpha(0.75))
                            .border(1.0, Color::WHITE.alpha(0.08))
                            .hover(theme.sub_surface)
                            .cursor(Cursor::Pointer)
                            .child(
                                text("Clear search")
                                    .font(TextStyle::new(12.5, 500.0))
                                    .color(theme.text),
                            ),
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_settings_query(tx)),
                ),
        );
    }

    body = body.child(
        row()
            .key("sec-config")
            .w_full()
            .pt(4.0)
            .justify_center()
            .child(
                text(format!("Config file: {}", s.config.path.display()))
                    .font(TextStyle::new(11.5, 400.0).family(MONO_FAMILY))
                    .color(theme.text_subtle.alpha(0.5)),
            ),
    );

    let mut page = col()
        .key("settings-page")
        .w_full()
        .h_full()
        .fill(theme.bg)
        .items_center()
        .pt(20.0)
        .gap(14.0)
        .transition(Transition::none())
        .child(nav_bar)
        .child(search_bar)
        .child(cat_strip);

    if let Some(msg) = &s.toast_msg {
        page = page.child(
            el().key("settings-toast").child(
                text(msg.clone())
                    .font(TextStyle::new(12.5, 500.0))
                    .color(theme.accent),
            ),
        );
    }

    page.child(
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .items_center()
            .scroll(ScrollSpec::default())
            .child(body),
    )
}
