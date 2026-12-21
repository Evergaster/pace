use rune::text_input;
use rune::tok::{Family, TextStyle};
use rune::{
    Align, Anim, Color, Cursor, Drag, El, HasPopup, Icon, Key, KeyEvent, LoopSpec, Phase,
    ScrollSpec, Shadow, Side, Span, Transition, Tx, Vec2, col, el, icon, rich, row, rule, text,
};

use crate::AppState;
use crate::config::{CaretStyle, PRESET_FONT_SIZES, PRESET_UI_SCALES, TestWidth, TextAlign};
use crate::engine::{
    SUPPORTED_LANGUAGES, TIME_LIMITS, TestMode, WORD_LIMITS, format_language_label,
};
use crate::fonts;
use crate::icons;
use crate::motion::{self, DROPDOWN_SPRINGS, STATUS_SPRINGS, ToggleColors, tactile};
use crate::theme::{Theme, themes};

const VOLUME_STOPS: [u32; 5] = [0, 25, 50, 75, 100];

/// Theme-derived surface and hairline tokens for layered settings cards.
struct SettingsPal {
    bg: Color,
    layer1: Color,
    layer2: Color,
    layer3: Color,
    hover: Color,
    border_muted: Color,
    border_base: Color,
    border_strong: Color,
    menu_ring: Color,
    drop_shadow: Color,
    ink: Color,
    muted: Color,
    accent: Color,
    accent_fg: Color,
    error: Color,
    marker: Color,
    toggle_off: Color,
    thumb_off: Color,
    font: Family,
}

fn lin_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_to_lin(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Steps a color in sRGB lightness while preserving its hue/saturation (unlike linear `Color::mix`).
fn shift_srgb(c: Color, delta: f32) -> Color {
    Color {
        r: srgb_to_lin(lin_to_srgb(c.r) + delta),
        g: srgb_to_lin(lin_to_srgb(c.g) + delta),
        b: srgb_to_lin(lin_to_srgb(c.b) + delta),
        a: c.a,
    }
}

fn srgb_lum(c: Color) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}

fn settings_pal(theme: &Theme, font: Family, transparent_bg: bool) -> SettingsPal {
    let dark = srgb_lum(theme.bg) < 0.25;
    let dir = if dark { 1.0 } else { -1.0 };
    let ink_ref = if dark { Color::WHITE } else { Color::BLACK };
    let layer1_base = shift_srgb(theme.bg, dir * 0.036);
    SettingsPal {
        bg: if transparent_bg {
            Color::TRANSPARENT
        } else {
            theme.bg
        },
        layer1: if transparent_bg {
            layer1_base.alpha(0.62)
        } else {
            layer1_base
        },
        layer2: shift_srgb(theme.bg, dir * 0.068),
        layer3: shift_srgb(theme.bg, dir * 0.105),
        hover: shift_srgb(theme.bg, dir * 0.056),
        border_muted: ink_ref.alpha(if dark { 0.085 } else { 0.10 }),
        border_base: ink_ref.alpha(if dark { 0.07 } else { 0.085 }),
        border_strong: ink_ref.alpha(if dark { 0.34 } else { 0.28 }),
        menu_ring: ink_ref.alpha(if dark { 0.12 } else { 0.14 }),
        drop_shadow: Color::BLACK.alpha(if dark { 0.48 } else { 0.16 }),
        ink: theme.text,
        muted: theme.text_subtle,
        accent: theme.accent,
        accent_fg: theme.accent_fg,
        error: theme.error,
        marker: ink_ref.alpha(0.22),
        toggle_off: ink_ref.alpha(if dark { 0.15 } else { 0.16 }),
        thumb_off: if dark {
            Color::WHITE.alpha(0.92)
        } else {
            Color::WHITE
        },
        font,
    }
}

fn ring_in(c: Color) -> Shadow {
    Shadow {
        spread: 0.5,
        color: c,
        inset: true,
        ..Shadow::default()
    }
}

fn ring_out(c: Color) -> Shadow {
    Shadow {
        spread: 0.5,
        color: c,
        ..Shadow::default()
    }
}

fn mono(sp: &SettingsPal, size: f32, weight: f32) -> TextStyle {
    fonts::style(sp.font, size, weight)
}

fn mono_tnum(sp: &SettingsPal, size: f32, weight: f32) -> TextStyle {
    fonts::style(sp.font, size, weight).features("'tnum' 1")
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

fn title_lang(code: &str) -> String {
    let raw = format_language_label(code);
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => raw,
    }
}

fn theme_dots(t: &Theme, size: f32) -> El {
    row()
        .gap(3.0)
        .items_center()
        .child(
            el().size(size, size)
                .radius(size / 2.0)
                .fill(t.bg)
                .box_shadow(ring_in(Color::WHITE.alpha(0.24))),
        )
        .child(el().size(size, size).radius(size / 2.0).fill(t.text))
        .child(el().size(size, size).radius(size / 2.0).fill(t.accent))
}

fn round_toggle(
    key: &'static str,
    a11y_label: &'static str,
    on: bool,
    sp: &SettingsPal,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    motion::toggle_switch(
        key,
        a11y_label,
        on,
        ToggleColors {
            track_on: sp.accent,
            track_off: sp.toggle_off,
            thumb_on: sp.accent_fg,
            thumb_off: sp.thumb_off,
            border_off: sp.border_muted,
        },
        on_press,
    )
}

fn dropdown_trigger(
    key: &'static str,
    dd_id: &'static str,
    open: bool,
    prefix: Option<El>,
    label: &str,
    sp: &SettingsPal,
) -> El {
    let mut inner = row().gap(6.0).items_center();
    if let Some(p) = prefix {
        inner = inner.child(p);
    }
    inner = inner
        .child(
            text(label.to_owned())
                .font(mono_tnum(sp, 12.0, 500.0))
                .color(sp.ink)
                .nowrap(),
        )
        .child(icon(&icons::CHEVRON_DOWN, 13.0).color(if open { sp.ink } else { sp.muted }));

    let dd_name = match dd_id {
        "theme" => "Theme",
        "font" => "Font family",
        "font_size" => "Font size",
        "ui_scale" => "UI scale",
        "text_align" => "Text alignment",
        "test_width" => "Test width",
        "mode" => "Default mode",
        "limit" => "Length",
        "language" => "Language",
        "min_acc" => "Minimum accuracy",
        "sound" => "Sound pack",
        _ => dd_id,
    };

    row()
        .key(key)
        .h(28.0)
        .px(10.0)
        .radius(6.0)
        .items_center()
        .role("button")
        .has_popup(HasPopup::Listbox)
        .label_static(dd_name)
        .a11y_value(label.to_owned())
        .fill(if open { sp.layer3 } else { sp.layer2 })
        .box_shadow(ring_in(if open {
            sp.border_strong
        } else {
            sp.border_base
        }))
        .hover(sp.layer3)
        .cursor(Cursor::Pointer)
        .child(inner)
        .on_press(move |s: &mut AppState, _tx: &mut Tx| s.toggle_settings_dropdown(dd_id))
}

