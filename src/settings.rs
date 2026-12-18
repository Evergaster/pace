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

fn section_block(title: &str, hint: Option<&str>, theme: &Theme, rows: Vec<El>) -> El {
    let mut header = row()
        .w_full()
        .pb(8.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
        .child(
            text(title.to_owned())
                .font(TextStyle::new(13.0, 600.0).family(MONO_FAMILY))
                .color(theme.accent),
        );

    if let Some(h) = hint {
        header = header.child(
            text(h.to_owned())
                .font(TextStyle::new(11.0, 400.0).family(MONO_FAMILY))
                .color(theme.text_subtle.alpha(0.7)),
        );
    }

    let mut block = col().w_full().gap(0.0).child(header);
    let count = rows.len();
    for (idx, r) in rows.into_iter().enumerate() {
        let mut wrap = el().w_full().py(10.0);
        if idx + 1 < count {
            wrap = wrap.border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.035));
        }
        block = block.child(wrap.child(r));
    }
    block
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
                        .font(TextStyle::new(13.5, 600.0).family(MONO_FAMILY))
                        .color(theme.text),
                )
                .child(
                    text(desc.to_owned())
                        .font(TextStyle::new(11.5, 400.0))
                        .color(theme.text_subtle.alpha(0.85)),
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
    let base = TextStyle::new(12.0, if active { 700.0 } else { 500.0 }).family(MONO_FAMILY);
    let style = if tnum { base.features("'tnum' 1") } else { base };
    let bg = if active {
        theme.accent
    } else {
        theme.surface.alpha(0.58)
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
        .radius(6.0)
        .items_center()
        .justify_center()
        .fill(bg)
        .hover(if active {
            theme.accent
        } else {
            theme.sub_surface
        })
        .cursor(Cursor::Pointer)
        .child(text(label.to_owned()).font(style).color(fg).nowrap())
        .on_press(on_press)
}

fn live_preview_strip(s: &AppState, theme: &Theme) -> El {
    let fs = s.config.effective_font_size() as f32;
    let preview_fs = (fs * 0.68).clamp(17.0, 30.0);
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
        .py(16.0)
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
                    text("preview")
                        .font(TextStyle::new(11.0, 500.0).family(MONO_FAMILY))
                        .color(theme.text_subtle.alpha(0.75)),
                )
                .child(
                    text(format!(
                        "{} · {}px · {} · {} · {}",
                        theme.name.to_lowercase(),
                        s.config.effective_font_size(),
                        s.config.text_align.as_str(),
                        s.config.test_width.as_str(),
                        s.config.caret_style.as_str(),
                    ))
                    .font(TextStyle::new(11.0, 400.0).family(MONO_FAMILY).features("'tnum' 1"))
                    .color(theme.text_subtle.alpha(0.75)),
                ),
        )
        .child(stage.child(sample))
}

fn theme_section(s: &AppState, content_w: f32, theme: &Theme) -> El {
    let gap = 8.0_f32;
    let cols = if content_w >= 760.0 { 5 } else { 3 };
    let chip_w = (content_w - (cols - 1) as f32 * gap) / cols as f32;

    let mut grid = col().w_full().gap(gap);
    for chunk in themes().chunks(cols) {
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
                .h(38.0)
                .px(11.0)
                .gap(8.0)
                .radius(7.0)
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
                    text(item.name.to_lowercase())
                        .font(TextStyle::new(11.5, if active { 700.0 } else { 500.0 }).family(MONO_FAMILY))
                        .color(if active { item.accent } else { item.swatch_fg })
                        .truncate(),
                )
                .child(dots)
                .on_press(move |s: &mut AppState, _tx: &mut Tx| s.set_theme(tid));

            r = r.child(chip);
        }

        // Fill remaining columns with a symmetrical cycle-theme action button (no lonely orphan).
        let rem = cols - chunk.len();
        if rem > 0 {
            let filler_w = rem as f32 * chip_w + (rem - 1) as f32 * gap;
            r = r.child(
                nav_tactile(
                    row()
                        .key("set-theme-cycle")
                        .w(filler_w)
                        .h(38.0)
                        .px(12.0)
                        .radius(7.0)
                        .items_center()
                        .justify_center()
                        .fill(theme.surface.alpha(0.32))
                        .border(1.0, Color::WHITE.alpha(0.06))
                        .hover(theme.surface.alpha(0.65))
                        .cursor(Cursor::Pointer)
                        .child(
                            text("next theme  (shift+tab) →")
                                .font(TextStyle::new(11.5, 500.0).family(MONO_FAMILY))
                                .color(theme.text_subtle)
                                .nowrap(),
                        ),
                )
                .on_press(|s: &mut AppState, _tx: &mut Tx| {
                    let next = crate::theme::next_theme_id(&s.config.theme_id);
                    s.set_theme(next);
                }),
            );
        }
        grid = grid.child(r);
    }

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .pb(8.0)
                .items_center()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
                .child(
                    text("theme")
                        .font(TextStyle::new(13.0, 600.0).family(MONO_FAMILY))
                        .color(theme.accent),
                )
                .child(
                    text(format!("{} · shift+tab to cycle", theme.name.to_lowercase()))
                        .font(TextStyle::new(11.0, 400.0).family(MONO_FAMILY))
                        .color(theme.text_subtle.alpha(0.75)),
                ),
        )
        .child(grid)
}

