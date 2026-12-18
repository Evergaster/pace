use rune::text_input;
use rune::tok::TextStyle;
use rune::{
    Align, Anim, Color, Curve, Cursor, Easing, El, Family, Key, KeyEvent, ScrollSpec, Side, Span,
    Transition, Tx, col, el, rich, row, text,
};

use crate::config::{CaretStyle, PRESET_FONT_SIZES, TestWidth, TextAlign};
use crate::engine::{SUPPORTED_LANGUAGES, TIME_LIMITS, TestMode, WORD_LIMITS, format_language_label};
use crate::icons::{
    icon_arrow_left, icon_check, icon_chevron_down, icon_command, icon_info, icon_keyboard,
    icon_palette, icon_search, icon_sliders, icon_volume,
};
use crate::theme::{Theme, themes};
use crate::AppState;

const MONO_FAMILY: Family = Family::Named("\"JetBrainsMono Nerd Font\", \"JetBrains Mono\", monospace");
const EASE_OUT: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);

fn mono(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(MONO_FAMILY)
}

fn mono_tnum(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
        .family(MONO_FAMILY)
        .features("'tnum' 1")
}

fn tactile(e: El) -> El {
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
        if !terms.iter().any(|t| t.to_lowercase().contains(tok)) {
            return false;
        }
    }
    true
}

fn theme_dots(t: &Theme, size: f32) -> El {
    row()
        .gap(3.0)
        .items_center()
        .child(
            el().size(size, size)
                .radius(size / 2.0)
                .fill(t.bg)
                .border(1.0, Color::WHITE.alpha(0.22)),
        )
        .child(el().size(size, size).radius(size / 2.0).fill(t.text))
        .child(el().size(size, size).radius(size / 2.0).fill(t.accent))
}

fn round_toggle(
    key: &'static str,
    on: bool,
    theme: &Theme,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let track_bg = if on {
        theme.accent
    } else {
        Color::WHITE.alpha(0.14)
    };
    let thumb_bg = if on {
        theme.accent_fg
    } else {
        Color::WHITE.alpha(0.92)
    };
    let thumb_x = if on { 20.0 } else { 3.0 };

    el().key(key)
        .w(39.0)
        .h(22.0)
        .radius(11.0)
        .fill(track_bg)
        .border(
            1.0,
            if on {
                theme.accent
            } else {
                Color::WHITE.alpha(0.08)
            },
        )
        .cursor(Cursor::Pointer)
        .child(
            el().key(format!("{key}-knob"))
                .size(16.0, 16.0)
                .radius(8.0)
                .fill(thumb_bg)
                .absolute(thumb_x, 2.0)
                .frame_motion(Curve::tween(0.12, EASE_OUT)),
        )
        .on_press(on_press)
}

fn dropdown_trigger(
    key: &'static str,
    dd_id: &'static str,
    open: bool,
    prefix: Option<El>,
    label: &str,
    theme: &Theme,
) -> El {
    let mut inner = row().gap(8.0).items_center();
    if let Some(p) = prefix {
        inner = inner.child(p);
    }
    inner = inner
        .child(
            text(label.to_owned())
                .font(mono_tnum(12.0, 500.0))
                .color(theme.text)
                .nowrap(),
        )
        .child(icon_chevron_down(
            13.0,
            if open {
                theme.accent
            } else {
                theme.text_subtle
            },
        ));

    row()
        .key(key)
        .h(32.0)
        .px(10.0)
        .radius(7.0)
        .items_center()
        .fill(if open {
            Color::WHITE.alpha(0.08)
        } else {
            Color::TRANSPARENT
        })
        .hover(Color::WHITE.alpha(0.07))
        .cursor(Cursor::Pointer)
        .child(inner)
        .on_press(move |s: &mut AppState, _tx: &mut Tx| s.toggle_settings_dropdown(dd_id))
}

