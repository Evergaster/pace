use rune::tok::TextStyle;
use rune::{
    Color, Curve, Cursor, Easing, El, Family, ScrollSpec, Span, Tx, col, el, rich, row, text,
};

use crate::config::{CaretStyle, PRESET_FONT_SIZES, TestWidth, TextAlign};
use crate::engine::{SUPPORTED_LANGUAGES, TIME_LIMITS, TestMode, WORD_LIMITS, format_language_label};
use crate::theme::{Theme, themes};
use crate::AppState;

const MONO_FAMILY: Family = Family::Named("\"JetBrainsMono Nerd Font\", \"JetBrains Mono\", monospace");
const EASE_OUT: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);

fn nav_tactile(e: El) -> El {
    e.press_scale(0.96).press_motion(
        Curve::tween(0.08, EASE_OUT),
        Curve::tween(0.14, EASE_OUT),
    )
}

fn section_card(title: &str, subtitle: &str, theme: &Theme, rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .px(20.0)
        .py(18.0)
        .gap(0.0)
        .radius(12.0)
        .fill(theme.card_bg)
        .border(1.0, theme.border)
        .child(
            col()
                .pb(14.0)
                .gap(2.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
                .child(
                    text(title.to_owned())
                        .font(TextStyle::new(16.0, 700.0))
                        .color(theme.text),
                )
                .child(
                    text(subtitle.to_owned())
                        .font(TextStyle::new(12.5, 400.0))
                        .color(theme.text_subtle),
                ),
        );

    let count = rows.len();
    for (idx, r) in rows.into_iter().enumerate() {
        let mut wrap = el().w_full().py(12.0);
        if idx + 1 < count {
            wrap = wrap.border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.04));
        }
        card = card.child(wrap.child(r));
    }
    card
}

fn setting_row(label: &str, desc: &str, control: El, theme: &Theme) -> El {
    row()
        .w_full()
        .gap(16.0)
        .items_center()
        .justify_between()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(label.to_owned())
                        .font(TextStyle::new(14.0, 600.0))
                        .color(theme.text),
                )
                .child(
                    text(desc.to_owned())
                        .font(TextStyle::new(12.0, 400.0))
                        .color(theme.text_subtle),
                ),
        )
        .child(control)
}

fn seg_capsule(children: Vec<El>) -> El {
    // Concentric radii: outer 8px, inner pill 5px, padding 3px.
    let mut cap = row()
        .padding(3.0)
        .gap(2.0)
        .radius(8.0)
        .fill(Color::BLACK.alpha(0.28))
        .border(1.0, Color::WHITE.alpha(0.08));
    for c in children {
        cap = cap.child(c);
    }
    cap
}

fn seg_pill(
    key: String,
    label: &str,
    active: bool,
    tnum: bool,
    theme: &Theme,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let style = if tnum {
        TextStyle::new(12.5, if active { 700.0 } else { 500.0 }).features("'tnum' 1")
    } else {
        TextStyle::new(12.5, if active { 700.0 } else { 500.0 })
    };
    let bg = if active {
        theme.accent.alpha(0.16)
    } else {
        Color::TRANSPARENT
    };
    let fg = if active {
        theme.accent
    } else {
        theme.text_subtle
    };
    row()
        .key(key)
        .h(28.0)
        .px(10.0)
        .radius(5.0)
        .items_center()
        .justify_center()
        .fill(bg)
        .hover(if active {
            theme.accent.alpha(0.20)
        } else {
            Color::WHITE.alpha(0.05)
        })
        .cursor(Cursor::Pointer)
        .child(text(label.to_owned()).font(style).color(fg).nowrap())
        .on_press(on_press)
}