fn shortcut_pair(keys: &str, desc: &str, theme: &Theme) -> El {
    row()
        .grow(1.0)
        .min_w(0.0)
        .py(7.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .child(
            text(desc.to_owned())
                .font(TextStyle::new(12.0, 400.0))
                .color(theme.text_subtle)
                .truncate(),
        )
        .child(
            el().px(7.0)
                .py(2.5)
                .radius(4.0)
                .fill(theme.surface.alpha(0.65))
                .child(
                    text(keys.to_owned())
                        .font(TextStyle::new(11.0, 500.0).family(MONO_FAMILY))
                        .color(theme.text)
                        .nowrap(),
                ),
        )
}

pub fn settings_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let content_w = (win_w - 64.0).clamp(580.0, 920.0);

    let nav_bar = row()
        .key("settings-nav")
        .w(content_w)
        .pb(12.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
        .child(
            nav_tactile(
                row()
                    .key("settings-back")
                    .px(10.0)
                    .py(6.0)
                    .radius(6.0)
                    .cursor(Cursor::Pointer)
                    .hover(Color::WHITE.alpha(0.05))
                    .child(
                        text("← back (esc)")
                            .font(TextStyle::new(12.5, 500.0).family(MONO_FAMILY))
                            .color(theme.text_subtle),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.close_settings(tx)),
        )
        .child(
            text("settings")
                .font(TextStyle::new(16.0, 700.0).family(MONO_FAMILY))
                .color(theme.text),
        )
        .child(
            nav_tactile(
                row()
                    .key("settings-reset")
                    .px(10.0)
                    .py(6.0)
                    .radius(6.0)
                    .fill(if s.reset_confirming {
                        theme.error.alpha(0.18)
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(if s.reset_confirming {
                        theme.error.alpha(0.24)
                    } else {
                        Color::WHITE.alpha(0.05)
                    })
                    .cursor(Cursor::Pointer)
                    .child(
                        text(if s.reset_confirming {
                            "confirm reset?"
                        } else {
                            "reset defaults"
                        })
                        .font(TextStyle::new(12.0, 500.0).family(MONO_FAMILY))
                        .color(if s.reset_confirming {
                            theme.error
                        } else {
                            theme.text_subtle
                        }),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.click_reset_settings(tx)),
        );

    let mode_ctrl = pill_group(vec![
        pill(
            "set-mode-words".into(),
            "words",
            s.config.mode == TestMode::Words,
            false,
            theme,
            |s, tx| s.set_mode(TestMode::Words, tx),
        ),
        pill(
            "set-mode-time".into(),
            "time",
            s.config.mode == TestMode::Time,
            false,
            theme,
            |s, tx| s.set_mode(TestMode::Time, tx),
        ),
    ]);

    let limit_ctrl = if s.config.mode == TestMode::Words {
        pill_group(
            WORD_LIMITS
                .iter()
                .map(|&l| {
                    pill(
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
        pill_group(
            TIME_LIMITS
                .iter()
                .map(|&l| {
                    pill(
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

    let lang_ctrl = pill_group(
        SUPPORTED_LANGUAGES
            .iter()
            .map(|&code| {
                let short = code.replace("english_", "en ");
                pill(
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

    let punc_ctrl = pill_group(vec![
        pill(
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
        pill(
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

    let num_ctrl = pill_group(vec![
        pill(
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
        pill(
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

    let min_acc_ctrl = pill_group(
        [0u32, 90, 95, 98, 100]
            .iter()
            .map(|&acc| {
                let lbl = if acc == 0 {
                    "off".to_owned()
                } else {
                    format!("{acc}%")
                };
                pill(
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

    let cur_fs = s.config.effective_font_size();
    let font_ctrl = pill_group(
        PRESET_FONT_SIZES
            .iter()
            .map(|&sz| {
                pill(
                    format!("set-font-{sz}"),
                    &sz.to_string(),
                    cur_fs == sz,
                    true,
                    theme,
                    move |s, _tx| s.set_font_size(sz),
                )
            })
            .collect(),
    );

    let align_ctrl = pill_group(
        [
            TextAlign::Left,
            TextAlign::Center,
            TextAlign::Right,
            TextAlign::Justify,
        ]
        .iter()
        .map(|&a| {
            pill(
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

    let width_ctrl = pill_group(
        [TestWidth::Normal, TestWidth::Wide, TestWidth::Max]
            .iter()
            .map(|&w| {
                pill(
                    format!("set-width-{}", w.as_str()),
                    w.as_str(),
                    s.config.test_width == w,
                    false,
                    theme,
                    move |s, _tx| s.set_test_width(w),
                )
            })
            .collect(),
    );

    let caret_style_ctrl = pill_group(
        [CaretStyle::Block, CaretStyle::Line, CaretStyle::Underline]
            .iter()
            .map(|&st| {
                pill(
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

    let smooth_ctrl = pill_group(vec![
        pill(
            "set-smooth-off".into(),
            "off",
            !s.config.smooth_caret,
            false,
            theme,
            |s, _tx| s.set_smooth_caret(false),
        ),
        pill(
            "set-smooth-on".into(),
            "on",
            s.config.smooth_caret,
            false,
            theme,
            |s, _tx| s.set_smooth_caret(true),
        ),
    ]);

    let sound_ctrl = pill_group(
        [
            ("nk_creams", "nk creams"),
            ("akko_lavenders", "akko lavenders"),
            ("off", "off"),
        ]
        .iter()
        .map(|&(id, lbl)| {
            pill(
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
    let vol_ctrl = pill_group(
        [25u32, 50, 75, 100]
            .iter()
            .map(|&v| {
                pill(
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

    let appearance_sec = section_block(
        "appearance",
        Some("ctrl+= / - / 0 scales font"),
        theme,
        vec![
            setting_row("font size", "typing arena text size in px", font_ctrl, theme),
            setting_row("text align", "horizontal alignment per line", align_ctrl, theme),
            setting_row("test width", "normal 960px · wide 1250px · max 1600px", width_ctrl, theme),
        ],
    );

    let caret_sec = section_block(
        "caret",
        None,
        theme,
        vec![
            setting_row("caret style", "block, vertical line, or underline", caret_style_ctrl, theme),
            setting_row("smooth caret", "glide smoothly between characters", smooth_ctrl, theme),
        ],
    );

    let typing_sec = section_block(
        "typing",
        None,
        theme,
        vec![
            setting_row("default mode", "count by words or countdown timer", mode_ctrl, theme),
            setting_row("length", "target words or duration in seconds", limit_ctrl, theme),
            setting_row(
                "language",
                &format!("active list: {}", format_language_label(&s.config.language).to_lowercase()),
                lang_ctrl,
                theme,
            ),
            setting_row("punctuation", "capitalization, commas, periods, quotes", punc_ctrl, theme),
            setting_row("numbers", "mix numeric tokens into the word stream", num_ctrl, theme),
            setting_row("min accuracy", "fail test immediately below threshold", min_acc_ctrl, theme),
        ],
    );

    let sound_sec = section_block(
        "sound",
        Some("plays sample on change"),
        theme,
        vec![
            setting_row("sound pack", "mechanical switch clicks per keystroke", sound_ctrl, theme),
            setting_row("volume", "output gain for click audio", vol_ctrl, theme),
        ],
    );

    let shortcut_pairs = [
        ("tab / ctrl+k", "command palette"),
        ("shift+tab", "next theme"),
        ("ctrl+,", "open / close settings"),
        ("esc", "restart test / back"),
        ("ctrl+backspace", "delete word"),
        ("ctrl+= / - / 0", "scale / reset font"),
        ("s / p / enter", "stats / practice / repeat"),
    ];
    let mut shortcut_rows = Vec::new();
    for pair in shortcut_pairs.chunks(2) {
        let mut r = row().w_full().gap(32.0);
        r = r.child(shortcut_pair(pair[0].0, pair[0].1, theme));
        if pair.len() > 1 {
            r = r.child(shortcut_pair(pair[1].0, pair[1].1, theme));
        } else {
            r = r.child(el().grow(1.0).min_w(0.0));
        }
        shortcut_rows.push(r);
    }

    let shortcuts_sec = section_block("shortcuts", None, theme, shortcut_rows);

    let mut page = col()
        .key("settings-page")
        .w_full()
        .h_full()
        .items_center()
        .pt(20.0)
        .child(nav_bar);

    if let Some(msg) = &s.toast_msg {
        page = page.child(
            el().key("settings-toast")
                .pt(8.0)
                .child(
                    text(msg.clone())
                        .font(TextStyle::new(12.0, 500.0).family(MONO_FAMILY))
                        .color(theme.accent),
                ),
        );
    }

    let body = col()
        .w(content_w)
        .py(18.0)
        .pb(48.0)
        .gap(26.0)
        .child(live_preview_strip(s, theme))
        .child(theme_section(s, content_w, theme))
        .child(appearance_sec)
        .child(caret_sec)
        .child(typing_sec)
        .child(sound_sec)
        .child(shortcuts_sec)
        .child(
            row()
                .w_full()
                .pt(4.0)
                .justify_center()
                .child(
                    text(format!("config: {}", s.config.path.display()))
                        .font(TextStyle::new(11.0, 400.0).family(MONO_FAMILY))
                        .color(theme.text_subtle.alpha(0.55)),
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