fn caret_card(
    style: CaretStyle,
    label: &str,
    selected: bool,
    theme: &Theme,
) -> El {
    let typed = "the ";
    let active = "q";
    let rest = "uick";
    let full = format!("{typed}{active}{rest}");
    let fs = 11.5_f32;
    let char_w = fs * 0.60;
    let lh = 16.0_f32;
    let t_style = mono(fs, 400.0).lh(lh);
    let spans = vec![
        Span::new(0, typed.len()).color(theme.text.alpha(0.85)),
        Span::new(typed.len(), typed.len() + 1).color(if style == CaretStyle::Block {
            theme.bg
        } else {
            theme.text_muted
        }),
        Span::new(typed.len() + 1, full.len()).color(theme.text_muted),
    ];
    let cx = typed.len() as f32 * char_w;
    let (bx, by, bw, bh, br) = match style {
        CaretStyle::Line => (cx, 1.0, 2.0, lh - 2.0, 1.0),
        CaretStyle::Block => (cx, 1.0, char_w, lh - 2.0, 2.0),
        CaretStyle::Underline => (cx, lh - 2.5, char_w, 2.0, 1.0),
    };

    let sample = el()
        .w(full.len() as f32 * char_w)
        .h(lh)
        .child(el().size(bw, bh).radius(br).fill(theme.accent).absolute(bx, by))
        .child(el().absolute(0.0, 0.0).child(rich(full, spans).font(t_style).nowrap()));

    let mut card = col()
        .key(format!("set-caret-card-{}", style.as_str()))
        .w(104.0)
        .h(68.0)
        .px(10.0)
        .py(8.0)
        .radius(8.0)
        .items_center()
        .justify_between()
        .fill(if selected {
            theme.bg
        } else {
            Color::BLACK.alpha(0.22)
        })
        .border(
            1.0,
            if selected {
                theme.accent.alpha(0.65)
            } else {
                Color::WHITE.alpha(0.08)
            },
        )
        .hover(if selected {
            theme.bg
        } else {
            Color::BLACK.alpha(0.14)
        })
        .cursor(Cursor::Pointer)
        .child(el().w_full().grow(1.0).center().child(sample))
        .child(
            text(label.to_owned())
                .font(mono(11.0, if selected { 600.0 } else { 400.0 }))
                .color(if selected {
                    theme.text
                } else {
                    theme.text_subtle
                })
                .nowrap(),
        )
        .on_press(move |s: &mut AppState, _tx: &mut Tx| {
            s.set_caret_style(style);
            s.close_settings_dropdown();
        });

    if selected {
        card = card.child(
            el().size(16.0, 16.0)
                .radius(8.0)
                .center()
                .fill(theme.accent)
                .pin(None, Some(-5.0), Some(-5.0), None)
                .child(icon_check(10.0, theme.accent_fg)),
        );
    }
    card
}

fn setting_row(key: &'static str, title: &str, desc: &str, control: El, theme: &Theme) -> El {
    row()
        .key(key)
        .w_full()
        .gap(24.0)
        .items_center()
        .justify_between()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(
                    text(title.to_owned())
                        .font(mono(12.5, 500.0))
                        .color(theme.text),
                )
                .child(
                    text(desc.to_owned())
                        .font(mono(11.5, 400.0))
                        .color(theme.text_subtle.alpha(0.8)),
                ),
        )
        .child(control)
}

fn section_group(key: &'static str, label: &str, theme: &Theme, rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .px(20.0)
        .radius(10.0)
        .fill(theme.surface.alpha(0.42))
        .border(1.0, Color::WHITE.alpha(0.06))
        .transition(Transition::none())
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT);

    let count = rows.len();
    for (idx, r) in rows.into_iter().enumerate() {
        let mut wrap = el().w_full().py(15.0);
        if idx + 1 < count {
            wrap = wrap.border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.055));
        }
        card = card.child(wrap.child(r));
    }

    col()
        .key(key)
        .w_full()
        .gap(10.0)
        .transition(Transition::none())
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(
            text(label.to_owned())
                .font(mono(11.5, 500.0))
                .color(theme.text_subtle),
        )
        .child(card)
}

fn title_lang(code: &str) -> String {
    let raw = format_language_label(code);
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => raw,
    }
}

fn nav_item(
    id: &'static str,
    label: &str,
    icon: El,
    active: bool,
    theme: &Theme,
) -> El {
    row()
        .key(format!("set-nav-{id}"))
        .w_full()
        .h(34.0)
        .px(10.0)
        .gap(10.0)
        .radius(7.0)
        .items_center()
        .fill(if active {
            Color::WHITE.alpha(0.08)
        } else {
            Color::TRANSPARENT
        })
        .hover(if active {
            Color::WHITE.alpha(0.09)
        } else {
            Color::WHITE.alpha(0.04)
        })
        .cursor(Cursor::Pointer)
        .child(icon)
        .child(
            text(label.to_owned())
                .font(mono(12.0, if active { 600.0 } else { 400.0 }))
                .color(if active {
                    theme.text
                } else {
                    theme.text_subtle
                })
                .nowrap(),
        )
        .on_press(move |s: &mut AppState, tx: &mut Tx| s.set_settings_category(id, tx))
}