/// Visual radio preview card:
/// recessed `bg` frame, miniature typing arena fading smoothly into the label,
/// 2 pt neutral border when selected, and an inset 16 pt check badge with a `bg` halo.
fn caret_card(
    style: CaretStyle,
    label: &str,
    selected: bool,
    char_width_ratio: f32,
    sp: &SettingsPal,
) -> El {
    const CARD_W: f32 = 114.0;
    const WINDOW_H: f32 = 52.0;

    let typed = "the ";
    let active = "q";
    let rest = "uick";
    let full = format!("{typed}{active}{rest}");
    let fs = 11.0_f32;
    let char_w = fs * char_width_ratio;
    let lh = 16.0_f32;
    let t_style = mono(sp, fs, 400.0).lh(lh);
    let spans = vec![
        Span::new(0, typed.len()).color(sp.ink.alpha(0.9)),
        Span::new(typed.len(), typed.len() + 1).color(if selected && style == CaretStyle::Block {
            sp.accent_fg
        } else {
            sp.muted.alpha(0.85)
        }),
        Span::new(typed.len() + 1, full.len()).color(sp.muted.alpha(0.75)),
    ];
    let caret_color = if selected { sp.accent } else { sp.muted };
    let cx = typed.len() as f32 * char_w;
    let (bx, by, bw, bh, br) = match style {
        CaretStyle::Line => (cx, 1.0, 2.0, lh - 2.0, 1.0),
        CaretStyle::Block => (cx, 1.0, char_w, lh - 2.0, 2.0),
        CaretStyle::Underline => (cx, lh - 2.5, char_w, 2.0, 1.0),
    };

    let sample = el()
        .w(full.len() as f32 * char_w)
        .h(lh)
        .child(
            el().size(bw, bh)
                .radius(br)
                .fill(caret_color)
                .absolute(bx, by),
        )
        .child(
            el().absolute(0.0, 0.0)
                .child(rich(full, spans).font(t_style).nowrap()),
        );

    let mini_window = col()
        .key("sketch")
        .corners([5.0, 5.0, 0.0, 0.0])
        .clip_corners([5.0, 5.0, 0.0, 0.0])
        .fill(sp.layer1)
        .box_shadow(ring_in(sp.border_muted))
        .w_full()
        .h(WINDOW_H)
        .pt(10.0)
        .items_center()
        .child(sample);

    let clear = sp.bg.alpha(0.0);
    let fade = el()
        .key("fade")
        .pin(Some(10.0), Some(10.0), Some(10.0), None)
        .h(WINDOW_H)
        .linear_gradient(
            std::f32::consts::PI,
            [
                (0.0, clear),
                (0.45, clear),
                ((WINDOW_H - 12.0) / WINDOW_H, sp.bg),
                (1.0, sp.bg),
            ],
        );

    let sketch_box = el()
        .key("sketch-box")
        .w_full()
        .h(10.0 + WINDOW_H - 14.0)
        .child(
            el().pin(Some(10.0), Some(10.0), Some(10.0), None)
                .h(WINDOW_H)
                .opacity(if selected { 1.0 } else { 0.45 })
                .child(mini_window),
        )
        .child(fade);

    let body = col()
        .key("body")
        .w_full()
        .clip_rounded(8.0)
        .child(sketch_box)
        .child(
            row().key("name").w_full().px(6.0).pb(8.0).center().child(
                text(label.to_owned())
                    .font(mono(sp, 11.0, if selected { 600.0 } else { 500.0 }))
                    .color(if selected { sp.ink } else { sp.muted })
                    .group_color(sp.ink)
                    .nowrap(),
            ),
        );

    let ring = |k: &'static str, c: Color, w: f32| {
        el().key(k)
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(8.0)
            .border(w, c)
    };

    let mut card = el()
        .key(format!("set-caret-card-{}", style.as_str()))
        .w(CARD_W)
        .radius(8.0)
        .role("radio")
        .label(format!("Caret style: {label}"))
        .checked(selected)
        .fill(sp.bg)
        .cursor(Cursor::Pointer)
        .hover_group()
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(body)
        .on_press(move |s: &mut AppState, _tx: &mut Tx| {
            s.set_caret_style(style);
            s.close_settings_dropdown();
        });

    if selected {
        card = card
            .child(ring("checked-border", sp.border_strong, 2.0))
            .child(
                el().key("check")
                    .pin(None, Some(6.0), Some(6.0), None)
                    .size(16.0, 16.0)
                    .radius(8.0)
                    .center()
                    .fill(sp.accent)
                    .box_shadow(Shadow {
                        spread: 2.0,
                        color: sp.bg,
                        ..Shadow::default()
                    })
                    .child(icon(&icons::CHECK, 10.0).color(sp.accent_fg)),
            );
    } else {
        card = card
            .child(ring("border", sp.border_muted, 1.0).group_opacity(1.0, 0.0))
            .child(ring("hover-border", sp.border_strong, 1.0).group_opacity(0.0, 1.0));
    }

    card
}

struct SliderSpec<'a> {
    key: &'static str,
    title: &'a str,
    desc: &'a str,
    stop_count: usize,
    active_stop: usize,
    summary_label: &'a str,
    summary_desc: &'a str,
}

/// Stepped slider for discrete setting stops.
fn stepped_slider(
    spec: SliderSpec<'_>,
    sp: &SettingsPal,
    on_stop: impl Fn(&mut AppState, usize) + 'static,
) -> El {
    let SliderSpec {
        key,
        title,
        desc,
        stop_count,
        active_stop,
        summary_label,
        summary_desc,
    } = spec;
    let max_idx = stop_count.saturating_sub(1).max(1);
    let clamped = active_stop.min(max_idx);
    let frac = clamped as f32 / max_idx as f32;
    let accent = shift_srgb(sp.accent, 0.02);
    let thumb_top = shift_srgb(sp.accent, 0.09);

    let dots = (0..stop_count).fold(
        row()
            .key("stops")
            .pin(Some(-4.0), Some(-3.0), Some(-4.0), None)
            .h(8.0)
            .justify_between(),
        |r, i| {
            r.child(el().size(8.0, 8.0).radius(4.0).fill(if i <= clamped {
                accent
            } else {
                sp.marker
            }))
        },
    );

    let track = el()
        .key("track")
        .pin(Some(8.0), Some(13.0), Some(8.0), None)
        .h(2.0)
        .radius(1.0)
        .fill(sp.layer3)
        .child(
            el().key("progress")
                .pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w_frac(frac)
                .radius(1.0)
                .fill(accent),
        )
        .child(dots);

    let thumb = row()
        .key("thumb-lane")
        .pin(Some(0.0), Some(6.0), Some(0.0), None)
        .h(16.0)
        .child(el().grow(frac))
        .child(
            el().key("thumb")
                .size(16.0, 16.0)
                .radius(8.0)
                .center()
                .gradient(thumb_top, sp.accent)
                .box_shadow(ring_in(sp.border_strong))
                .child(
                    el().size(7.0, 7.0)
                        .radius(3.5)
                        .fill(sp.ink.alpha(0.92))
                        .box_shadow(ring_in(Color::BLACK.alpha(0.25))),
                ),
        )
        .child(el().grow(1.0 - frac));

    let scale = el()
        .key(key)
        .w_full()
        .h(28.0)
        .role("slider")
        .label(title.to_owned())
        .range_value(clamped as f64, 0.0, max_idx as f64)
        .range_step(1.0)
        .a11y_value(summary_label.to_owned())
        .cursor(Cursor::Pointer)
        .on_drag(move |s: &mut AppState, g: &mut Drag, tx: &mut Tx| {
            if !matches!(g.phase, Phase::Down | Phase::Move) {
                return;
            }
            tx.instant();
            let x = ((g.x - 8.0) / (g.w - 16.0).max(1.0)).clamp(0.0, 1.0);
            let idx = (x * max_idx as f32).round() as usize;
            on_stop(s, idx.min(max_idx));
        })
        .child(
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .child(track)
                .child(thumb),
        );

    let prefix = format!("{summary_label}:");
    let full_summary = format!("{prefix} {summary_desc}");
    let summary = rich(full_summary, vec![Span::new(0, prefix.len()).color(sp.ink)])
        .font(mono(sp, 11.5, 400.0).lh(17.0))
        .color(sp.muted);

    col()
        .key(format!("row-{key}"))
        .w_full()
        .gap(8.0)
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    text(title.to_owned())
                        .font(mono(sp, 12.5, 500.0))
                        .color(sp.ink),
                )
                .child(
                    text(desc.to_owned())
                        .font(mono(sp, 11.5, 400.0).lh(17.0))
                        .color(sp.muted)
                        .wrap(),
                ),
        )
        .child(scale)
        .child(summary)
}

fn setting_row(key: &'static str, title: &str, desc: &str, control: El, sp: &SettingsPal) -> El {
    row()
        .key(key)
        .w_full()
        .gap(16.0)
        .items_center()
        .justify_between()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text(title.to_owned())
                        .font(mono(sp, 12.5, 500.0).lh(16.0))
                        .color(sp.ink),
                )
                .child(
                    text(desc.to_owned())
                        .font(mono(sp, 11.5, 400.0).lh(17.0))
                        .color(sp.muted)
                        .wrap(),
                ),
        )
        .child(row().shrink().items_center().justify_end().child(control))
}