fn live_preview_box(s: &AppState, theme: &Theme) -> El {
    let fs = s.config.effective_font_size() as f32;
    let preview_fs = (fs * 0.72).clamp(18.0, 34.0);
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
        .px(18.0)
        .py(18.0)
        .radius(8.0)
        .fill(theme.bg)
        .border(1.0, Color::WHITE.alpha(0.06))
        .items_center();

    stage = match s.config.text_align {
        TextAlign::Center => stage.justify_center(),
        TextAlign::Right => stage.justify_end(),
        TextAlign::Left | TextAlign::Justify => stage.justify_start(),
    };

    col()
        .w_full()
        .gap(6.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text("live preview")
                        .font(TextStyle::new(11.5, 600.0))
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
                    .font(TextStyle::new(11.5, 500.0).features("'tnum' 1"))
                    .color(theme.text_subtle),
                ),
        )
        .child(stage.child(sample))
}

fn theme_grid(s: &AppState, content_w: f32, theme: &Theme) -> El {
    let cols = if content_w >= 800.0 { 4 } else { 3 };
    let mut grid = col().w_full().gap(10.0);

    for chunk in themes().chunks(cols) {
        let mut r = row().w_full().gap(10.0);
        for item in chunk {
            let active = s.config.theme_id == item.id;
            let tid = item.id;
            let dots = row()
                .gap(4.0)
                .items_center()
                .child(
                    el().size(10.0, 10.0)
                        .radius(5.0)
                        .fill(item.bg)
                        .border(1.0, Color::WHITE.alpha(0.18)),
                )
                .child(el().size(10.0, 10.0).radius(5.0).fill(item.text))
                .child(el().size(10.0, 10.0).radius(5.0).fill(item.accent));

            let card = col()
                .key(format!("set-theme-{tid}"))
                .grow(1.0)
                .min_w(0.0)
                .px(12.0)
                .py(10.0)
                .gap(6.0)
                .radius(8.0)
                .fill(if active {
                    theme.accent.alpha(0.10)
                } else {
                    Color::BLACK.alpha(0.20)
                })
                .border(
                    1.0,
                    if active {
                        theme.accent.alpha(0.75)
                    } else {
                        Color::WHITE.alpha(0.06)
                    },
                )
                .hover(if active {
                    theme.accent.alpha(0.14)
                } else {
                    Color::WHITE.alpha(0.05)
                })
                .cursor(Cursor::Pointer)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(dots)
                        .child(
                            text(if active { "✓" } else { "" })
                                .font(TextStyle::new(11.5, 700.0))
                                .color(theme.accent),
                        ),
                )
                .child(
                    text(item.name.to_owned())
                        .font(TextStyle::new(12.5, if active { 700.0 } else { 500.0 }))
                        .color(if active { theme.accent } else { theme.text })
                        .truncate(),
                )
                .on_press(move |s: &mut AppState, _tx: &mut Tx| s.set_theme(tid));

            r = r.child(card);
        }
        // Keep incomplete final row aligned to grid columns.
        for _ in chunk.len()..cols {
            r = r.child(el().grow(1.0).min_w(0.0));
        }
        grid = grid.child(r);
    }

    col()
        .w_full()
        .px(20.0)
        .py(18.0)
        .gap(14.0)
        .radius(12.0)
        .fill(theme.card_bg)
        .border(1.0, theme.border)
        .child(
            col()
                .gap(2.0)
                .child(
                    text("Theme")
                        .font(TextStyle::new(16.0, 700.0))
                        .color(theme.text),
                )
                .child(
                    text("Switch instantly across all 13 themes — or press shift+tab anytime")
                        .font(TextStyle::new(12.5, 400.0))
                        .color(theme.text_subtle),
                ),
        )
        .child(grid)
}

fn shortcut_row(keys: &str, desc: &str, theme: &Theme) -> El {
    row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(12.0)
        .child(
            text(desc.to_owned())
                .font(TextStyle::new(13.0, 400.0))
                .color(theme.text),
        )
        .child(
            el().px(8.0)
                .py(3.0)
                .radius(5.0)
                .fill(theme.surface)
                .border(1.0, theme.border)
                .child(
                    text(keys.to_owned())
                        .font(TextStyle::new(11.5, 600.0).family(MONO_FAMILY))
                        .color(theme.text_subtle),
                ),
        )
}