fn dropdown_option(
    key: String,
    prefix: Option<El>,
    label: String,
    selected: bool,
    theme: &Theme,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let mut left = row().gap(8.0).items_center().grow(1.0).min_w(0.0);
    if let Some(p) = prefix {
        left = left.child(p);
    }
    left = left.child(
        text(label)
            .font(mono_tnum(12.0, if selected { 600.0 } else { 400.0 }))
            .color(if selected {
                theme.accent
            } else {
                theme.text
            })
            .truncate(),
    );

    let mut r = row()
        .key(key)
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .radius(6.0)
        .items_center()
        .justify_between()
        .fill(if selected {
            theme.accent.alpha(0.10)
        } else {
            Color::TRANSPARENT
        })
        .hover(if selected {
            theme.accent.alpha(0.16)
        } else {
            Color::WHITE.alpha(0.06)
        })
        .cursor(Cursor::Pointer)
        .child(left);
    if selected {
        r = r.child(icon_check(12.0, theme.accent));
    }
    r.on_press(on_press)
}

fn build_dropdown_menu(dd_id: &'static str, s: &AppState, theme: &Theme) -> Option<(&'static str, El)> {
    let (trigger_key, width, options): (&'static str, f32, Vec<El>) = match dd_id {
        "theme" => (
            "dd-theme",
            248.0,
            themes()
                .iter()
                .map(|item| {
                    let tid = item.id;
                    let active = s.config.theme_id == tid;
                    dropdown_option(
                        format!("dd-opt-theme-{tid}"),
                        Some(theme_dots(item, 8.0)),
                        item.name.to_owned(),
                        active,
                        theme,
                        move |s, _tx| {
                            s.set_theme(tid);
                            s.close_settings_dropdown();
                        },
                    )
                })
                .collect(),
        ),
        "font_size" => (
            "dd-font-size",
            164.0,
            PRESET_FONT_SIZES
                .iter()
                .map(|&sz| {
                    let active = s.config.effective_font_size() == sz;
                    dropdown_option(
                        format!("dd-opt-fs-{sz}"),
                        None,
                        format!("{sz} px"),
                        active,
                        theme,
                        move |s, _tx| {
                            s.set_font_size(sz);
                            s.close_settings_dropdown();
                        },
                    )
                })
                .collect(),
        ),
        "text_align" => (
            "dd-text-align",
            172.0,
            [
                (TextAlign::Left, "Left"),
                (TextAlign::Center, "Center"),
                (TextAlign::Right, "Right"),
                (TextAlign::Justify, "Justify"),
            ]
            .iter()
            .map(|&(a, lbl)| {
                let active = s.config.text_align == a;
                dropdown_option(
                    format!("dd-opt-align-{}", a.as_str()),
                    None,
                    lbl.to_owned(),
                    active,
                    theme,
                    move |s, _tx| {
                        s.set_text_align(a);
                        s.close_settings_dropdown();
                    },
                )
            })
            .collect(),
        ),
        "test_width" => (
            "dd-test-width",
            210.0,
            [
                (TestWidth::Normal, "Normal (960px)"),
                (TestWidth::Wide, "Wide (1250px)"),
                (TestWidth::Max, "Max (1600px)"),
            ]
            .iter()
            .map(|&(w, lbl)| {
                let active = s.config.test_width == w;
                dropdown_option(
                    format!("dd-opt-width-{}", w.as_str()),
                    None,
                    lbl.to_owned(),
                    active,
                    theme,
                    move |s, _tx| {
                        s.set_test_width(w);
                        s.close_settings_dropdown();
                    },
                )
            })
            .collect(),
        ),
        "mode" => (
            "dd-mode",
            160.0,
            [(TestMode::Words, "Words"), (TestMode::Time, "Time")]
                .iter()
                .map(|&(m, lbl)| {
                    let active = s.config.mode == m;
                    dropdown_option(
                        format!("dd-opt-mode-{}", m.as_str()),
                        None,
                        lbl.to_owned(),
                        active,
                        theme,
                        move |s, tx| {
                            s.set_mode(m, tx);
                            s.close_settings_dropdown();
                        },
                    )
                })
                .collect(),
        ),
        "limit" => {
            let opts: Vec<El> = if s.config.mode == TestMode::Words {
                WORD_LIMITS
                    .iter()
                    .map(|&l| {
                        let active = s.config.word_limit == l;
                        dropdown_option(
                            format!("dd-opt-w-{l}"),
                            None,
                            format!("{l} words"),
                            active,
                            theme,
                            move |s, tx| {
                                s.set_word_limit(l, tx);
                                s.close_settings_dropdown();
                            },
                        )
                    })
                    .collect()
            } else {
                TIME_LIMITS
                    .iter()
                    .map(|&l| {
                        let active = s.config.time_limit == l;
                        dropdown_option(
                            format!("dd-opt-t-{l}"),
                            None,
                            format!("{l}s"),
                            active,
                            theme,
                            move |s, tx| {
                                s.set_time_limit(l, tx);
                                s.close_settings_dropdown();
                            },
                        )
                    })
                    .collect()
            };
            ("dd-limit", 172.0, opts)
        }
        "language" => (
            "dd-language",
            196.0,
            SUPPORTED_LANGUAGES
                .iter()
                .map(|&code| {
                    let active = s.config.language == code;
                    dropdown_option(
                        format!("dd-opt-lang-{code}"),
                        None,
                        title_lang(code),
                        active,
                        theme,
                        move |s, tx| {
                            s.set_language(code, tx);
                            s.close_settings_dropdown();
                        },
                    )
                })
                .collect(),
        ),
        "min_acc" => (
            "dd-min-acc",
            160.0,
            [0u32, 90, 95, 98, 100]
                .iter()
                .map(|&acc| {
                    let active = s.config.min_accuracy == acc;
                    let lbl = if acc == 0 {
                        "Off".to_owned()
                    } else {
                        format!("{acc}%")
                    };
                    dropdown_option(
                        format!("dd-opt-acc-{acc}"),
                        None,
                        lbl,
                        active,
                        theme,
                        move |s, tx| {
                            s.set_min_accuracy(acc, tx);
                            s.close_settings_dropdown();
                        },
                    )
                })
                .collect(),
        ),
        "sound" => (
            "dd-sound",
            204.0,
            [
                ("nk_creams", "NK Creams"),
                ("akko_lavenders", "Akko Lavenders"),
                ("off", "Off"),
            ]
            .iter()
            .map(|&(id, lbl)| {
                let active = s.sound.pack == id;
                dropdown_option(
                    format!("dd-opt-sound-{id}"),
                    None,
                    lbl.to_owned(),
                    active,
                    theme,
                    move |s, _tx| {
                        s.set_sound_pack(id);
                        s.close_settings_dropdown();
                    },
                )
            })
            .collect(),
        ),
        "volume" => {
            let cur = (s.sound.volume * 100.0).round() as u32;
            (
                "dd-volume",
                148.0,
                [25u32, 50, 75, 100]
                    .iter()
                    .map(|&v| {
                        let active = cur == v;
                        dropdown_option(
                            format!("dd-opt-vol-{v}"),
                            None,
                            format!("{v}%"),
                            active,
                            theme,
                            move |s, _tx| {
                                s.set_sound_volume(v);
                                s.close_settings_dropdown();
                            },
                        )
                    })
                    .collect(),
            )
        }
        _ => return None,
    };

    let mut list = col().w_full().gap(2.0);
    for opt in options {
        list = list.child(opt);
    }

    let menu = col()
        .key("settings-dd-menu")
        .w(width)
        .max_h(440.0)
        .padding(5.0)
        .radius(10.0)
        .fill(theme.surface)
        .border(1.0, Color::WHITE.alpha(0.11))
        .shadow(0.0, 14.0, Color::BLACK.alpha(0.50))
        .transition(Transition::none())
        .instant_changes()
        .on_press(|_: &mut AppState| {})
        .child(
            list.scroll(ScrollSpec::default())
                .shrink()
                .min_h(0.0),
        );

    Some((trigger_key, menu))
}