fn setting_row_wrap(
    key: &'static str,
    title: &str,
    desc: &str,
    control: El,
    wrap: bool,
    sp: &SettingsPal,
) -> El {
    if !wrap {
        return setting_row(key, title, desc, control, sp);
    }
    col()
        .key(key)
        .w_full()
        .gap(14.0)
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    text(title.to_owned())
                        .font(mono(sp, 12.5, 500.0).lh(16.0))
                        .color(sp.ink),
                )
                .child(
                    text(desc.to_owned())
                        .font(mono(sp, 11.5, 400.0).lh(17.0))
                        .color(sp.muted)
                        .wrap(),
                ),
        )
        .child(row().w_full().justify_end().child(control))
}

fn section_group(key: &'static str, label: &str, sp: &SettingsPal, rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .px(20.0)
        .radius(8.0)
        .fill(sp.layer1)
        .box_shadow(ring_in(sp.border_muted))
        .transition(Transition::none())
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT);

    let count = rows.len();
    for (idx, r) in rows.into_iter().enumerate() {
        card = card.child(el().w_full().py(19.0).child(r));
        if idx + 1 < count {
            card = card.child(rule(0.5, sp.border_base));
        }
    }

    col()
        .key(key)
        .w_full()
        .gap(14.0)
        .transition(Transition::none())
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(
            text(label.to_owned())
                .font(mono(sp, 12.5, 500.0).lh(16.0))
                .color(sp.ink),
        )
        .child(card)
}

fn nav_item(
    id: &'static str,
    label: &str,
    ic: &'static Icon,
    active: bool,
    sp: &SettingsPal,
) -> El {
    let ink = if active { sp.ink } else { sp.muted };
    row()
        .key(format!("set-nav-{id}"))
        .w_full()
        .h(28.0)
        .px(6.0)
        .gap(8.0)
        .radius(6.0)
        .items_center()
        .fill(if active {
            sp.layer3
        } else {
            Color::TRANSPARENT
        })
        .hover(if active { sp.layer3 } else { sp.layer1 })
        .hover_group()
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .cursor(Cursor::Pointer)
        .child(icon(ic, 15.0).color(ink).group_color(sp.ink))
        .child(
            text(label.to_owned())
                .font(mono(sp, 12.0, if active { 500.0 } else { 400.0 }).lh(16.0))
                .color(ink)
                .group_color(sp.ink)
                .nowrap(),
        )
        .on_press(move |s: &mut AppState, tx: &mut Tx| s.set_settings_category(id, tx))
}

fn dropdown_option(
    key: String,
    prefix: Option<El>,
    label: String,
    selected: bool,
    sp: &SettingsPal,
    on_press: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let mut left = row().gap(8.0).items_center().grow(1.0).min_w(0.0);
    if let Some(p) = prefix {
        left = left.child(p);
    }
    left = left.child(
        text(label)
            .font(mono_tnum(sp, 12.0, if selected { 500.0 } else { 400.0 }).lh(16.0))
            .color(sp.ink)
            .truncate(),
    );

    let mut r = row()
        .key(key)
        .w_full()
        .h(30.0)
        .px(8.0)
        .gap(8.0)
        .radius(5.0)
        .items_center()
        .justify_between()
        .fill(Color::TRANSPARENT)
        .hover(sp.layer3)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .cursor(Cursor::Pointer)
        .child(left);
    if selected {
        r = r.child(icon(&icons::CHECK, 12.5).color(sp.ink));
    }
    r.on_press(on_press)
}

fn ui_scale_label(percent: u32, system_scale: f32) -> String {
    if percent == 0 {
        let sys_pct = if system_scale.is_finite() && system_scale > 0.0 {
            (system_scale.clamp(0.75, 2.5) * 100.0).round() as u32
        } else {
            100
        };
        format!("Auto ({sys_pct}%)")
    } else {
        format!("{percent}%")
    }
}

fn build_dropdown_menu(
    dd_id: &'static str,
    s: &AppState,
    system_scale: f32,
    sp: &SettingsPal,
) -> Option<(&'static str, El)> {
    let (trigger_key, heading, width, options): (&'static str, &'static str, f32, Vec<El>) =
        match dd_id {
            "nav" => {
                let items = [
                    ("general", "General"),
                    ("appearance", "Appearance"),
                    ("typing", "Typing"),
                    ("sound", "Sound"),
                    ("shortcuts", "Shortcuts"),
                    ("about", "About"),
                ];
                (
                    "dd-nav",
                    "Settings",
                    188.0,
                    items
                        .into_iter()
                        .map(|(id, lbl)| {
                            let active = s.settings_category == id;
                            dropdown_option(
                                format!("dd-opt-nav-{id}"),
                                None,
                                lbl.to_owned(),
                                active,
                                sp,
                                move |s, tx| {
                                    s.set_settings_category(id, tx);
                                    s.close_settings_dropdown();
                                },
                            )
                        })
                        .collect(),
                )
            }
            "theme" => (
                "dd-theme",
                "Themes",
                244.0,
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
                            sp,
                            move |s, _tx| {
                                s.set_theme(tid);
                                s.close_settings_dropdown();
                            },
                        )
                    })
                    .collect(),
            ),
            "ui_scale" => (
                "dd-ui-scale",
                "UI scale",
                176.0,
                PRESET_UI_SCALES
                    .iter()
                    .map(|&pct| {
                        let active = s.config.ui_scale == pct;
                        dropdown_option(
                            format!("dd-opt-scale-{pct}"),
                            None,
                            ui_scale_label(pct, system_scale),
                            active,
                            sp,
                            move |s, _tx| {
                                s.set_ui_scale(pct);
                                s.close_settings_dropdown();
                            },
                        )
                    })
                    .collect(),
            ),
            "font_family" => {
                let mut opts = Vec::with_capacity(s.system_fonts.len() + 1);
                opts.push(dropdown_option(
                    "dd-opt-font-default".to_owned(),
                    None,
                    fonts::DEFAULT_FONT_LABEL.to_owned(),
                    s.config.font_family.is_empty(),
                    sp,
                    |s, _tx| {
                        s.set_font_family("");
                        s.close_settings_dropdown();
                    },
                ));
                for name in &s.system_fonts {
                    let chosen = name.clone();
                    let active = s.config.font_family.eq_ignore_ascii_case(name);
                    opts.push(dropdown_option(
                        format!("dd-opt-font-{}", name.to_lowercase().replace(' ', "-")),
                        None,
                        name.clone(),
                        active,
                        sp,
                        move |s, _tx| {
                            s.set_font_family(&chosen);
                            s.close_settings_dropdown();
                        },
                    ));
                }
                ("dd-font-family", "Font family", 268.0, opts)
            }
            "text_align" => (
                "dd-text-align",
                "Alignment",
                164.0,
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
                        sp,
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
                "Arena width",
                204.0,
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
                        sp,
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
                "Default mode",
                156.0,
                [(TestMode::Words, "Words"), (TestMode::Time, "Time")]
                    .iter()
                    .map(|&(m, lbl)| {
                        let active = s.config.mode == m;
                        dropdown_option(
                            format!("dd-opt-mode-{}", m.as_str()),
                            None,
                            lbl.to_owned(),
                            active,
                            sp,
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
                                sp,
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
                                sp,
                                move |s, tx| {
                                    s.set_time_limit(l, tx);
                                    s.close_settings_dropdown();
                                },
                            )
                        })
                        .collect()
                };
                ("dd-limit", "Length", 164.0, opts)
            }
            "language" => (
                "dd-language",
                "Languages",
                192.0,
                SUPPORTED_LANGUAGES
                    .iter()
                    .map(|&code| {
                        let active = s.config.language == code;
                        dropdown_option(
                            format!("dd-opt-lang-{code}"),
                            None,
                            title_lang(code),
                            active,
                            sp,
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
                "Min accuracy",
                156.0,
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
                            sp,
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
                "Sound packs",
                196.0,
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
                        sp,
                        move |s, _tx| {
                            s.set_sound_pack(id);
                            s.close_settings_dropdown();
                        },
                    )
                })
                .collect(),
            ),
            _ => return None,
        };

    let mut list = col().w_full().gap(1.0).child(
        el().w_full().px(8.0).pt(5.0).pb(4.0).child(
            text(heading.to_owned())
                .font(mono(sp, 11.0, 500.0).lh(14.0))
                .color(sp.muted),
        ),
    );
    for opt in options {
        list = list.child(opt);
    }

    let max_menu_h = match dd_id {
        "font_family" | "theme" => 212.0,
        _ => 456.0,
    };
    let menu = col()
        .key("settings-dd-menu")
        .w(width)
        .max_h(max_menu_h)
        .padding(4.0)
        .radius(8.0)
        .fill(sp.layer2)
        .box_shadow(Shadow {
            y: 10.0,
            blur: 28.0,
            color: sp.drop_shadow,
            ..Shadow::default()
        })
        .box_shadow(ring_out(sp.menu_ring))
        .origin(1.0, 0.0)
        .transition(Transition::scale_anchor(0.96, Vec2::new(1.0, 0.0)).springs(DROPDOWN_SPRINGS))
        .on_press(|_: &mut AppState| {})
        .child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0));

    Some((trigger_key, menu))
}