pub fn settings_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let content_w = (win_w - 64.0).clamp(620.0, 880.0);

    let nav_bar = row()
        .key("settings-nav")
        .w(content_w)
        .pb(14.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.08))
        .child(
            nav_tactile(
                row()
                    .key("settings-back")
                    .px(14.0)
                    .py(6.0)
                    .radius(6.0)
                    .cursor(Cursor::Pointer)
                    .hover(theme.surface)
                    .child(
                        text("← Back (esc)")
                            .font(TextStyle::new(14.0, 500.0))
                            .color(theme.text_subtle),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.close_settings(tx)),
        )
        .child(
            text("Settings")
                .font(TextStyle::new(24.0, 800.0))
                .color(theme.text),
        )
        .child(
            nav_tactile(
                row()
                    .key("settings-reset")
                    .px(14.0)
                    .py(6.0)
                    .radius(6.0)
                    .fill(if s.reset_confirming {
                        theme.error.alpha(0.2)
                    } else {
                        theme.surface
                    })
                    .hover(theme.sub_surface)
                    .cursor(Cursor::Pointer)
                    .child(
                        text(if s.reset_confirming {
                            "Confirm Reset?"
                        } else {
                            "Reset Defaults"
                        })
                        .font(TextStyle::new(12.0, 600.0))
                        .color(if s.reset_confirming {
                            theme.error
                        } else {
                            theme.text_subtle
                        }),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.click_reset_settings(tx)),
        );

    let mode_ctrl = seg_capsule(vec![
        seg_pill(
            "set-mode-words".into(),
            "words",
            s.config.mode == TestMode::Words,
            false,
            theme,
            |s, tx| s.set_mode(TestMode::Words, tx),
        ),
        seg_pill(
            "set-mode-time".into(),
            "time",
            s.config.mode == TestMode::Time,
            false,
            theme,
            |s, tx| s.set_mode(TestMode::Time, tx),
        ),
    ]);

    let limit_ctrl = if s.config.mode == TestMode::Words {
        seg_capsule(
            WORD_LIMITS
                .iter()
                .map(|&l| {
                    seg_pill(
                        format!("set-limit-w-{l}"),
                        &l.to_string(),
                        s.config.word_limit == l,
                        true,
                        theme,
                        move |s, tx| s.set_word_limit(l, tx),
                    )
                })
                .collect(),
        )
    } else {
        seg_capsule(
            TIME_LIMITS
                .iter()
                .map(|&l| {
                    seg_pill(
                        format!("set-limit-t-{l}"),
                        &format!("{l}s"),
                        s.config.time_limit == l,
                        true,
                        theme,
                        move |s, tx| s.set_time_limit(l, tx),
                    )
                })
                .collect(),
        )
    };

    let lang_ctrl = seg_capsule(
        SUPPORTED_LANGUAGES
            .iter()
            .map(|&code| {
                let short = code.replace("english_", "en ");
                seg_pill(
                    format!("set-lang-{code}"),
                    &short,
                    s.config.language == code,
                    true,
                    theme,
                    move |s, tx| s.set_language(code, tx),
                )
            })
            .collect(),
    );

    let punc_ctrl = seg_capsule(vec![
        seg_pill(
            "set-punc-off".into(),
            "off",
            !s.config.punctuation,
            false,
            theme,
            |s, tx| {
                if s.config.punctuation {
                    s.toggle_punctuation(tx);
                }
            },
        ),
        seg_pill(
            "set-punc-on".into(),
            "on",
            s.config.punctuation,
            false,
            theme,
            |s, tx| {
                if !s.config.punctuation {
                    s.toggle_punctuation(tx);
                }
            },
        ),
    ]);

    let num_ctrl = seg_capsule(vec![
        seg_pill(
            "set-num-off".into(),
            "off",
            !s.config.numbers,
            false,
            theme,
            |s, tx| {
                if s.config.numbers {
                    s.toggle_numbers(tx);
                }
            },
        ),
        seg_pill(
            "set-num-on".into(),
            "on",
            s.config.numbers,
            false,
            theme,
            |s, tx| {
                if !s.config.numbers {
                    s.toggle_numbers(tx);
                }
            },
        ),
    ]);

    let min_acc_ctrl = seg_capsule(
        [0u32, 90, 95, 98, 100]
            .iter()
            .map(|&acc| {
                let lbl = if acc == 0 {
                    "off".to_owned()
                } else {
                    format!("{acc}%")
                };
                seg_pill(
                    format!("set-min-acc-{acc}"),
                    &lbl,
                    s.config.min_accuracy == acc,
                    true,
                    theme,
                    move |s, tx| s.set_min_accuracy(acc, tx),
                )
            })
            .collect(),
    );

    let font_labels = ["1 · 26", "1.25 · 30", "1.5 · 36", "2 · 42", "2.5 · 52"];
    let cur_fs = s.config.effective_font_size();
    let font_ctrl = seg_capsule(
        PRESET_FONT_SIZES
            .iter()
            .zip(font_labels)
            .map(|(&sz, lbl)| {
                seg_pill(
                    format!("set-font-{sz}"),
                    lbl,
                    cur_fs == sz,
                    true,
                    theme,
                    move |s, _tx| s.set_font_size(sz),
                )
            })
            .collect(),
    );

    let align_ctrl = seg_capsule(
        [
            TextAlign::Left,
            TextAlign::Center,
            TextAlign::Right,
            TextAlign::Justify,
        ]
        .iter()
        .map(|&a| {
            seg_pill(
                format!("set-align-{}", a.as_str()),
                a.as_str(),
                s.config.text_align == a,
                false,
                theme,
                move |s, _tx| s.set_text_align(a),
            )
        })
        .collect(),
    );

    let width_ctrl = seg_capsule(
        [
            (TestWidth::Normal, "normal · 960"),
            (TestWidth::Wide, "wide · 1250"),
            (TestWidth::Max, "max · 1600"),
        ]
        .iter()
        .map(|&(w, lbl)| {
            seg_pill(
                format!("set-width-{}", w.as_str()),
                lbl,
                s.config.test_width == w,
                true,
                theme,
                move |s, _tx| s.set_test_width(w),
            )
        })
        .collect(),
    );

    let caret_style_ctrl = seg_capsule(
        [CaretStyle::Block, CaretStyle::Line, CaretStyle::Underline]
            .iter()
            .map(|&st| {
                seg_pill(
                    format!("set-caret-{}", st.as_str()),
                    st.as_str(),
                    s.config.caret_style == st,
                    false,
                    theme,
                    move |s, _tx| s.set_caret_style(st),
                )
            })
            .collect(),
    );

    let smooth_ctrl = seg_capsule(vec![
        seg_pill(
            "set-smooth-off".into(),
            "off",
            !s.config.smooth_caret,
            false,
            theme,
            |s, _tx| s.set_smooth_caret(false),
        ),
        seg_pill(
            "set-smooth-on".into(),
            "on",
            s.config.smooth_caret,
            false,
            theme,
            |s, _tx| s.set_smooth_caret(true),
        ),
    ]);

    let sound_ctrl = seg_capsule(
        [
            ("nk_creams", "nk creams"),
            ("akko_lavenders", "akko lavenders"),
            ("off", "off"),
        ]
        .iter()
        .map(|&(id, lbl)| {
            seg_pill(
                format!("set-sound-{id}"),
                lbl,
                s.sound.pack == id,
                false,
                theme,
                move |s, _tx| s.set_sound_pack(id),
            )
        })
        .collect(),
    );

    let cur_vol = (s.sound.volume * 100.0).round() as u32;
    let vol_ctrl = seg_capsule(
        [25u32, 50, 75, 100]
            .iter()
            .map(|&v| {
                seg_pill(
                    format!("set-vol-{v}"),
                    &format!("{v}%"),
                    cur_vol == v,
                    true,
                    theme,
                    move |s, _tx| s.set_sound_volume(v),
                )
            })
            .collect(),
    );

    let appearance_card = section_card(
        "Appearance",
        "Typography, alignment, and line width for the typing arena",
        theme,
        vec![
            live_preview_box(s, theme),
            setting_row("Font size", "Scale typing text (ctrl+= / ctrl+- / ctrl+0)", font_ctrl, theme),
            setting_row("Text align", "Horizontal alignment across lines", align_ctrl, theme),
            setting_row("Test width", "Maximum width of the typing column", width_ctrl, theme),
        ],
    );

    let typing_card = section_card(
        "Typing & Mode",
        "Default test rules, vocabulary, and modifiers",
        theme,
        vec![
            setting_row("Default mode", "Count by words or countdown timer", mode_ctrl, theme),
            setting_row("Length", "Target word count or duration in seconds", limit_ctrl, theme),
            setting_row(
                "Language",
                &format!("Active list: {}", format_language_label(&s.config.language)),
                lang_ctrl,
                theme,
            ),
            setting_row("Punctuation", "Capitalization, periods, commas, and quotes", punc_ctrl, theme),
            setting_row("Numbers", "Intermix digits and numbers with words", num_ctrl, theme),
            setting_row("Min accuracy", "Fail test immediately if accuracy drops below threshold", min_acc_ctrl, theme),
        ],
    );

    let caret_card = section_card(
        "Caret",
        "Cursor shape and gliding behavior",
        theme,
        vec![
            setting_row("Caret style", "Block, vertical line, or underline cursor", caret_style_ctrl, theme),
            setting_row("Smooth caret", "Glide horizontally between characters while typing", smooth_ctrl, theme),
        ],
    );

    let sound_card = section_card(
        "Sound",
        "Mechanical switch clicks played per keystroke",
        theme,
        vec![
            setting_row("Sound pack", "Selecting a pack plays a sample click", sound_ctrl, theme),
            setting_row("Volume", "Output gain for key click effects", vol_ctrl, theme),
        ],
    );

    let shortcuts_card = section_card(
        "Keyboard Shortcuts",
        "Fast controls available everywhere in pace",
        theme,
        vec![
            shortcut_row("tab / ctrl+k", "Open command palette", theme),
            shortcut_row("shift+tab", "Cycle next theme", theme),
            shortcut_row("ctrl+,", "Open or close settings", theme),
            shortcut_row("esc", "Restart test / go back", theme),
            shortcut_row("ctrl+backspace", "Delete current word", theme),
            shortcut_row("ctrl+= / - / 0", "Increase, decrease, or reset font size", theme),
            shortcut_row("s / p / enter", "Stats, practice errors, or repeat (on results)", theme),
        ],
    );

    let mut page = col()
        .key("settings-page")
        .w_full()
        .h_full()
        .items_center()
        .pt(24.0)
        .child(nav_bar);

    if let Some(msg) = &s.toast_msg {
        page = page.child(
            el().key("settings-toast")
                .pt(8.0)
                .child(
                    text(msg.clone())
                        .font(TextStyle::new(12.5, 500.0))
                        .color(theme.accent),
                ),
        );
    }

    let body = col()
        .w(content_w)
        .py(18.0)
        .pb(48.0)
        .gap(20.0)
        .child(theme_grid(s, content_w, theme))
        .child(appearance_card)
        .child(caret_card)
        .child(typing_card)
        .child(sound_card)
        .child(shortcuts_card)
        .child(
            row()
                .w_full()
                .pt(4.0)
                .justify_center()
                .child(
                    text(format!("config: {}", s.config.path.display()))
                        .font(TextStyle::new(11.5, 400.0).family(MONO_FAMILY))
                        .color(theme.text_subtle.alpha(0.65)),
                ),
        );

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