fn shortcut_row(key_id: &'static str, keys: &str, desc: &str, theme: &Theme) -> El {
    row()
        .key(key_id)
        .w_full()
        .items_center()
        .justify_between()
        .gap(16.0)
        .child(
            text(desc.to_owned())
                .font(mono(12.0, 400.0))
                .color(theme.text),
        )
        .child(
            el().px(8.0)
                .py(3.5)
                .radius(5.0)
                .fill(Color::WHITE.alpha(0.06))
                .border(1.0, Color::WHITE.alpha(0.09))
                .child(
                    text(keys.to_owned())
                        .font(mono(11.0, 600.0))
                        .color(theme.text_subtle)
                        .nowrap(),
                ),
        )
}

pub fn settings_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let raw_query = s.settings_query.text.trim().to_lowercase();
    let is_searching = !raw_query.is_empty();
    let active_cat = if is_searching {
        "search"
    } else {
        s.settings_category
    };
    let sidebar_w = if win_w < 820.0 { 196.0 } else { 224.0 };
    let pane_px = if win_w < 820.0 { 24.0 } else { 44.0 };

    let search_input = text_input(&s.settings_query, mono(12.0, 400.0).lh(20.0))
        .key("settings-query")
        .label("Search settings")
        .single_line()
        .grow(1.0)
        .color(theme.text)
        .caret_color(theme.accent)
        .placeholder("Search", theme.text_muted)
        .on_edit(|s: &mut AppState| &mut s.settings_query)
        .on_input_key(|s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| match ev.key {
            Key::Escape => {
                if s.settings_dropdown.is_some() {
                    s.close_settings_dropdown();
                } else if !s.settings_query.text.is_empty() {
                    s.clear_settings_query(tx);
                } else {
                    s.close_settings(tx);
                }
                true
            }
            _ => false,
        });

    let mut search_row = row()
        .key("settings-search")
        .w_full()
        .h(34.0)
        .px(10.0)
        .gap(9.0)
        .radius(7.0)
        .items_center()
        .hover(Color::WHITE.alpha(0.04))
        .child(icon_search(14.0, theme.text_subtle.alpha(0.85)))
        .child(search_input);
    if is_searching {
        search_row = search_row.child(
            el().key("settings-search-clear")
                .size(18.0, 18.0)
                .radius(9.0)
                .center()
                .fill(Color::WHITE.alpha(0.08))
                .hover(Color::WHITE.alpha(0.16))
                .cursor(Cursor::Pointer)
                .child(
                    text("×")
                        .font(mono(11.0, 600.0).lh(12.0))
                        .color(theme.text_subtle),
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_settings_query(tx)),
        );
    }

    let icon_col = |id: &str| {
        if active_cat == id {
            theme.text
        } else {
            theme.text_subtle.alpha(0.8)
        }
    };

    let sidebar = col()
        .key("settings-sidebar")
        .w(sidebar_w)
        .h_full()
        .px(12.0)
        .py(18.0)
        .gap(4.0)
        .fill(Color::BLACK.alpha(0.15))
        .border_sides([0.0, 1.0, 0.0, 0.0], Color::WHITE.alpha(0.06))
        .child(
            tactile(
                row()
                    .key("settings-back")
                    .w_full()
                    .h(34.0)
                    .px(10.0)
                    .gap(9.0)
                    .radius(7.0)
                    .items_center()
                    .hover(Color::WHITE.alpha(0.05))
                    .cursor(Cursor::Pointer)
                    .child(icon_arrow_left(14.0, theme.text_subtle))
                    .child(
                        text("Back to app")
                            .font(mono(12.0, 500.0))
                            .color(theme.text_subtle)
                            .nowrap(),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.close_settings(tx)),
        )
        .child(el().h(10.0))
        .child(search_row)
        .child(el().h(6.0))
        .child(nav_item("general", "General", icon_sliders(14.5, icon_col("general")), active_cat == "general", theme))
        .child(nav_item("appearance", "Appearance", icon_palette(14.5, icon_col("appearance")), active_cat == "appearance", theme))
        .child(nav_item("typing", "Typing", icon_keyboard(14.5, icon_col("typing")), active_cat == "typing", theme))
        .child(nav_item("sound", "Sound", icon_volume(14.5, icon_col("sound")), active_cat == "sound", theme))
        .child(el().h(14.0))
        .child(nav_item("shortcuts", "Shortcuts", icon_command(14.5, icon_col("shortcuts")), active_cat == "shortcuts", theme))
        .child(nav_item("about", "About", icon_info(14.5, icon_col("about")), active_cat == "about", theme));

    // Shared row builders so General, Appearance, Typing, Sound, and Search all stay consistent.
    let dd_open = |id: &str| s.settings_dropdown == Some(id);

    let caret_row = || {
        setting_row(
            "row-caret-style",
            "Caret style",
            "Choose how the active typing cursor is drawn",
            row()
                .gap(10.0)
                .items_center()
                .child(caret_card(CaretStyle::Line, "Line", s.config.caret_style == CaretStyle::Line, theme))
                .child(caret_card(CaretStyle::Block, "Block", s.config.caret_style == CaretStyle::Block, theme))
                .child(caret_card(CaretStyle::Underline, "Underline", s.config.caret_style == CaretStyle::Underline, theme)),
            theme,
        )
    };
    let theme_row = || {
        setting_row(
            "row-theme",
            "Theme",
            "Switch color palette across pace (Shift+Tab)",
            dropdown_trigger("dd-theme", "theme", dd_open("theme"), Some(theme_dots(theme, 8.0)), theme.name, theme),
            theme,
        )
    };
    let font_row = || {
        setting_row(
            "row-font-size",
            "Font size",
            "Scale typing arena text (Ctrl+= / - / 0)",
            dropdown_trigger("dd-font-size", "font_size", dd_open("font_size"), None, &format!("{} px", s.config.effective_font_size()), theme),
            theme,
        )
    };
    let align_row = || {
        let lbl = match s.config.text_align {
            TextAlign::Left => "Left",
            TextAlign::Center => "Center",
            TextAlign::Right => "Right",
            TextAlign::Justify => "Justify",
        };
        setting_row(
            "row-text-align",
            "Text align",
            "Horizontal alignment across typing lines",
            dropdown_trigger("dd-text-align", "text_align", dd_open("text_align"), None, lbl, theme),
            theme,
        )
    };
    let width_row = || {
        let lbl = match s.config.test_width {
            TestWidth::Normal => "Normal (960px)",
            TestWidth::Wide => "Wide (1250px)",
            TestWidth::Max => "Max (1600px)",
        };
        setting_row(
            "row-test-width",
            "Test width",
            "Maximum column width for the typing arena",
            dropdown_trigger("dd-test-width", "test_width", dd_open("test_width"), None, lbl, theme),
            theme,
        )
    };
    let smooth_row = || {
        setting_row(
            "row-smooth-caret",
            "Smooth caret",
            "Glide horizontally between characters while typing",
            round_toggle("tgl-smooth-caret", s.config.smooth_caret, theme, |s, _tx| {
                s.set_smooth_caret(!s.config.smooth_caret);
            }),
            theme,
        )
    };
    let mode_row = || {
        let lbl = if s.config.mode == TestMode::Words {
            "Words"
        } else {
            "Time"
        };
        setting_row(
            "row-mode",
            "Default mode",
            "Count completed words or run a countdown timer",
            dropdown_trigger("dd-mode", "mode", dd_open("mode"), None, lbl, theme),
            theme,
        )
    };
    let limit_row = || {
        let lbl = if s.config.mode == TestMode::Words {
            format!("{} words", s.config.word_limit)
        } else {
            format!("{}s", s.config.time_limit)
        };
        setting_row(
            "row-limit",
            "Length",
            "Default word count or duration in seconds",
            dropdown_trigger("dd-limit", "limit", dd_open("limit"), None, &lbl, theme),
            theme,
        )
    };
    let lang_row = || {
        setting_row(
            "row-language",
            "Language",
            "Word list used when generating new tests",
            dropdown_trigger(
                "dd-language",
                "language",
                dd_open("language"),
                None,
                &title_lang(&s.config.language),
                theme,
            ),
            theme,
        )
    };
    let punc_row = || {
        setting_row(
            "row-punctuation",
            "Punctuation",
            "Add capitalization, commas, periods, and quotes",
            round_toggle("tgl-punctuation", s.config.punctuation, theme, |s, tx| {
                s.toggle_punctuation(tx);
            }),
            theme,
        )
    };
    let num_row = || {
        setting_row(
            "row-numbers",
            "Numbers",
            "Mix numeric tokens into the typing stream",
            round_toggle("tgl-numbers", s.config.numbers, theme, |s, tx| {
                s.toggle_numbers(tx);
            }),
            theme,
        )
    };
    let min_acc_row = || {
        let lbl = if s.config.min_accuracy == 0 {
            "Off".to_owned()
        } else {
            format!("{}%", s.config.min_accuracy)
        };
        setting_row(
            "row-min-acc",
            "Min accuracy",
            "Fail the test immediately below this threshold",
            dropdown_trigger("dd-min-acc", "min_acc", dd_open("min_acc"), None, &lbl, theme),
            theme,
        )
    };
    let sound_row = || {
        let lbl = match s.sound.pack.as_str() {
            "nk_creams" => "NK Creams",
            "akko_lavenders" => "Akko Lavenders",
            _ => "Off",
        };
        setting_row(
            "row-sound",
            "Sound pack",
            "Mechanical switch clicks — plays a sample on change",
            dropdown_trigger("dd-sound", "sound", dd_open("sound"), None, lbl, theme),
            theme,
        )
    };
    let vol_row = || {
        let cur = (s.sound.volume * 100.0).round() as u32;
        setting_row(
            "row-volume",
            "Volume",
            "Output gain for keystroke audio feedback",
            dropdown_trigger("dd-volume", "volume", dd_open("volume"), None, &format!("{cur}%"), theme),
            theme,
        )
    };

    let (page_title, page_sub) = if is_searching {
        (
            "Search",
            format!("Filtering all settings for \"{}\"", s.settings_query.text.trim()),
        )
    } else {
        match active_cat {
            "appearance" => ("Appearance", "Theme palette, font scale, alignment, and cursor style".to_owned()),
            "typing" => ("Typing", "Test rules, word lists, modifiers, and fail thresholds".to_owned()),
            "sound" => ("Sound", "Mechanical key-click packs and audio gain".to_owned()),
            "shortcuts" => ("Shortcuts", "Keyboard controls available anywhere in pace".to_owned()),
            "about" => ("About", "App version, renderer, and local config details".to_owned()),
            _ => ("General", "Customize preferences, theme, and default behavior".to_owned()),
        }
    };

    let header = row()
        .key("settings-header")
        .w_full()
        .items_start()
        .justify_between()
        .gap(16.0)
        .child(
            col()
                .gap(4.0)
                .child(
                    text(page_title)
                        .font(mono(18.0, 600.0))
                        .color(theme.text),
                )
                .child(
                    text(page_sub)
                        .font(mono(12.0, 400.0))
                        .color(theme.text_subtle),
                ),
        )
        .child(
            tactile(
                row()
                    .key("settings-reset")
                    .px(10.0)
                    .py(5.0)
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
                            "Confirm reset?"
                        } else {
                            "Reset defaults"
                        })
                        .font(mono(11.5, 500.0))
                        .color(if s.reset_confirming {
                            theme.error
                        } else {
                            theme.text_subtle
                        })
                        .nowrap(),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.click_reset_settings(tx)),
        );

    let mut groups: Vec<El> = Vec::new();
    let mut visible_dropdowns: Vec<&'static str> = Vec::new();

    if is_searching {
        let mut appearance_rows = Vec::new();
        if matches_query(&raw_query, &["caret", "cursor", "style", "block", "line", "underline"]) {
            appearance_rows.push(caret_row());
        }
        if matches_query(&raw_query, &["theme", "color", "palette", "dark", "light", theme.name]) {
            appearance_rows.push(theme_row());
            visible_dropdowns.push("theme");
        }
        if matches_query(&raw_query, &["font", "size", "scale", "text", "zoom"]) {
            appearance_rows.push(font_row());
            visible_dropdowns.push("font_size");
        }
        if matches_query(&raw_query, &["text", "align", "left", "center", "right", "justify"]) {
            appearance_rows.push(align_row());
            visible_dropdowns.push("text_align");
        }
        if matches_query(&raw_query, &["width", "normal", "wide", "max", "layout"]) {
            appearance_rows.push(width_row());
            visible_dropdowns.push("test_width");
        }
        if matches_query(&raw_query, &["smooth", "caret", "cursor", "glide", "animation"]) {
            appearance_rows.push(smooth_row());
        }
        if !appearance_rows.is_empty() {
            groups.push(section_group("grp-appearance", "Appearance", theme, appearance_rows));
        }

        let mut typing_rows = Vec::new();
        if matches_query(&raw_query, &["mode", "words", "time", "default"]) {
            typing_rows.push(mode_row());
            visible_dropdowns.push("mode");
        }
        if matches_query(&raw_query, &["length", "limit", "duration", "seconds", "count"]) {
            typing_rows.push(limit_row());
            visible_dropdowns.push("limit");
        }
        if matches_query(&raw_query, &["language", "english", "dictionary", "vocab"]) {
            typing_rows.push(lang_row());
            visible_dropdowns.push("language");
        }
        if matches_query(&raw_query, &["punctuation", "comma", "period", "capital", "quotes"]) {
            typing_rows.push(punc_row());
        }
        if matches_query(&raw_query, &["numbers", "digits", "numeric"]) {
            typing_rows.push(num_row());
        }
        if matches_query(&raw_query, &["accuracy", "min", "fail", "threshold"]) {
            typing_rows.push(min_acc_row());
            visible_dropdowns.push("min_acc");
        }
        if !typing_rows.is_empty() {
            groups.push(section_group("grp-typing", "Typing", theme, typing_rows));
        }

        let mut sound_rows = Vec::new();
        if matches_query(&raw_query, &["sound", "audio", "click", "pack", "switch", "creams", "lavenders"]) {
            sound_rows.push(sound_row());
            visible_dropdowns.push("sound");
        }
        if matches_query(&raw_query, &["sound", "audio", "volume", "gain", "loud"]) {
            sound_rows.push(vol_row());
            visible_dropdowns.push("volume");
        }
        if !sound_rows.is_empty() {
            groups.push(section_group("grp-sound", "Sound", theme, sound_rows));
        }

        let sc_defs = [
            ("sc-palette", "Tab / Ctrl+K", "Open command palette"),
            ("sc-theme", "Shift+Tab", "Cycle next theme"),
            ("sc-settings", "Ctrl+,", "Open or close settings"),
            ("sc-esc", "Esc", "Restart test / go back"),
            ("sc-del", "Ctrl+Backspace", "Delete current word"),
            ("sc-font", "Ctrl+= / - / 0", "Scale or reset font size"),
            ("sc-res", "S / P / Enter", "Stats / practice / repeat"),
        ];
        let sc_rows: Vec<El> = sc_defs
            .into_iter()
            .filter(|(_, k, d)| matches_query(&raw_query, &["shortcut", "key", "hotkey", k, d]))
            .map(|(id, k, d)| shortcut_row(id, k, d, theme))
            .collect();
        if !sc_rows.is_empty() {
            groups.push(section_group("grp-shortcuts", "Shortcuts", theme, sc_rows));
        }

        if groups.is_empty() {
            groups.push(
                col()
                    .key("grp-empty")
                    .w_full()
                    .py(48.0)
                    .gap(10.0)
                    .items_center()
                    .child(
                        text(format!("No settings match \"{}\"", s.settings_query.text.trim()))
                            .font(mono(13.0, 500.0))
                            .color(theme.text),
                    )
                    .child(
                        tactile(
                            row()
                                .key("settings-empty-clear")
                                .px(12.0)
                                .py(6.0)
                                .radius(6.0)
                                .fill(Color::WHITE.alpha(0.07))
                                .hover(Color::WHITE.alpha(0.12))
                                .cursor(Cursor::Pointer)
                                .child(text("Clear search").font(mono(11.5, 500.0)).color(theme.text)),
                        )
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_settings_query(tx)),
                    ),
            );
        }
    } else {
        match active_cat {
            "appearance" => {
                groups.push(section_group(
                    "grp-appearance",
                    "Visual",
                    theme,
                    vec![caret_row(), theme_row(), font_row(), align_row(), width_row(), smooth_row()],
                ));
                visible_dropdowns.extend(["theme", "font_size", "text_align", "test_width"]);
            }
            "typing" => {
                groups.push(section_group(
                    "grp-typing",
                    "Behavior",
                    theme,
                    vec![mode_row(), limit_row(), lang_row(), min_acc_row(), punc_row(), num_row()],
                ));
                visible_dropdowns.extend(["mode", "limit", "language", "min_acc"]);
            }
            "sound" => {
                groups.push(section_group(
                    "grp-sound",
                    "Audio",
                    theme,
                    vec![sound_row(), vol_row()],
                ));
                visible_dropdowns.extend(["sound", "volume"]);
            }
            "shortcuts" => {
                groups.push(section_group(
                    "grp-shortcuts",
                    "Keybindings",
                    theme,
                    vec![
                        shortcut_row("sc-palette", "Tab / Ctrl+K", "Open command palette", theme),
                        shortcut_row("sc-theme", "Shift+Tab", "Cycle next theme", theme),
                        shortcut_row("sc-settings", "Ctrl+,", "Open or close settings", theme),
                        shortcut_row("sc-esc", "Esc", "Restart test / go back", theme),
                        shortcut_row("sc-del", "Ctrl+Backspace", "Delete current word", theme),
                        shortcut_row("sc-font", "Ctrl+= / - / 0", "Scale or reset font size", theme),
                        shortcut_row("sc-res", "S / P / Enter", "Stats / practice / repeat", theme),
                    ],
                ));
            }
            "about" => {
                groups.push(section_group(
                    "grp-about",
                    "Application",
                    theme,
                    vec![
                        setting_row(
                            "row-version",
                            "Version",
                            "Native Rust port of pace",
                            text("0.1.0").font(mono_tnum(12.0, 500.0)).color(theme.text_subtle),
                            theme,
                        ),
                        setting_row(
                            "row-renderer",
                            "Renderer",
                            "GPU-accelerated UI runtime",
                            text("Rune · Vulkan").font(mono(12.0, 500.0)).color(theme.text_subtle),
                            theme,
                        ),
                        setting_row(
                            "row-config-path",
                            "Config file",
                            &s.config.path.display().to_string(),
                            text("config.ini").font(mono(11.5, 500.0)).color(theme.text_subtle),
                            theme,
                        ),
                    ],
                ));
            }
            _ => {
                groups.push(section_group(
                    "grp-general",
                    "General",
                    theme,
                    vec![
                        caret_row(),
                        theme_row(),
                        mode_row(),
                        limit_row(),
                        lang_row(),
                        smooth_row(),
                        punc_row(),
                        num_row(),
                    ],
                ));
                visible_dropdowns.extend(["theme", "mode", "limit", "language"]);
            }
        }
    }

    let mut content = col()
        .w_full()
        .max_w(690.0)
        .pb(48.0)
        .gap(22.0)
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(header);

    if let Some(msg) = &s.toast_msg {
        content = content.child(
            el().key("settings-toast").child(
                text(msg.clone())
                    .font(mono(12.0, 500.0))
                    .color(theme.accent),
            ),
        );
    }

    for g in groups {
        content = content.child(g);
    }

    let shell = row()
        .w_full()
        .h_full()
        .child(sidebar)
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0)
                .px(pane_px)
                .py(30.0)
                .scroll(ScrollSpec::default())
                .child(content),
        );

    let mut page = el()
        .key("settings-page")
        .w_full()
        .h_full()
        .fill(theme.bg)
        .transition(Transition::none())
        .child(shell);

    if let Some(dd_id) = s.settings_dropdown
        && visible_dropdowns.contains(&dd_id)
        && let Some((trigger_key, menu)) = build_dropdown_menu(dd_id, s, theme)
    {
        page = page
            .child(
                el().key("settings-dd-backdrop")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .transition(Transition::none())
                    .on_press(|s: &mut AppState, _tx: &mut Tx| s.close_settings_dropdown()),
            )
            .child(menu.anchored_fit(trigger_key, Side::Bottom, Align::End, 6.0));
    }

    page
}