fn shortcut_row(key_id: &'static str, keys: &str, desc: &str, sp: &SettingsPal) -> El {
    row()
        .key(key_id)
        .w_full()
        .items_center()
        .justify_between()
        .gap(16.0)
        .child(
            text(desc.to_owned())
                .font(mono(sp, 12.0, 400.0).lh(16.0))
                .color(sp.ink),
        )
        .child(
            el().px(7.0)
                .py(3.0)
                .radius(5.0)
                .fill(sp.layer2)
                .box_shadow(ring_in(sp.border_muted))
                .child(
                    text(keys.to_owned())
                        .font(mono(sp, 11.0, 500.0).lh(14.0))
                        .color(sp.muted)
                        .nowrap(),
                ),
        )
}

fn nearest_stop<const N: usize>(val: u32, stops: [u32; N]) -> usize {
    stops
        .iter()
        .enumerate()
        .min_by_key(|(_, s)| s.abs_diff(val))
        .map_or(0, |(i, _)| i)
}

fn font_size_meta(px: u32) -> (&'static str, &'static str) {
    match px {
        26 => (
            "Compact",
            "Fits more words per line across smaller screens.",
        ),
        30 => (
            "Balanced",
            "Default reading scale with comfortable line spacing.",
        ),
        36 => (
            "Large",
            "Generous glyph clarity for relaxed typing sessions.",
        ),
        42 => ("Extra large", "High-visibility text for wide displays."),
        _ => ("Focus", "Maximum scale for single-line immersion."),
    }
}

fn volume_meta(pct: u32) -> (&'static str, &'static str) {
    match pct {
        0 => (
            "Muted",
            "Silence keystroke feedback while keeping pack selected.",
        ),
        25 => ("Quiet", "Subtle tactile clicks for low-noise environments."),
        50 => ("Medium", "Balanced keystroke feedback at half output gain."),
        75 => ("Loud", "Crisp, forward mechanical switch clicks."),
        _ => ("Full", "Maximum output gain for keystroke audio."),
    }
}

fn category_label(id: &str) -> &'static str {
    match id {
        "appearance" => "Appearance",
        "typing" => "Typing",
        "sound" => "Sound",
        "shortcuts" => "Shortcuts",
        "about" => "About",
        _ => "Preferences",
    }
}

pub fn settings_page(s: &AppState, win_w: f32, system_scale: f32, theme: &Theme) -> El {
    let sp = settings_pal(theme, s.active_family, s.config.transparent_bg);
    let raw_query = s.settings_query.text.trim().to_lowercase();
    let is_searching = !raw_query.is_empty();
    let active_cat = if is_searching {
        "search"
    } else {
        s.settings_category
    };
    let narrow = win_w > 0.0 && win_w < 800.0;
    let wrap_rows = narrow;

    let search_focused = s.settings_query.focused;
    let search_lit = search_focused || is_searching;

    let search_input = text_input(&s.settings_query, mono(&sp, 12.0, 400.0).lh(16.0))
        .key("settings-query")
        .label("Search settings")
        .single_line()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .color(sp.ink)
        .caret_color(sp.accent)
        .placeholder("Search", sp.muted.alpha(0.65))
        .on_edit(|s: &mut AppState| &mut s.settings_query)
        .on_input_key(
            |s: &mut AppState, ev: &KeyEvent, tx: &mut Tx| match ev.key {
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
            },
        );

    let mut search_row = row()
        .key("settings-search")
        .w_full()
        .h(28.0)
        .px(6.0)
        .gap(8.0)
        .radius(6.0)
        .items_center()
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .fill(if search_lit {
            sp.hover
        } else {
            Color::TRANSPARENT
        })
        .hover(sp.hover)
        .child(icon(&icons::SEARCH, 14.0).color(sp.muted))
        .child(search_input);
    if search_focused {
        search_row = search_row.box_shadow(ring_in(sp.accent.alpha(0.75)));
    }
    if is_searching {
        search_row = search_row.child(
            el().key("settings-search-clear")
                .size(18.0, 18.0)
                .radius(4.0)
                .center()
                .role("button")
                .label_static("Clear search")
                .hover(sp.layer3)
                .cursor(Cursor::Pointer)
                .child(
                    text("×")
                        .font(mono(&sp, 12.0, 500.0).lh(12.0))
                        .color(sp.muted),
                )
                .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_settings_query(tx)),
        );
    }

    let back_btn = tactile(
        row()
            .key("settings-back")
            .h(30.0)
            .px(10.0)
            .gap(7.0)
            .radius(6.0)
            .items_center()
            .fill(sp.layer1)
            .box_shadow(ring_in(sp.border_base))
            .hover(sp.layer2)
            .hover_group()
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .cursor(Cursor::Pointer)
            .child(
                icon(&icons::ARROW_LEFT, 13.5)
                    .color(sp.muted)
                    .group_color(sp.ink),
            )
            .child(
                text("Back to app")
                    .font(mono(&sp, 12.0, 500.0).lh(16.0))
                    .color(sp.muted)
                    .group_color(sp.ink)
                    .nowrap(),
            ),
    )
    .on_press(|s: &mut AppState, tx: &mut Tx| s.close_settings(tx));

    let dd_open = |id: &str| s.settings_dropdown == Some(id);

    // Shared row builders so General, Appearance, Typing, Sound, and Search all stay uniform.
    let caret_row = || {
        setting_row_wrap(
            "row-caret-style",
            "Caret style",
            "Choose how the active typing cursor is drawn",
            row()
                .gap(10.0)
                .items_center()
                .child(caret_card(
                    CaretStyle::Line,
                    "Line",
                    s.config.caret_style == CaretStyle::Line,
                    s.char_width_ratio,
                    &sp,
                ))
                .child(caret_card(
                    CaretStyle::Block,
                    "Block",
                    s.config.caret_style == CaretStyle::Block,
                    s.char_width_ratio,
                    &sp,
                ))
                .child(caret_card(
                    CaretStyle::Underline,
                    "Underline",
                    s.config.caret_style == CaretStyle::Underline,
                    s.char_width_ratio,
                    &sp,
                )),
            wrap_rows,
            &sp,
        )
    };
    let theme_row = || {
        setting_row(
            "row-theme",
            "Theme",
            "Color palette across pace (Shift+Tab)",
            dropdown_trigger(
                "dd-theme",
                "theme",
                dd_open("theme"),
                Some(theme_dots(theme, 8.0)),
                theme.name,
                &sp,
            ),
            &sp,
        )
    };
    let font_row = || {
        let cur_px = s.config.effective_font_size();
        let stop = nearest_stop(cur_px, PRESET_FONT_SIZES);
        let (lbl, detail) = font_size_meta(cur_px);
        let summary_label = format!("{lbl} ({cur_px} px)");
        stepped_slider(
            SliderSpec {
                key: "slider-font-size",
                title: "Font size",
                desc: "Scale typing arena text (Ctrl+= / - / 0)",
                stop_count: PRESET_FONT_SIZES.len(),
                active_stop: stop,
                summary_label: &summary_label,
                summary_desc: detail,
            },
            &sp,
            move |s, idx| {
                let target = PRESET_FONT_SIZES[idx];
                if s.config.effective_font_size() != target {
                    s.set_font_size(target);
                }
            },
        )
    };
    let ui_scale_row = || {
        let lbl = ui_scale_label(s.config.ui_scale, system_scale);
        setting_row(
            "row-ui-scale",
            "UI scale",
            "Follow OS text scaling or lock interface zoom",
            dropdown_trigger(
                "dd-ui-scale",
                "ui_scale",
                dd_open("ui_scale"),
                None,
                &lbl,
                &sp,
            ),
            &sp,
        )
    };
    let font_family_row = || {
        let lbl = fonts::display_label(&s.config.font_family);
        setting_row(
            "row-font-family",
            "Font family",
            "Choose any installed monospace font from your system",
            dropdown_trigger(
                "dd-font-family",
                "font_family",
                dd_open("font_family"),
                None,
                &lbl,
                &sp,
            ),
            &sp,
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
            dropdown_trigger(
                "dd-text-align",
                "text_align",
                dd_open("text_align"),
                None,
                lbl,
                &sp,
            ),
            &sp,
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
            "Narrower lines reduce eye travel; wider lines show more words",
            dropdown_trigger(
                "dd-test-width",
                "test_width",
                dd_open("test_width"),
                None,
                lbl,
                &sp,
            ),
            &sp,
        )
    };
    let smooth_row = || {
        setting_row(
            "row-smooth-caret",
            "Smooth caret",
            "Glide horizontally between characters while typing",
            round_toggle(
                "tgl-smooth-caret",
                "Smooth caret",
                s.config.smooth_caret,
                &sp,
                |s, _tx| {
                    s.set_smooth_caret(!s.config.smooth_caret);
                },
            ),
            &sp,
        )
    };
    let keytips_row = || {
        setting_row(
            "row-keytips",
            "Shortcut hints",
            "Show esc and tab key hints above the homepage footer",
            round_toggle(
                "tgl-keytips",
                "Shortcut hints",
                s.config.show_keytips,
                &sp,
                |s, _tx| {
                    s.set_show_keytips(!s.config.show_keytips);
                },
            ),
            &sp,
        )
    };
    let transparent_row = || {
        setting_row(
            "row-transparent-bg",
            "Transparent background",
            "Show the desktop behind Pace. Your compositor controls the blur.",
            round_toggle(
                "tgl-transparent-bg",
                "Transparent background",
                s.config.transparent_bg,
                &sp,
                |s, _tx| {
                    s.set_transparent_bg(!s.config.transparent_bg);
                },
            ),
            &sp,
        )
    };
    let opacity_row = || {
        let enabled = s.config.transparent_bg;
        let min = crate::config::MIN_BG_OPACITY;
        let max = crate::config::MAX_BG_OPACITY;
        let pct = s.config.bg_opacity.clamp(min, max);
        let frac = (pct - min) as f32 / (max - min) as f32;
        let accent = shift_srgb(sp.accent, 0.02);
        let thumb_top = shift_srgb(sp.accent, 0.09);

        let track = el()
            .key("opacity-track")
            .pin(Some(8.0), Some(13.0), Some(8.0), None)
            .h(2.0)
            .radius(1.0)
            .fill(sp.layer3)
            .child(
                el().key("opacity-progress")
                    .pin(Some(0.0), Some(0.0), None, Some(0.0))
                    .w_frac(frac)
                    .radius(1.0)
                    .fill(accent),
            );

        let thumb = row()
            .key("opacity-thumb-lane")
            .pin(Some(0.0), Some(6.0), Some(0.0), None)
            .h(16.0)
            .child(el().grow(frac))
            .child(
                el().key("opacity-thumb")
                    .size(16.0, 16.0)
                    .radius(8.0)
                    .center()
                    .gradient(thumb_top, sp.accent)
                    .box_shadow(ring_in(sp.border_strong))
                    .child(
                        el().size(7.0, 7.0)
                            .radius(3.5)
                            .fill(sp.ink.alpha(0.92))
                            .box_shadow(ring_in(Color::BLACK.alpha(0.25))),
                    ),
            )
            .child(el().grow(1.0 - frac));

        let mut slider = el()
            .key("slider-bg-opacity")
            .w(180.0)
            .h(28.0)
            .role("slider")
            .label_static("Background opacity")
            .aria_disabled(!enabled)
            .range_value(pct as f64, min as f64, max as f64)
            .range_step(1.0)
            .a11y_value(format!("{pct}%"))
            .child(
                row()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .child(track)
                    .child(thumb),
            );
        if enabled {
            slider = slider.cursor(Cursor::Pointer).on_drag(
                move |s: &mut AppState, g: &mut Drag, tx: &mut Tx| {
                    let x = ((g.x - 8.0) / (g.w - 16.0).max(1.0)).clamp(0.0, 1.0);
                    let val = min + (x * (max - min) as f32).round() as u32;
                    match g.phase {
                        Phase::Down | Phase::Move => {
                            tx.instant();
                            s.set_bg_opacity(val, false);
                        }
                        Phase::Up => {
                            tx.instant();
                            s.set_bg_opacity(val, true);
                        }
                    }
                },
            );
        } else {
            slider = slider.cursor(Cursor::Default);
        }

        let badge = el()
            .key("opacity-badge")
            .w(56.0)
            .h(28.0)
            .radius(6.0)
            .center()
            .fill(sp.layer2)
            .box_shadow(ring_in(sp.border_base))
            .child(
                text(format!("{pct}%"))
                    .font(mono(&sp, 11.5, 500.0))
                    .color(sp.ink)
                    .nowrap(),
            );

        let controls = row()
            .gap(10.0)
            .items_center()
            .opacity(if enabled { 1.0 } else { 0.42 })
            .child(slider)
            .child(badge);

        setting_row_wrap(
            "row-bg-opacity",
            "Background opacity",
            "Lower values show more of the desktop behind Pace",
            controls,
            narrow,
            &sp,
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
            dropdown_trigger("dd-mode", "mode", dd_open("mode"), None, lbl, &sp),
            &sp,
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
            dropdown_trigger("dd-limit", "limit", dd_open("limit"), None, &lbl, &sp),
            &sp,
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
                &sp,
            ),
            &sp,
        )
    };
    let punc_row = || {
        setting_row(
            "row-punctuation",
            "Punctuation",
            "Add capitalization, commas, periods, and quotes",
            round_toggle(
                "tgl-punctuation",
                "Punctuation",
                s.config.punctuation,
                &sp,
                |s, tx| {
                    s.toggle_punctuation(tx);
                },
            ),
            &sp,
        )
    };
    let num_row = || {
        setting_row(
            "row-numbers",
            "Numbers",
            "Mix numeric tokens into the typing stream",
            round_toggle("tgl-numbers", "Numbers", s.config.numbers, &sp, |s, tx| {
                s.toggle_numbers(tx);
            }),
            &sp,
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
            dropdown_trigger("dd-min-acc", "min_acc", dd_open("min_acc"), None, &lbl, &sp),
            &sp,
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
            "Mechanical switch clicks, plays a sample on change",
            dropdown_trigger("dd-sound", "sound", dd_open("sound"), None, lbl, &sp),
            &sp,
        )
    };
    let sound_status_row = || {
        let msg = s.sound.status_message()?;
        Some(
            row()
                .key("row-sound-status")
                .w_full()
                .items_center()
                .justify_between()
                .gap(16.0)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text("Audio status")
                                .font(mono(&sp, 13.0, 500.0))
                                .color(sp.error),
                        )
                        .child(
                            text(msg)
                                .font(mono(&sp, 12.0, 400.0))
                                .color(sp.muted)
                                .wrap(),
                        ),
                ),
        )
    };
    let vol_row = || {
        let cur = (s.sound.volume * 100.0).round() as u32;
        let stop = nearest_stop(cur, VOLUME_STOPS);
        let (lbl, detail) = volume_meta(VOLUME_STOPS[stop]);
        let summary_label = format!("{lbl} ({cur}%)");
        stepped_slider(
            SliderSpec {
                key: "slider-volume",
                title: "Volume",
                desc: "Output gain for keystroke audio feedback",
                stop_count: VOLUME_STOPS.len(),
                active_stop: stop,
                summary_label: &summary_label,
                summary_desc: detail,
            },
            &sp,
            move |s, idx| {
                let target = VOLUME_STOPS[idx];
                if (s.sound.volume * 100.0).round() as u32 != target {
                    s.set_sound_volume(target);
                }
            },
        )
    };

    let (page_title, page_sub) = if is_searching {
        (
            "Search",
            format!(
                "Filtering settings for \"{}\"",
                s.settings_query.text.trim()
            ),
        )
    } else {
        match active_cat {
            "appearance" => (
                "Appearance",
                "Theme palette, font scale, alignment, and cursor style".to_owned(),
            ),
            "typing" => (
                "Typing",
                "Test rules, word lists, modifiers, and fail thresholds".to_owned(),
            ),
            "sound" => (
                "Sound",
                "Mechanical key-click packs and audio gain".to_owned(),
            ),
            "shortcuts" => (
                "Shortcuts",
                "Keyboard controls available anywhere in pace".to_owned(),
            ),
            "about" => (
                "About",
                "Application version, renderer, and local config details".to_owned(),
            ),
            _ => (
                "Preferences",
                "Customize preferences, theme, and default behavior".to_owned(),
            ),
        }
    };

    let header = row()
        .key("settings-tab-header")
        .w_full()
        .items_start()
        .justify_between()
        .gap(16.0)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(4.0)
                .child(
                    text(page_title)
                        .font(mono(&sp, 15.5, 600.0).lh(20.0))
                        .color(sp.ink),
                )
                .child(
                    text(page_sub)
                        .font(mono(&sp, 12.0, 400.0).lh(18.0))
                        .color(sp.muted),
                ),
        )
        .child(
            tactile(
                row()
                    .key("settings-reset")
                    .h(28.0)
                    .px(11.0)
                    .gap(6.0)
                    .radius(6.0)
                    .items_center()
                    .fill(if s.reset_confirming {
                        sp.error.alpha(0.18)
                    } else {
                        sp.layer2
                    })
                    .box_shadow(ring_in(if s.reset_confirming {
                        sp.error.alpha(0.55)
                    } else {
                        sp.border_base
                    }))
                    .hover(if s.reset_confirming {
                        sp.error.alpha(0.26)
                    } else {
                        sp.layer3
                    })
                    .cursor(Cursor::Pointer)
                    .child(icon(&icons::ROTATE_CW, 12.5).color(if s.reset_confirming {
                        sp.error
                    } else {
                        sp.muted
                    }))
                    .child(
                        text(if s.reset_confirming {
                            "Confirm reset?"
                        } else {
                            "Reset defaults"
                        })
                        .font(mono(&sp, 11.5, 500.0).lh(16.0))
                        .color(if s.reset_confirming { sp.error } else { sp.ink })
                        .nowrap(),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.click_reset_settings(tx)),
        );

    let header_band = col()
        .key("settings-tab-header-band")
        .w_full()
        .pt(if narrow { 16.0 } else { 48.0 })
        .fill(sp.bg)
        .sticky_top(0.0)
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(header)
        .child(
            el().key("settings-tab-header-fade")
                .pin(Some(0.0), None, Some(0.0), Some(-24.0))
                .h(24.0)
                .gradient(sp.bg, sp.bg.alpha(0.0)),
        );

    let mut groups: Vec<El> = Vec::new();
    let mut visible_dropdowns: Vec<&'static str> = Vec::new();

    if narrow {
        visible_dropdowns.push("nav");
    }

    if is_searching {
        let mut appearance_rows = Vec::new();
        if matches_query(
            &raw_query,
            &["caret", "cursor", "style", "block", "line", "underline"],
        ) {
            appearance_rows.push(caret_row());
        }
        if matches_query(
            &raw_query,
            &["theme", "color", "palette", "dark", "light", theme.name],
        ) {
            appearance_rows.push(theme_row());
            visible_dropdowns.push("theme");
        }
        if matches_query(&raw_query, &["font", "size", "scale", "text", "zoom"]) {
            appearance_rows.push(font_row());
        }
        if matches_query(
            &raw_query,
            &[
                "font",
                "family",
                "typeface",
                "mono",
                "system",
                &s.config.font_family,
            ],
        ) {
            appearance_rows.push(font_family_row());
            visible_dropdowns.push("font_family");
        }
        if matches_query(
            &raw_query,
            &["ui", "scale", "zoom", "dpi", "display", "auto"],
        ) {
            appearance_rows.push(ui_scale_row());
            visible_dropdowns.push("ui_scale");
        }
        if matches_query(
            &raw_query,
            &["text", "align", "left", "center", "right", "justify"],
        ) {
            appearance_rows.push(align_row());
            visible_dropdowns.push("text_align");
        }
        if matches_query(&raw_query, &["width", "normal", "wide", "max", "layout"]) {
            appearance_rows.push(width_row());
            visible_dropdowns.push("test_width");
        }
        if matches_query(
            &raw_query,
            &["smooth", "caret", "cursor", "glide", "animation"],
        ) {
            appearance_rows.push(smooth_row());
        }
        if matches_query(
            &raw_query,
            &[
                "shortcut", "hints", "keytips", "esc", "tab", "hide", "homepage",
            ],
        ) {
            appearance_rows.push(keytips_row());
        }
        if matches_query(
            &raw_query,
            &[
                "transparent",
                "transparency",
                "opacity",
                "blur",
                "glass",
                "translucent",
                "background",
                "desktop",
                "compositor",
            ],
        ) {
            appearance_rows.push(transparent_row());
            appearance_rows.push(opacity_row());
        }
        if !appearance_rows.is_empty() {
            groups.push(section_group(
                "grp-appearance",
                "Appearance",
                &sp,
                appearance_rows,
            ));
        }

        let mut typing_rows = Vec::new();
        if matches_query(&raw_query, &["mode", "words", "time", "default"]) {
            typing_rows.push(mode_row());
            visible_dropdowns.push("mode");
        }
        if matches_query(
            &raw_query,
            &["length", "limit", "duration", "seconds", "count"],
        ) {
            typing_rows.push(limit_row());
            visible_dropdowns.push("limit");
        }
        if matches_query(&raw_query, &["language", "english", "dictionary", "vocab"]) {
            typing_rows.push(lang_row());
            visible_dropdowns.push("language");
        }
        if matches_query(
            &raw_query,
            &["punctuation", "comma", "period", "capital", "quotes"],
        ) {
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
            groups.push(section_group("grp-typing", "Typing", &sp, typing_rows));
        }

        let mut sound_rows = Vec::new();
        if matches_query(
            &raw_query,
            &[
                "sound",
                "audio",
                "click",
                "pack",
                "switch",
                "creams",
                "lavenders",
            ],
        ) {
            sound_rows.push(sound_row());
            visible_dropdowns.push("sound");
        }
        if matches_query(&raw_query, &["sound", "audio", "volume", "gain", "loud"]) {
            sound_rows.push(vol_row());
        }
        if !sound_rows.is_empty() {
            if let Some(status) = sound_status_row() {
                sound_rows.push(status);
            }
            groups.push(section_group("grp-sound", "Sound", &sp, sound_rows));
        }

        let sc_defs = [
            ("sc-palette", "Tab / Ctrl+K", "Open command palette"),
            ("sc-theme", "Shift+Tab", "Cycle next theme"),
            ("sc-settings", "Ctrl+,", "Open or close settings"),
            ("sc-esc", "Esc", "Restart test / go back"),
            ("sc-del", "Ctrl+Backspace", "Delete current word"),
            ("sc-font", "Ctrl+= / - / 0", "Scale or reset font size"),
            ("sc-stats", "S", "Open stats dashboard"),
            ("sc-practice", "P", "Practice missed words"),
            ("sc-repeat", "Enter", "Repeat same test"),
        ];
        let sc_rows: Vec<El> = sc_defs
            .into_iter()
            .filter(|(_, k, d)| matches_query(&raw_query, &["shortcut", "key", "hotkey", k, d]))
            .map(|(id, k, d)| shortcut_row(id, k, d, &sp))
            .collect();
        if !sc_rows.is_empty() {
            groups.push(section_group("grp-shortcuts", "Shortcuts", &sp, sc_rows));
        }

        if groups.is_empty() {
            groups.push(
                col()
                    .key("grp-empty")
                    .w_full()
                    .py(56.0)
                    .gap(12.0)
                    .items_center()
                    .child(
                        text(format!(
                            "No settings match \"{}\"",
                            s.settings_query.text.trim()
                        ))
                        .font(mono(&sp, 12.5, 500.0))
                        .color(sp.ink),
                    )
                    .child(
                        tactile(
                            row()
                                .key("settings-empty-clear")
                                .h(28.0)
                                .px(12.0)
                                .radius(6.0)
                                .items_center()
                                .fill(sp.layer2)
                                .box_shadow(ring_in(sp.border_muted))
                                .hover(sp.layer3)
                                .cursor(Cursor::Pointer)
                                .child(
                                    text("Clear search")
                                        .font(mono(&sp, 11.5, 500.0))
                                        .color(sp.ink),
                                ),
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
                    &sp,
                    vec![
                        caret_row(),
                        theme_row(),
                        font_family_row(),
                        ui_scale_row(),
                        font_row(),
                        align_row(),
                        width_row(),
                        smooth_row(),
                        keytips_row(),
                        transparent_row(),
                        opacity_row(),
                    ],
                ));
                visible_dropdowns.extend([
                    "theme",
                    "font_family",
                    "ui_scale",
                    "text_align",
                    "test_width",
                ]);
            }
            "typing" => {
                groups.push(section_group(
                    "grp-typing",
                    "Behavior",
                    &sp,
                    vec![
                        mode_row(),
                        limit_row(),
                        lang_row(),
                        min_acc_row(),
                        punc_row(),
                        num_row(),
                    ],
                ));
                visible_dropdowns.extend(["mode", "limit", "language", "min_acc"]);
            }
            "sound" => {
                let mut rows = vec![sound_row(), vol_row()];
                if let Some(status) = sound_status_row() {
                    rows.push(status);
                }
                groups.push(section_group("grp-sound", "Audio", &sp, rows));
                visible_dropdowns.push("sound");
            }
            "shortcuts" => {
                groups.push(section_group(
                    "grp-sc-nav",
                    "Navigation",
                    &sp,
                    vec![
                        shortcut_row("sc-palette", "Tab / Ctrl+K", "Open command palette", &sp),
                        shortcut_row("sc-theme", "Shift+Tab", "Cycle next theme", &sp),
                        shortcut_row("sc-settings", "Ctrl+,", "Open or close settings", &sp),
                        shortcut_row("sc-esc", "Esc", "Restart test / go back", &sp),
                    ],
                ));
                groups.push(section_group(
                    "grp-sc-typing",
                    "Typing",
                    &sp,
                    vec![
                        shortcut_row("sc-del", "Ctrl+Backspace", "Delete current word", &sp),
                        shortcut_row("sc-font", "Ctrl+= / - / 0", "Scale or reset font size", &sp),
                    ],
                ));
                groups.push(section_group(
                    "grp-sc-results",
                    "Results",
                    &sp,
                    vec![
                        shortcut_row("sc-stats", "S", "Open stats dashboard", &sp),
                        shortcut_row("sc-practice", "P", "Practice missed words", &sp),
                        shortcut_row("sc-repeat", "Enter", "Repeat same test", &sp),
                    ],
                ));
            }
            "about" => {
                let app_row = row()
                    .key("row-app")
                    .w_full()
                    .gap(12.0)
                    .items_center()
                    .justify_between()
                    .child(
                        row()
                            .gap(12.0)
                            .items_center()
                            .child(
                                el().size(28.0, 28.0)
                                    .radius(6.0)
                                    .center()
                                    .fill(sp.layer2)
                                    .box_shadow(ring_in(sp.border_muted))
                                    .child(
                                        text("P")
                                            .font(mono(&sp, 12.5, 600.0).lh(14.0))
                                            .color(sp.ink),
                                    ),
                            )
                            .child(
                                col()
                                    .gap(2.0)
                                    .child(
                                        text("pace")
                                            .font(mono(&sp, 12.5, 500.0).lh(16.0))
                                            .color(sp.ink),
                                    )
                                    .child(
                                        text("Minimalist native typing test")
                                            .font(mono(&sp, 11.5, 400.0).lh(16.0))
                                            .color(sp.muted),
                                    ),
                            ),
                    )
                    .child(
                        el().px(7.0)
                            .py(2.5)
                            .radius(4.0)
                            .fill(sp.layer2)
                            .box_shadow(ring_in(sp.border_muted))
                            .child(
                                text(concat!("v", env!("CARGO_PKG_VERSION")))
                                    .font(mono_tnum(&sp, 11.0, 500.0).lh(14.0))
                                    .color(sp.muted),
                            ),
                    );

                groups.push(section_group(
                    "grp-about",
                    "Application",
                    &sp,
                    vec![
                        app_row,
                        setting_row(
                            "row-renderer",
                            "Renderer",
                            "GPU-accelerated UI runtime",
                            text("Rune · Vulkan")
                                .font(mono(&sp, 12.0, 500.0))
                                .color(sp.muted),
                            &sp,
                        ),
                        setting_row(
                            "row-active-theme",
                            "Active theme",
                            theme.description,
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(theme_dots(theme, 8.0))
                                .child(
                                    text(theme.name)
                                        .font(mono(&sp, 12.0, 500.0))
                                        .color(sp.muted)
                                        .nowrap(),
                                ),
                            &sp,
                        ),
                        setting_row(
                            "row-config-path",
                            "Config file",
                            &{
                                let full = s.config.path.display().to_string();
                                if let Some(home) = std::env::var_os("HOME") {
                                    let home_s = home.to_string_lossy();
                                    if let Some(rest) = full.strip_prefix(home_s.as_ref()) {
                                        format!("~{rest}")
                                    } else {
                                        full
                                    }
                                } else {
                                    full
                                }
                            },
                            text("config.ini")
                                .font(mono(&sp, 11.5, 500.0))
                                .color(sp.muted)
                                .nowrap(),
                            &sp,
                        ),
                    ],
                ));

                let (update_desc, update_btn_label, update_url) = match &s.update_status {
                    crate::updater::UpdateStatus::Idle => (
                        "Check GitHub Releases for newer versions".to_owned(),
                        "Check now",
                        None,
                    ),
                    crate::updater::UpdateStatus::Checking => {
                        ("Checking GitHub Releases...".to_owned(), "Checking", None)
                    }
                    crate::updater::UpdateStatus::UpToDate => (
                        format!("You are up to date (v{})", env!("CARGO_PKG_VERSION")),
                        "Check again",
                        None,
                    ),
                    crate::updater::UpdateStatus::Available(info) => (
                        format!("v{} is available (run `pace update`)", info.version),
                        "Release notes",
                        Some(info.html_url.clone()),
                    ),
                    crate::updater::UpdateStatus::Unavailable(err) => {
                        (format!("Could not check ({err})"), "Retry", None)
                    }
                };

                let is_checking = s.update_status == crate::updater::UpdateStatus::Checking;
                let check_base = row()
                    .key("about-check-updates")
                    .min_w(112.0)
                    .px(12.0)
                    .h(28.0)
                    .gap(7.0)
                    .radius(6.0)
                    .center()
                    .role("button")
                    .aria_disabled(is_checking)
                    .fill(sp.layer2)
                    .box_shadow(ring_in(sp.border_base))
                    .transition(Transition::none());

                let check_btn = if is_checking {
                    let spinner = el()
                        .key("about-check-spinner")
                        .role("progressbar")
                        .label_static("Checking for updates")
                        .size(13.0, 13.0)
                        .child(
                            icon(&icons::LOADER_RING, 13.0)
                                .absolute(0.0, 0.0)
                                .color(sp.muted)
                                .opacity(0.25),
                        )
                        .child(
                            icon(&icons::LOADER_ARC, 13.0)
                                .absolute(0.0, 0.0)
                                .color(sp.ink)
                                .looping(LoopSpec::rotation(0.85).essential(true)),
                        );
                    check_base.cursor(Cursor::Default).child(
                        row()
                            .key("about-check-content-checking")
                            .gap(7.0)
                            .items_center()
                            .animated_changes()
                            .transition(Transition::opacity().springs(STATUS_SPRINGS))
                            .child(spinner)
                            .child(
                                text(update_btn_label)
                                    .font(mono(&sp, 11.5, 500.0))
                                    .color(sp.muted)
                                    .nowrap(),
                            ),
                    )
                } else {
                    tactile(
                        check_base
                            .cursor(Cursor::Pointer)
                            .hover_fill(sp.hover)
                            .child(
                                text(update_btn_label)
                                    .key(format!("about-check-label-{update_btn_label}"))
                                    .font(mono(&sp, 11.5, 500.0))
                                    .color(sp.ink)
                                    .nowrap()
                                    .animated_changes()
                                    .transition(Transition::opacity().springs(STATUS_SPRINGS)),
                            )
                            .on_press(move |s: &mut AppState, tx: &mut Tx| {
                                if let Some(url) = &update_url {
                                    crate::updater::open_url(url);
                                } else {
                                    s.check_updates_manual(tx);
                                }
                            }),
                    )
                };

                let whats_new_btn = tactile(
                    el().key("about-whats-new")
                        .px(10.0)
                        .h(28.0)
                        .radius(6.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .fill(sp.layer2)
                        .box_shadow(ring_in(sp.border_base))
                        .hover_fill(sp.hover)
                        .transition(Transition::none())
                        .child(
                            text("What's new")
                                .font(mono(&sp, 11.5, 500.0))
                                .color(sp.ink)
                                .nowrap(),
                        )
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.open_changelog(tx)),
                );

                groups.push(section_group(
                    "grp-updates",
                    "Updates",
                    &sp,
                    vec![
                        setting_row(
                            "row-check-updates",
                            "Check for updates",
                            &update_desc,
                            check_btn,
                            &sp,
                        ),
                        setting_row(
                            "row-auto-updates",
                            "Check automatically",
                            "Look for new releases in the background at startup",
                            round_toggle(
                                "tg-auto-updates",
                                "Check for updates automatically",
                                s.config.check_updates,
                                &sp,
                                |s, _| {
                                    s.set_check_updates(!s.config.check_updates);
                                },
                            ),
                            &sp,
                        ),
                        setting_row(
                            "row-show-changelog",
                            "Show changelog after updates",
                            "Display What's new once on launch after upgrading",
                            round_toggle(
                                "tg-show-changelog",
                                "Show changelog after updates",
                                s.config.show_changelog,
                                &sp,
                                |s, _| {
                                    s.set_show_changelog(!s.config.show_changelog);
                                },
                            ),
                            &sp,
                        ),
                        setting_row(
                            "row-whats-new",
                            "Release notes",
                            "Review changes included in this version",
                            whats_new_btn,
                            &sp,
                        ),
                    ],
                ));
            }
            _ => {
                groups.push(section_group(
                    "grp-general",
                    "General",
                    &sp,
                    vec![
                        caret_row(),
                        theme_row(),
                        lang_row(),
                        mode_row(),
                        limit_row(),
                        smooth_row(),
                        punc_row(),
                        num_row(),
                    ],
                ));
                groups.push(section_group(
                    "grp-display",
                    "Arena",
                    &sp,
                    vec![
                        font_family_row(),
                        ui_scale_row(),
                        font_row(),
                        width_row(),
                        align_row(),
                        keytips_row(),
                    ],
                ));
                visible_dropdowns.extend([
                    "theme",
                    "language",
                    "mode",
                    "limit",
                    "font_family",
                    "ui_scale",
                    "test_width",
                    "text_align",
                ]);
            }
        }
    }

    let mut body = col()
        .key("settings-content-body")
        .w_full()
        .gap(32.0)
        .pt(28.0)
        .pb(80.0)
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT);

    if let Some(msg) = &s.toast_msg {
        body = body.child(
            el().key("settings-toast").child(
                text(msg.clone())
                    .font(mono(&sp, 12.0, 500.0))
                    .color(sp.accent),
            ),
        );
    }

    for g in groups {
        body = body.child(g);
    }

    let content_col = col()
        .key("settings-content")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .max_w(728.0)
        .px(4.0)
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(header_band)
        .child(body);

    let scroller = if narrow {
        let nav_bar = row()
            .key("settings-mobile-nav")
            .w_full()
            .px(16.0)
            .pt(crate::views::TITLEBAR_HEIGHT)
            .pb(10.0)
            .items_center()
            .justify_between()
            .border_sides([0.0, 0.0, 0.5, 0.0], sp.border_muted)
            .child(back_btn)
            .child(dropdown_trigger(
                "dd-nav",
                "nav",
                dd_open("nav"),
                None,
                category_label(s.settings_category),
                &sp,
            ));

        col()
            .w_full()
            .h_full()
            .child(nav_bar)
            .child(col().w_full().px(16.0).pt(12.0).pb(4.0).child(search_row))
            .child(
                col()
                    .key("settings-scroll")
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .px(16.0)
                    .scroll(ScrollSpec::default())
                    .child(content_col),
            )
    } else {
        let t = ((win_w - 800.0) / (1008.0 - 800.0)).clamp(0.0, 1.0);
        let rail_w = 240.0 + 16.0 * t;
        let content_gap = 12.0 + 16.0 * t;

        let rail = col()
            .key("settings-sidebar")
            .w(rail_w)
            .pt(50.0)
            .pb(48.0)
            .pr(12.0)
            .gap(16.0)
            .sticky_top(0.0)
            .child(el().w_full().pb(12.0).child(back_btn))
            .child(search_row)
            .child(
                col()
                    .w_full()
                    .gap(4.0)
                    .child(nav_item(
                        "general",
                        "Preferences",
                        &icons::SLIDERS,
                        active_cat == "general",
                        &sp,
                    ))
                    .child(nav_item(
                        "appearance",
                        "Appearance",
                        &icons::PALETTE,
                        active_cat == "appearance",
                        &sp,
                    ))
                    .child(nav_item(
                        "typing",
                        "Typing",
                        &icons::KEYBOARD,
                        active_cat == "typing",
                        &sp,
                    ))
                    .child(nav_item(
                        "sound",
                        "Sound",
                        &icons::VOLUME,
                        active_cat == "sound",
                        &sp,
                    )),
            )
            .child(
                col()
                    .w_full()
                    .gap(4.0)
                    .child(nav_item(
                        "shortcuts",
                        "Shortcuts",
                        &icons::COMMAND,
                        active_cat == "shortcuts",
                        &sp,
                    ))
                    .child(nav_item(
                        "about",
                        "About",
                        &icons::INFO,
                        active_cat == "about",
                        &sp,
                    )),
            );

        col()
            .key("settings-scroll")
            .w_full()
            .h_full()
            .scroll(ScrollSpec::default())
            .child(
                row().w_full().px(24.0).justify_center().child(
                    row()
                        .w_full()
                        .max_w(1056.0 - 48.0)
                        .items_start()
                        .child(rail)
                        .child(content_col.ml(content_gap)),
                ),
            )
    };

    let mut page = el()
        .key("settings-page")
        .w_full()
        .h_full()
        .fill(sp.bg)
        .transition(Transition::none())
        .child(scroller);

    if let Some(dd_id) = s.settings_dropdown
        && visible_dropdowns.contains(&dd_id)
        && let Some((trigger_key, menu)) = build_dropdown_menu(dd_id, s, system_scale, &sp)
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
