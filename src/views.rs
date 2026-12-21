use rune::tok::{Family, TextStyle};
use rune::{
    Anim, ChromeInsets, Color, Cursor, Curve, Edge, El, Icon, MotionBlur, MotionIntent, ScrollSpec,
    Shadow, Span, SystemMaterial, Transition, Tx, Vec2, col, el, icon, rich, row, spacer, text,
};

use std::borrow::Cow;

use crate::chart::result_chart_view;
use crate::config::{CaretStyle, TextAlign};
use crate::engine::{
    Engine, EngineState, TIME_LIMITS, TestMode, WORD_LIMITS, format_language_label,
};
use crate::fonts;
use crate::heatmap::heatmap_view;
use crate::icons;
use crate::motion::{
    self, BLINK_FADE_SECS, CARET_SPRING, EASE_OUT, FOCUS_FADE_IN_SECS, FOCUS_FADE_OUT_SECS,
    MODAL_SPRINGS, PB_CROWN_SPRINGS, SCROLL_SPRING, SONNER_EASE, STATUS_SPRINGS, TOAST_MORPH_SECS,
    TOAST_SPRINGS, ToggleColors, tactile,
};
use crate::stats::format_local_short;
use crate::theme::Theme;
use crate::{AppState, Page};

pub const TITLEBAR_HEIGHT: f32 = 40.0;

#[derive(Clone, Debug)]
pub struct CanvasLine {
    pub start_word: usize,
    pub end_word: usize,
    pub width: f32,
}

pub fn typing_arena_width(window_w: f32, test_width: crate::config::TestWidth) -> f32 {
    (window_w - 160.0).min(test_width.pixels()).max(420.0)
}

#[derive(Clone, Debug, Default)]
pub struct LayoutCache {
    layout_version: u64,
    available_width: f32,
    font_size: u32,
    char_width_milli: u32,
    text_align: Option<TextAlign>,
    pub lines: Vec<CanvasLine>,
    pub word_to_line: Vec<usize>,
    pub max_line_w: f32,
    pub char_width: f32,
    pub line_height: f32,
    pub line_spacing: f32,
    pub line_pitch: f32,
}

impl LayoutCache {
    fn metrics(font_size: u32, container_w: f32, char_width_ratio: f32) -> (u32, f32, f32) {
        let ratio_milli = (char_width_ratio * 1000.0).round() as u32;
        let char_width = font_size as f32 * char_width_ratio;
        let buffer = char_width * 2.5;
        let avail = (container_w - 8.0 - buffer).max(char_width * 4.0);
        (ratio_milli, char_width, avail)
    }

    fn matches_metrics(
        &self,
        engine: &Engine,
        font_size: u32,
        avail: f32,
        ratio_milli: u32,
        align: TextAlign,
    ) -> bool {
        self.layout_version == engine.layout_version
            && (self.available_width - avail).abs() < 1.0
            && self.font_size == font_size
            && self.char_width_milli == ratio_milli
            && self.text_align == Some(align)
            && self.word_to_line.len() == engine.words.len()
            && !self.lines.is_empty()
    }

    pub fn matches(
        &self,
        engine: &Engine,
        font_size: u32,
        container_w: f32,
        align: TextAlign,
        char_width_ratio: f32,
    ) -> bool {
        let (ratio_milli, _, avail) = Self::metrics(font_size, container_w, char_width_ratio);
        self.matches_metrics(engine, font_size, avail, ratio_milli, align)
    }

    pub fn ensure(
        &mut self,
        engine: &Engine,
        font_size: u32,
        container_w: f32,
        align: TextAlign,
        char_width_ratio: f32,
    ) {
        let (ratio_milli, char_width, avail) =
            Self::metrics(font_size, container_w, char_width_ratio);
        if self.matches_metrics(engine, font_size, avail, ratio_milli, align) {
            return;
        }
        let fs = font_size as f32;
        let line_height = (fs * 1.28).round();
        let line_spacing = (line_height * 0.26).round();
        let line_pitch = line_height + line_spacing;

        self.layout_version = engine.layout_version;
        self.available_width = avail;
        self.font_size = font_size;
        self.char_width_milli = ratio_milli;
        self.text_align = Some(align);
        self.char_width = char_width;
        self.line_height = line_height;
        self.line_spacing = line_spacing;
        self.line_pitch = line_pitch;

        self.lines.clear();
        self.word_to_line.clear();
        self.word_to_line.resize(engine.words.len(), 0);
        self.max_line_w = 0.0;

        if align == TextAlign::Justify {
            let target_w = avail.floor();
            let widths: Vec<f32> = engine
                .words
                .iter()
                .map(|w| w.display_char_count() as f32 * char_width)
                .collect();
            let breaks = crate::justify::break_lines_balanced(&widths, char_width, target_w);
            for (line_idx, br) in breaks.iter().enumerate() {
                self.lines.push(CanvasLine {
                    start_word: br.start_word,
                    end_word: br.end_word,
                    width: br.width,
                });
                for slot in &mut self.word_to_line[br.start_word..=br.end_word] {
                    *slot = line_idx;
                }
                self.max_line_w = self.max_line_w.max(br.width);
            }
            if self.lines.len() >= 2 {
                self.max_line_w = target_w;
            }
            return;
        }

        let mut line_idx = 0usize;
        let mut line_start = 0usize;
        let mut cur_w = 0.0_f32;

        for (i, w) in engine.words.iter().enumerate() {
            let ww = w.display_char_count() as f32 * char_width;
            if i == line_start {
                cur_w = ww;
                self.word_to_line[i] = line_idx;
            } else {
                let needed = char_width + ww;
                if cur_w + needed <= avail {
                    cur_w += needed;
                    self.word_to_line[i] = line_idx;
                } else {
                    self.lines.push(CanvasLine {
                        start_word: line_start,
                        end_word: i - 1,
                        width: cur_w,
                    });
                    self.max_line_w = self.max_line_w.max(cur_w);
                    line_idx += 1;
                    line_start = i;
                    cur_w = ww;
                    self.word_to_line[i] = line_idx;
                }
            }
        }
        if line_start < engine.words.len() {
            self.lines.push(CanvasLine {
                start_word: line_start,
                end_word: engine.words.len() - 1,
                width: cur_w,
            });
            self.max_line_w = self.max_line_w.max(cur_w);
        }
    }

    pub fn line_x(&self, line: &CanvasLine, align: TextAlign, effective_margin: f32) -> f32 {
        let diff = self.max_line_w - line.width;
        match align {
            TextAlign::Center if diff > 0.0 => (effective_margin + diff / 2.0).floor(),
            TextAlign::Right if diff > 0.0 => (effective_margin + diff).floor(),
            _ => effective_margin,
        }
    }

    pub fn justify_space_add(&self, line: &CanvasLine, line_idx: usize, align: TextAlign) -> f32 {
        if align != TextAlign::Justify || line_idx + 1 >= self.lines.len() {
            return 0.0;
        }
        let num_spaces = line.end_word.saturating_sub(line.start_word);
        crate::justify::balanced_space_add(line.width, self.max_line_w, num_spaces, self.char_width)
    }
}

fn win_control_btn(
    key: &'static str,
    ic: &'static Icon,
    label: &'static str,
    hover_fill: Color,
    hover_fg: Color,
    theme: &Theme,
    on_press: fn(&mut AppState, &mut Tx),
) -> El {
    el().key(key)
        .size(28.0, 28.0)
        .radius(14.0)
        .center()
        .cursor(Cursor::Pointer)
        .label(label)
        .fill(Color::TRANSPARENT)
        .hover_fill(hover_fill)
        .hover_group_pointer()
        .transition(Transition::none())
        .child(icon(ic, 16.0).color(theme.text_muted).group_color(hover_fg))
        .on_press(on_press)
}

fn window_controls_bar(theme: &Theme, show_buttons: bool, maximized: bool) -> El {
    let mut bar = row()
        .key("window-drag-strip")
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h(TITLEBAR_HEIGHT)
        .px(12.0)
        .items_center()
        .justify_end()
        .window_drag();

    if show_buttons {
        let max_icon = if maximized {
            &icons::WINDOW_RESTORE
        } else {
            &icons::WINDOW_MAXIMIZE
        };
        let max_label = if maximized { "Restore" } else { "Maximize" };
        bar = bar.child(
            row()
                .key("window-controls")
                .gap(6.0)
                .items_center()
                .no_window_drag()
                .child(win_control_btn(
                    "win-btn-min",
                    &icons::WINDOW_MINIMIZE,
                    "Minimize",
                    theme.card_hover_bg,
                    theme.text,
                    theme,
                    |_, tx| tx.minimize(),
                ))
                .child(win_control_btn(
                    "win-btn-max",
                    max_icon,
                    max_label,
                    theme.card_hover_bg,
                    theme.text,
                    theme,
                    |_, tx| tx.toggle_maximized(),
                ))
                .child(win_control_btn(
                    "win-btn-close",
                    &icons::WINDOW_CLOSE,
                    "Close",
                    theme.error.alpha(0.20),
                    theme.error,
                    theme,
                    |_, tx| tx.close_window(),
                )),
        );
    }

    bar
}

pub fn app_view(
    s: &AppState,
    window_size: (f32, f32),
    system_scale: f32,
    insets: ChromeInsets,
    maximized: bool,
) -> El {
    let t = s.theme();
    let win_w = window_size.0.max(640.0);
    let show_controls =
        cfg!(target_os = "linux") && insets.leading <= 0.0 && insets.trailing <= 0.0;
    let body = match s.page {
        Page::Typing | Page::Results => {
            let is_typing = s.page == Page::Typing;
            let content = if is_typing {
                typing_page(s, win_w, t)
            } else {
                results_page(s, win_w, t)
            };
            let mut shell = col()
                .key("arena-shell")
                .w_full()
                .h_full()
                .items_center()
                .pt(TITLEBAR_HEIGHT)
                .pb(24.0)
                .transition(Transition::none())
                .frame_motion(Anim::INSTANT)
                .child_exit(Transition::none())
                .child_exit_motion(Anim::INSTANT);
            if is_typing {
                shell = shell.child(mode_bar_view(s, t));
            }
            shell.child(content.grow(1.0).min_h(0.0))
        }
        Page::Stats => stats_page(s, win_w, t),
        Page::Settings => crate::settings::settings_page(s, win_w, system_scale, t),
    };

    let page_host = el()
        .key("page-host")
        .w_full()
        .h_full()
        .instant_entrances()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(body);

    let bg_alpha = if s.config.transparent_bg {
        (s.config
            .bg_opacity
            .clamp(crate::config::MIN_BG_OPACITY, crate::config::MAX_BG_OPACITY) as f32)
            / 100.0
    } else {
        1.0
    };
    let mut root = col()
        .key("pace-root")
        .w_full()
        .h_full()
        .fill(t.bg.alpha(bg_alpha))
        .child(page_host)
        .child(window_controls_bar(t, show_controls, maximized));
    if s.config.transparent_bg && bg_alpha < 1.0 {
        root = root.system_material(SystemMaterial::Backdrop);
    }

    if s.changelog_open {
        root = root.child(changelog_modal(s, t));
    }

    let on_about = s.page == Page::Settings
        && s.settings_category == "about"
        && s.settings_query.text.trim().is_empty();
    let pill = match select_bottom_pill(PillInput {
        page: s.page,
        engine_state: s.engine.state,
        palette_open: s.palette_open,
        changelog_open: s.changelog_open,
        on_about,
        toast: s.toast.as_ref(),
        update_status: &s.update_status,
        update_check_active: s.update_check_started_at.is_some(),
        update_feedback_visible: s.update_feedback_clear_at.is_some(),
        update_dismissed: s.update_dismissed,
    }) {
        BottomPill::Toast(toast) => Some(feedback_toast(s, toast, t)),
        BottomPill::UpdateAvailable(info) => Some(update_toast(s, info, t)),
        BottomPill::UpdateCheck => Some(update_check_toast(s, t)),
        BottomPill::None => None,
    };
    root = root.child(bottom_pill_host(s, pill));

    if s.palette_open {
        root = root.child(crate::palette::palette_view(s));
    }

    root
}

fn modal_ring(color: Color) -> Shadow {
    Shadow {
        spread: 1.0,
        color,
        inset: true,
        ..Shadow::default()
    }
}

fn changelog_modal(s: &AppState, theme: &Theme) -> El {
    let font = s.active_family;
    let entry = crate::changelog::current_entry();
    let show_after = s.config.show_changelog;

    let mut list = col().w_full().gap(8.0);
    for item in entry.items {
        list = list.child(
            row()
                .w_full()
                .gap(10.0)
                .items_start()
                .child(el().w(5.0).h(5.0).radius(2.5).mt(6.0).fill(theme.accent))
                .child(
                    text(item)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap()
                        .font(fonts::style(font, 12.0, 400.0).lh(18.0))
                        .color(theme.text),
                ),
        );
    }

    let card = col()
        .key("changelog-card")
        .w(540.0)
        .max_w(540.0)
        .px(22.0)
        .py(18.0)
        .gap(16.0)
        .radius(12.0)
        .fill(theme.card_bg)
        .box_shadow(modal_ring(theme.border))
        .box_shadow(Shadow {
            y: 14.0,
            blur: 36.0,
            color: Color::BLACK.alpha(0.45),
            ..Shadow::default()
        })
        .animated_changes()
        .transition(Transition::scale(0.94).springs(MODAL_SPRINGS))
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    row()
                        .gap(10.0)
                        .items_center()
                        .child(
                            text("What's new")
                                .font(fonts::style(font, 15.0, 600.0).lh(20.0))
                                .color(theme.text),
                        )
                        .child(
                            el().px(7.0)
                                .py(2.0)
                                .radius(5.0)
                                .fill(theme.accent.alpha(0.16))
                                .box_shadow(modal_ring(theme.accent.alpha(0.35)))
                                .child(
                                    text(format!("v{}", entry.version))
                                        .font(fonts::style(font, 11.0, 600.0).lh(14.0))
                                        .color(theme.accent),
                                ),
                        ),
                )
                .child(
                    el().key("changelog-close")
                        .size(26.0, 26.0)
                        .radius(13.0)
                        .center()
                        .role("button")
                        .label_static("Close what's new")
                        .cursor(Cursor::Pointer)
                        .fill(Color::TRANSPARENT)
                        .hover_fill(theme.card_hover_bg)
                        .hover_group_pointer()
                        .transition(Transition::none())
                        .child(
                            icon(&icons::WINDOW_CLOSE, 13.0)
                                .color(theme.text_muted)
                                .group_color(theme.text),
                        )
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.close_changelog(tx)),
                ),
        )
        .child(list)
        .child(
            row()
                .w_full()
                .pt(12.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border.alpha(0.6))
                .items_center()
                .justify_between()
                .child(
                    row()
                        .key("changelog-toggle-row")
                        .gap(8.0)
                        .items_center()
                        .child(motion::toggle_switch(
                            "changelog-toggle",
                            "Show changelog after updates",
                            show_after,
                            ToggleColors {
                                track_on: theme.accent,
                                track_off: theme.card_hover_bg,
                                thumb_on: theme.accent_fg,
                                thumb_off: theme.text_muted,
                                border_off: theme.border,
                            },
                            |s: &mut AppState, _tx: &mut Tx| {
                                s.set_show_changelog(!s.config.show_changelog);
                            },
                        ))
                        .child(
                            text("Show after updates")
                                .font(fonts::style(font, 11.5, 500.0))
                                .color(theme.text_muted),
                        ),
                )
                .child(tactile(
                    el().key("changelog-ok")
                        .px(14.0)
                        .h(30.0)
                        .radius(6.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .fill(theme.accent)
                        .hover_fill(theme.accent.alpha(0.88))
                        .transition(Transition::none())
                        .child(
                            text("Got it")
                                .font(fonts::style(font, 12.0, 600.0))
                                .color(theme.accent_fg)
                                .nowrap(),
                        )
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.close_changelog(tx)),
                )),
        )
        .on_press(|_: &mut AppState, _tx: &mut Tx| {});

    el().key("changelog-backdrop")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .fill(Color::BLACK.alpha(0.50))
        .animated_changes()
        .transition(Transition::opacity().springs(MODAL_SPRINGS))
        .child(card)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.close_changelog(tx))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BottomPill<'a> {
    None,
    Toast(&'a crate::ToastState),
    UpdateAvailable(&'a crate::updater::ReleaseInfo),
    UpdateCheck,
}

#[derive(Clone, Copy)]
struct PillInput<'a> {
    page: Page,
    engine_state: EngineState,
    palette_open: bool,
    changelog_open: bool,
    on_about: bool,
    toast: Option<&'a crate::ToastState>,
    update_status: &'a crate::updater::UpdateStatus,
    update_check_active: bool,
    update_feedback_visible: bool,
    update_dismissed: bool,
}

fn select_bottom_pill(input: PillInput<'_>) -> BottomPill<'_> {
    if input.palette_open || input.changelog_open {
        return BottomPill::None;
    }
    if let Some(toast) = input.toast {
        return BottomPill::Toast(toast);
    }
    let typing_active = input.page == Page::Typing && input.engine_state == EngineState::Running;
    if typing_active || input.update_dismissed {
        return BottomPill::None;
    }
    match input.update_status {
        crate::updater::UpdateStatus::Available(info) => BottomPill::UpdateAvailable(info),
        crate::updater::UpdateStatus::Checking if !input.on_about && input.update_check_active => {
            BottomPill::UpdateCheck
        }
        crate::updater::UpdateStatus::UpToDate | crate::updater::UpdateStatus::Unavailable(_)
            if !input.on_about && input.update_feedback_visible =>
        {
            BottomPill::UpdateCheck
        }
        _ => BottomPill::None,
    }
}

fn toast_text_color(kind: crate::ToastKind, theme: &Theme) -> Color {
    match kind {
        crate::ToastKind::Info => theme.text,
        crate::ToastKind::Error => theme.error,
    }
}

fn toast_ring_color(kind: crate::ToastKind, theme: &Theme) -> Color {
    match kind {
        crate::ToastKind::Info => theme.text.alpha(0.12),
        crate::ToastKind::Error => theme.error.alpha(0.32),
    }
}

fn bottom_pill_host(s: &AppState, pill: Option<El>) -> El {
    let bottom = match s.page {
        Page::Typing | Page::Results if s.config.show_keytips => 90.0,
        Page::Typing | Page::Results => 36.0,
        Page::Stats | Page::Settings => 18.0,
    };
    let mut host = row()
        .key("update-pill-host")
        .pin(Some(0.0), None, Some(0.0), Some(bottom))
        .justify_center()
        .items_center();
    if let Some(pill) = pill {
        host = host.child(pill);
    }
    host
}

type PillDismiss = (&'static str, fn(&mut AppState, &mut Tx));

fn pill_shell(
    state_key: &'static str,
    has_action: bool,
    ring_color: Color,
    dismiss: Option<PillDismiss>,
    content: El,
    theme: &Theme,
) -> El {
    let sonner_enter_exit = Transition::move_edge(Edge::Bottom)
        .combined(Transition::opacity())
        .combined(Transition::scale_anchor(0.95, Vec2::new(0.5, 1.0)))
        .springs(TOAST_SPRINGS);

    let mut pill = row()
        .key("update-pill")
        .h(36.0)
        .pl(14.0)
        .pr(if has_action { 6.0 } else { 14.0 })
        .radius(18.0)
        .items_center()
        .justify_center()
        .origin(0.5, 1.0)
        .fill(theme.card_bg.alpha(0.84))
        .box_shadow(modal_ring(ring_color))
        .animated_changes()
        .frame_motion(Curve::tween(TOAST_MORPH_SECS, SONNER_EASE))
        .transition(sonner_enter_exit)
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(
            row()
                .key(state_key)
                .gap(10.0)
                .items_center()
                .frame_motion(Anim::INSTANT)
                .animated_changes()
                .transition(Transition::opacity().springs(STATUS_SPRINGS))
                .child(content),
        );

    if let Some((label, on_dismiss)) = dismiss {
        pill = pill
            .role("button")
            .label_static(label)
            .cursor(Cursor::Pointer)
            .hover_fill(theme.card_bg.alpha(0.94))
            .on_press(on_dismiss);
    }

    pill
}

fn feedback_toast(s: &AppState, toast: &crate::ToastState, theme: &Theme) -> El {
    let state_key = match toast.kind {
        crate::ToastKind::Info => "pill-state-toast-info",
        crate::ToastKind::Error => "pill-state-toast-error",
    };
    let inner = text(toast.message.clone())
        .font(fonts::style(s.active_family, 11.5, 500.0).lh(16.0))
        .color(toast_text_color(toast.kind, theme))
        .nowrap();
    pill_shell(
        state_key,
        false,
        toast_ring_color(toast.kind, theme),
        Some(("Dismiss notification", |s: &mut AppState, _tx: &mut Tx| {
            s.dismiss_toast();
        })),
        inner,
        theme,
    )
}

fn update_check_toast(s: &AppState, theme: &Theme) -> El {
    use crate::updater::UpdateStatus;

    let font = s.active_family;
    let (state_key, spinner, label, label_color) = match &s.update_status {
        UpdateStatus::Checking => (
            "pill-state-checking",
            Some(motion::spinner(
                "update-check-spinner",
                "Checking for updates",
                14.0,
                theme.accent,
            )),
            "Checking for updates...".to_owned(),
            theme.text,
        ),
        UpdateStatus::UpToDate => (
            "pill-state-uptodate",
            None,
            format!("Up to date · v{}", crate::updater::CURRENT_VERSION),
            theme.text,
        ),
        UpdateStatus::Unavailable(_) => (
            "pill-state-check-failed",
            None,
            "Update check failed".to_owned(),
            theme.error,
        ),
        UpdateStatus::Idle | UpdateStatus::Available(_) => {
            return el().key("update-check-toast-empty");
        }
    };

    let mut inner = row().gap(8.0).items_center();
    if let Some(sp) = spinner {
        inner = inner.child(sp);
    }
    inner = inner.child(
        text(label)
            .font(fonts::style(font, 11.5, 500.0).lh(16.0))
            .color(label_color)
            .nowrap(),
    );

    pill_shell(
        state_key,
        false,
        theme.text.alpha(0.12),
        Some((
            "Dismiss update notification",
            AppState::dismiss_update_popup,
        )),
        inner,
        theme,
    )
}

fn update_toast(s: &AppState, info: &crate::updater::ReleaseInfo, theme: &Theme) -> El {
    use crate::updater::UpdateInstallState;

    let font = s.active_family;
    let install_state = &s.update_install_state;
    let is_updating = matches!(install_state, UpdateInstallState::Updating);
    let is_ready = matches!(install_state, UpdateInstallState::Ready { .. });
    let is_failed = matches!(install_state, UpdateInstallState::Failed(_));

    let (state_key, heading, label_color) = match install_state {
        UpdateInstallState::Idle => (
            "pill-state-available",
            format!("v{} available", info.version),
            theme.text,
        ),
        UpdateInstallState::Updating => (
            "pill-state-updating",
            format!("Updating to v{}...", info.version),
            theme.text,
        ),
        UpdateInstallState::Ready { version, .. } => {
            ("pill-state-ready", format!("v{version} ready"), theme.text)
        }
        UpdateInstallState::Failed(_) => {
            ("pill-state-failed", "Update failed".to_owned(), theme.error)
        }
    };

    let mut inner = row().gap(8.0).items_center();
    if is_updating {
        inner = inner.child(motion::spinner(
            "update-toast-spinner",
            "Installing update",
            14.0,
            theme.accent,
        ));
    }
    inner = inner.child(
        text(heading)
            .font(fonts::style(font, 11.5, 500.0).lh(16.0))
            .color(label_color)
            .nowrap(),
    );

    let mut content = row().gap(10.0).items_center().child(inner);
    if !is_updating {
        let action_label = if is_ready {
            "Restart"
        } else if is_failed {
            "Retry"
        } else {
            "Update"
        };
        let action_btn = tactile(
            row()
                .key("update-toast-action")
                .h(24.0)
                .px(10.0)
                .radius(12.0)
                .center()
                .role("button")
                .cursor(Cursor::Pointer)
                .fill(if is_failed {
                    theme.error.alpha(0.20)
                } else {
                    theme.accent
                })
                .hover_fill(if is_failed {
                    theme.error.alpha(0.28)
                } else {
                    theme.accent.alpha(0.88)
                })
                .transition(Transition::none())
                .child(
                    text(action_label)
                        .font(fonts::style(font, 11.0, 600.0))
                        .color(if is_failed {
                            theme.error
                        } else {
                            theme.accent_fg
                        })
                        .nowrap(),
                )
                .on_press(move |s: &mut AppState, tx: &mut Tx| {
                    if is_ready {
                        s.restart_after_update(tx);
                    } else {
                        s.start_self_update(tx);
                    }
                }),
        );
        content = content.child(action_btn);
    }

    let dismiss = (!is_updating).then_some((
        "Dismiss update notification",
        AppState::dismiss_update_popup as fn(&mut AppState, &mut Tx),
    ));
    pill_shell(
        state_key,
        !is_updating,
        theme.text.alpha(0.12),
        dismiss,
        content,
        theme,
    )
}

fn mode_button(
    key: String,
    label: &str,
    active: bool,
    interactive: bool,
    fixed_w: Option<f32>,
    ic: Option<&'static Icon>,
    (font, theme): (Family, &Theme),
) -> El {
    let fg = if active {
        theme.accent
    } else {
        theme.text_muted
    };
    let hover_fg = if active { theme.accent } else { theme.text };
    let weight = if active { 600.0 } else { 500.0 };
    let mut b = row()
        .key(key)
        .h(24.0)
        .px(7.0)
        .gap(5.0)
        .radius(4.0)
        .items_center()
        .cursor(if interactive {
            Cursor::Pointer
        } else {
            Cursor::Default
        });
    if interactive {
        b = b.hover_group_pointer();
    }
    if let Some(w) = fixed_w {
        b = b.w(w).px(0.0).justify_center();
    }
    if let Some(ic_def) = ic {
        let mut ic_el = icon(ic_def, 12.0).color(fg);
        if interactive {
            ic_el = ic_el.group_color(hover_fg);
        }
        b = b.child(ic_el);
    }
    let style = if fixed_w.is_some() {
        fonts::style(font, 12.0, weight).features("'tnum' 1")
    } else {
        fonts::style(font, 12.0, weight)
    };
    let mut lbl = text(label.to_owned()).font(style).color(fg).nowrap();
    if interactive {
        lbl = lbl.group_color(hover_fg);
        return b.child(lbl);
    }
    b.child(lbl)
}

fn mode_group_pill(key: &'static str, theme: &Theme) -> El {
    row()
        .key(key)
        .px(8.0)
        .py(4.0)
        .gap(2.0)
        .radius(7.0)
        .items_center()
        .fill(theme.card_hover_bg)
}

fn mode_bar_view(s: &AppState, theme: &Theme) -> El {
    let interactive = s.engine.state == EngineState::Idle;
    let words_active = s.engine.mode == TestMode::Words;
    let time_active = s.engine.mode == TestMode::Time;
    let punc_on = s.engine.punctuation_enabled;
    let num_on = s.engine.numbers_enabled;
    let font = s.active_family;

    let mut punc_btn = mode_button(
        "mod-punctuation".to_owned(),
        "punctuation",
        punc_on,
        interactive,
        None,
        Some(&icons::PUNCTUATION),
        (font, theme),
    );
    let mut num_btn = mode_button(
        "mod-numbers".to_owned(),
        "numbers",
        num_on,
        interactive,
        None,
        Some(&icons::NUMBERS),
        (font, theme),
    );
    let mut words_btn = mode_button(
        "mode-words".to_owned(),
        "words",
        words_active,
        interactive,
        None,
        Some(&icons::TYPE),
        (font, theme),
    );
    let mut time_btn = mode_button(
        "mode-time".to_owned(),
        "time",
        time_active,
        interactive,
        None,
        Some(&icons::CLOCK),
        (font, theme),
    );
    if interactive {
        punc_btn = punc_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.toggle_punctuation(tx));
        num_btn = num_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.toggle_numbers(tx));
        words_btn =
            words_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.set_mode(TestMode::Words, tx));
        time_btn =
            time_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.set_mode(TestMode::Time, tx));
    }

    let mods_group = mode_group_pill("mode-group-mods", theme)
        .child(punc_btn)
        .child(num_btn);
    let mode_group = mode_group_pill("mode-group-mode", theme)
        .child(words_btn)
        .child(time_btn);

    let mut limits_group = mode_group_pill("mode-group-limits", theme)
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT);
    if words_active {
        for &limit in &WORD_LIMITS {
            let active = s.config.word_limit == limit;
            let mut btn = mode_button(
                format!("word-limit-{limit}"),
                &limit.to_string(),
                active,
                interactive,
                Some(30.0),
                None,
                (font, theme),
            );
            if interactive {
                btn =
                    btn.on_press(move |s: &mut AppState, tx: &mut Tx| s.set_word_limit(limit, tx));
            }
            limits_group = limits_group.child(btn);
        }
    } else {
        for &limit in &TIME_LIMITS {
            let active = s.config.time_limit == limit;
            let mut btn = mode_button(
                format!("time-limit-{limit}"),
                &limit.to_string(),
                active,
                interactive,
                Some(30.0),
                None,
                (font, theme),
            );
            if interactive {
                btn =
                    btn.on_press(move |s: &mut AppState, tx: &mut Tx| s.set_time_limit(limit, tx));
            }
            limits_group = limits_group.child(btn);
        }
    }

    row()
        .key("mode-capsule")
        .gap(12.0)
        .items_center()
        .frame_motion(Anim::INSTANT)
        .opacity(if interactive { 1.0 } else { 0.0 })
        .opacity_motion(Curve::tween(
            if interactive {
                FOCUS_FADE_IN_SECS
            } else {
                FOCUS_FADE_OUT_SECS
            },
            EASE_OUT,
        ))
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(mods_group)
        .child(mode_group)
        .child(limits_group)
}

fn typing_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let arena_w = typing_arena_width(win_w, s.config.test_width);
    let font_size = s.config.effective_font_size();
    let font = s.active_family;
    let ratio = s.char_width_ratio;
    let cache: Cow<'_, LayoutCache> =
        if s.layout_cache
            .matches(&s.engine, font_size, arena_w, s.config.text_align, ratio)
        {
            Cow::Borrowed(&s.layout_cache)
        } else {
            let mut fresh = LayoutCache::default();
            fresh.ensure(&s.engine, font_size, arena_w, s.config.text_align, ratio);
            Cow::Owned(fresh)
        };
    let is_idle = s.engine.state == EngineState::Idle;
    let is_failed = s.engine.state == EngineState::Failed;

    let remaining_space = arena_w - cache.max_line_w;
    let effective_margin = if remaining_space > 0.0 && cache.max_line_w > 0.0 {
        (remaining_space / 2.0).floor().max(4.0)
    } else {
        4.0
    };

    let hud_el = if is_idle {
        row()
            .key("language-badge")
            .px(10.0)
            .py(4.0)
            .gap(8.0)
            .radius(6.0)
            .items_center()
            .opacity(0.75)
            .hover(Color::WHITE.alpha(0.05))
            .cursor(Cursor::Pointer)
            .child(icon(&icons::GLOBE, 15.0).color(theme.text_subtle))
            .child(
                text(format_language_label(s.engine.language))
                    .font(fonts::style(font, 14.0, 400.0))
                    .color(theme.text_subtle),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| {
                let next = crate::engine::next_language(s.engine.language);
                s.set_language(next, tx);
            })
    } else {
        let (hud_str, color) = if is_failed {
            let acc = s.engine.accuracy();
            let acc_str = if acc == acc.floor() {
                format!("{}%", acc as i32)
            } else {
                let mut r = (acc * 10.0).round() / 10.0;
                if r >= s.engine.min_accuracy as f64 {
                    r = s.engine.min_accuracy as f64 - 0.1;
                }
                format!("{r:.1}%")
            };
            (
                format!("test failed ({acc_str} < {}%)", s.engine.min_accuracy),
                theme.error,
            )
        } else if s.engine.mode == TestMode::Words {
            (
                format!("{}/{}", s.engine.current_word_index, s.engine.mode_limit),
                theme.accent,
            )
        } else {
            let rem = s.engine.remaining_seconds().ceil().max(0.0) as i32;
            (rem.to_string(), theme.accent)
        };
        row().w_full().pl(effective_margin).child(
            text(hud_str)
                .font(fonts::style(font, 28.0, 700.0).features("'tnum' 1"))
                .color(color),
        )
    };

    let hud_row = row()
        .key("hud-row")
        .w(arena_w)
        .h(36.0)
        .items_center()
        .justify_center()
        .transition(Transition::none())
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(hud_el);

    let canvas = typing_canvas(s, &cache, arena_w, effective_margin, theme);

    let footer = app_footer("typing-footer", win_w, is_idle, font, theme);

    let mut page = col()
        .key("typing-page")
        .w_full()
        .items_center()
        .pt(82.0)
        .transition(Transition::none())
        .frame_motion(Anim::INSTANT)
        .child(
            col()
                .w(arena_w)
                .gap(18.0)
                .items_center()
                .frame_motion(Anim::INSTANT)
                .child(hud_row)
                .child(canvas),
        )
        .child(spacer());

    if s.config.show_keytips {
        let keytips = col()
            .key("typing-keytips")
            .gap(7.0)
            .pb(24.0)
            .items_center()
            .opacity(if is_idle { 1.0 } else { 0.0 })
            .opacity_motion(Curve::tween(
                if is_idle {
                    FOCUS_FADE_IN_SECS
                } else {
                    FOCUS_FADE_OUT_SECS
                },
                EASE_OUT,
            ))
            .child(key_hint("esc", "restart test", font, theme))
            .child(key_hint("tab", "command palette", font, theme));
        page = page.child(keytips);
    }

    page.child(footer)
}

struct WordRenderCtx<'a> {
    cur_idx: usize,
    caret_style: CaretStyle,
    line_y: f32,
    char_w: f32,
    theme: &'a Theme,
}

#[derive(Default)]
struct WordSpanOutput {
    block_char: Option<(char, f32, f32, usize)>,
    caret_x: Option<f32>,
}

fn append_word_spans(
    word: &crate::engine::WordItem,
    word_idx: usize,
    word_x: f32,
    ctx: &WordRenderCtx<'_>,
    content: &mut String,
    spans: &mut Vec<Span>,
) -> WordSpanOutput {
    let mut out = WordSpanOutput::default();
    let w_start = content.len();

    if word_idx < ctx.cur_idx {
        if word.is_perfect() {
            content.push_str(word.text.as_ref());
            spans.push(Span::new(w_start, content.len()).color(ctx.theme.text));
        } else {
            let mut typed_chars = word.typed.chars();
            for tc in word.text.chars() {
                let cs = content.len();
                content.push(tc);
                let col = if typed_chars.next() == Some(tc) {
                    ctx.theme.text
                } else {
                    ctx.theme.error
                };
                spans.push(
                    Span::new(cs, content.len())
                        .color(col)
                        .underline(ctx.theme.error),
                );
            }
            if word.has_overflow() {
                let os = content.len();
                content.push_str(word.overflow_str());
                spans.push(
                    Span::new(os, content.len())
                        .color(ctx.theme.overflow)
                        .underline(ctx.theme.error),
                );
            }
        }
    } else if word_idx == ctx.cur_idx {
        let typed_len = word.typed_char_count();
        let mut typed_chars = word.typed.chars();
        for (ci, tc) in word.text.chars().enumerate() {
            let cs = content.len();
            content.push(tc);
            if ci < typed_len {
                let col = if typed_chars.next() == Some(tc) {
                    ctx.theme.text
                } else {
                    ctx.theme.error
                };
                spans.push(Span::new(cs, content.len()).color(col));
            } else {
                if ci == typed_len && ctx.caret_style == CaretStyle::Block {
                    out.block_char =
                        Some((tc, word_x + ci as f32 * ctx.char_w, ctx.line_y, typed_len));
                }
                spans.push(Span::new(cs, content.len()).color(ctx.theme.text_muted));
            }
        }
        if word.has_overflow() {
            let os = content.len();
            content.push_str(word.overflow_str());
            spans.push(Span::new(os, content.len()).color(ctx.theme.overflow));
        }
        out.caret_x = Some(word_x + typed_len as f32 * ctx.char_w);
    } else {
        content.push_str(word.text.as_ref());
        spans.push(Span::new(w_start, content.len()).color(ctx.theme.text_muted));
    }

    out
}

fn typing_canvas(
    s: &AppState,
    cache: &LayoutCache,
    arena_w: f32,
    effective_margin: f32,
    theme: &Theme,
) -> El {
    let fs = s.config.effective_font_size() as f32;
    let font = s.active_family;
    let line_h = cache.line_height.max(fs * 1.28);
    let line_spacing = cache.line_spacing.max((line_h * 0.26).round());
    let line_pitch = cache.line_pitch.max(line_h + line_spacing);
    let char_w = cache.char_width.max(fs * s.char_width_ratio);
    const CANVAS_PAD_Y: f32 = 4.0;
    let box_h = 3.0 * line_h + 2.0 * line_spacing + CANVAS_PAD_Y * 2.0;

    let cur_idx = s.engine.current_word_index;
    let active_line = cache
        .word_to_line
        .get(cur_idx)
        .copied()
        .unwrap_or_else(|| cache.lines.len().saturating_sub(1));
    let top_vis = active_line.saturating_sub(1);
    let bot_vis = top_vis + 2;
    let scroll_y = top_vis as f32 * line_pitch;

    let first_visible = active_line.saturating_sub(2);
    let last_visible = (active_line + 2).min(cache.lines.len().saturating_sub(1));

    let mono_style = fonts::style(font, fs, 400.0).lh(line_h);

    let mut target_caret_x = effective_margin;
    let mut target_caret_y = active_line as f32 * line_pitch;

    let mut line_stack = el()
        .key("canvas-lines")
        .w(arena_w)
        .h((cache.lines.len().max(1) as f32) * line_pitch);

    let mut line_els: Vec<El> = Vec::with_capacity(last_visible.saturating_sub(first_visible) + 1);
    let mut block_char: Option<(char, f32, f32, usize)> = None;

    if !cache.lines.is_empty() {
        for l_idx in first_visible..=last_visible {
            let line = &cache.lines[l_idx];
            let lx = cache.line_x(line, s.config.text_align, effective_margin);
            let ly = l_idx as f32 * line_pitch;
            let space_add = cache.justify_space_add(line, l_idx, s.config.text_align);
            let word_ctx = WordRenderCtx {
                cur_idx,
                caret_style: s.config.caret_style,
                line_y: ly,
                char_w,
                theme,
            };

            if space_add.abs() > 0.01 {
                let mut char_offset = 0usize;
                for (rel_idx, w) in s.engine.words[line.start_word..=line.end_word]
                    .iter()
                    .enumerate()
                {
                    let w_idx = line.start_word + rel_idx;
                    let extra_x = rel_idx as f32 * space_add;
                    let wx = lx + char_offset as f32 * char_w + extra_x;
                    let mut content = String::with_capacity(w.text.len() + w.typed.len());
                    let mut spans = Vec::with_capacity(w.text_char_count() + 2);
                    let out = append_word_spans(w, w_idx, wx, &word_ctx, &mut content, &mut spans);
                    if out.block_char.is_some() {
                        block_char = out.block_char;
                    }
                    if let Some(cx) = out.caret_x {
                        target_caret_x = cx;
                        target_caret_y = ly;
                    }

                    line_els.push(
                        el().key(format!("canvas-word-{l_idx}-{w_idx}"))
                            .absolute(wx, ly)
                            .transition(Transition::none())
                            .frame_motion(Anim::INSTANT)
                            .child(rich(content, spans).font(mono_style).nowrap()),
                    );
                    char_offset += if w_idx <= cur_idx {
                        w.text_char_count().max(w.typed_char_count()) + 1
                    } else {
                        w.text_char_count() + 1
                    };
                }
            } else {
                let mut content = String::with_capacity(128);
                let mut spans = Vec::with_capacity(24);
                let mut char_offset = 0usize;

                for (rel_idx, w) in s.engine.words[line.start_word..=line.end_word]
                    .iter()
                    .enumerate()
                {
                    let w_idx = line.start_word + rel_idx;
                    let wx = lx + char_offset as f32 * char_w;
                    let out = append_word_spans(w, w_idx, wx, &word_ctx, &mut content, &mut spans);
                    if out.block_char.is_some() {
                        block_char = out.block_char;
                    }
                    if let Some(cx) = out.caret_x {
                        target_caret_x = cx;
                        target_caret_y = ly;
                    }
                    if w_idx < line.end_word {
                        content.push(' ');
                    }
                    if w_idx < cur_idx {
                        char_offset += w.text_char_count().max(w.typed_char_count()) + 1;
                    }
                }

                line_els.push(
                    el().key(format!("canvas-line-{l_idx}"))
                        .absolute(lx, ly)
                        .transition(Transition::none())
                        .frame_motion(Anim::INSTANT)
                        .child(rich(content, spans).font(mono_style).nowrap()),
                );
            }
        }
    }

    let caret_active = !matches!(s.engine.state, EngineState::Completed | EngineState::Failed);
    let show_caret = s.caret_visible && caret_active;

    // Keep caret stably keyed across line wraps and idle blinks so its spring never resets.
    if caret_active {
        let (cx, cy, cw, ch, cr) = match s.config.caret_style {
            CaretStyle::Line => (target_caret_x, target_caret_y + 2.0, 3.0, line_h - 4.0, 1.5),
            CaretStyle::Block => (
                target_caret_x,
                target_caret_y + 2.0,
                char_w,
                line_h - 4.0,
                3.0,
            ),
            CaretStyle::Underline => (
                target_caret_x,
                target_caret_y + line_h - 5.0,
                char_w,
                3.0,
                1.5,
            ),
        };
        let smooth_running = s.config.smooth_caret && s.engine.state == EngineState::Running;
        let caret_anim: Anim = if smooth_running {
            CARET_SPRING.into()
        } else {
            Anim::INSTANT
        };
        let blink_anim: Anim = if s.config.smooth_caret && s.engine.state == EngineState::Idle {
            Curve::tween(BLINK_FADE_SECS, EASE_OUT).into()
        } else {
            Anim::INSTANT
        };
        let mut caret = el()
            .key("typing-caret")
            .motion_intent(MotionIntent::TYPING)
            .size(cw, ch)
            .radius(cr)
            .fill(theme.accent)
            .absolute(cx, cy)
            .opacity(if s.caret_visible { 1.0 } else { 0.0 })
            .opacity_motion(blink_anim)
            .transition(Transition::none())
            .frame_motion(caret_anim);
        if smooth_running && s.config.caret_style != CaretStyle::Block {
            caret = caret.motion_blur(
                MotionBlur::auto()
                    .with_shutter_angle(180.0)
                    .with_max_radius(7.0)
                    .with_smooth_shutter(true),
            );
        }
        line_stack = line_stack.child(caret);
    }

    for line_el in line_els {
        line_stack = line_stack.child(line_el);
    }

    // Key the inverted block glyph per character position so it snaps cleanly and never rolls inside the gliding caret.
    // Wait until a cross-line smooth caret glide lands so the target letter never disappears against the background.
    if show_caret
        && s.block_glyph_ready_at.is_none()
        && let Some((ch_glyph, bx, by, typed_len)) = block_char
    {
        line_stack = line_stack.child(
            el().key(format!("caret-glyph-{active_line}-{cur_idx}-{typed_len}"))
                .motion_intent(MotionIntent::TYPING)
                .absolute(bx, by)
                .transition(Transition::none())
                .frame_motion(Anim::INSTANT)
                .child(
                    text(ch_glyph.to_string())
                        .font(mono_style)
                        .color(theme.accent_fg)
                        .nowrap(),
                ),
        );
    }

    // Use non-inherited offset_motion so child lines, glyphs, and caret never inherit scroll timing.
    let scroll_anim: Anim = if s.engine.state == EngineState::Running {
        SCROLL_SPRING.into()
    } else {
        Anim::INSTANT
    };
    let scrolled = line_stack
        .absolute(0.0, CANVAS_PAD_Y)
        .offset(0.0, -scroll_y)
        .offset_motion(scroll_anim)
        .frame_motion(Anim::INSTANT);

    let mut viewport = el()
        .key("typing-canvas")
        .w(arena_w)
        .h(box_h)
        .clip_rounded(0.0)
        .child(scrolled);

    if !s.config.transparent_bg {
        if top_vis > 0 {
            viewport = viewport.child(
                el().key("canvas-fade-top")
                    .pin(Some(0.0), Some(0.0), Some(0.0), None)
                    .h(6.0)
                    .gradient(theme.bg, theme.bg.alpha(0.0)),
            );
        }
        if cache.lines.len() > bot_vis + 1 {
            viewport = viewport.child(
                el().key("canvas-fade-bottom")
                    .pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(6.0)
                    .gradient(theme.bg.alpha(0.0), theme.bg),
            );
        }
    }
    viewport
}

fn format_result_time(secs: i32) -> String {
    if secs > 60 {
        format!("{}:{:02}", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    }
}

fn results_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let font = s.active_family;
    let content_w = (win_w - 96.0).clamp(620.0, 1020.0);
    let hero_w = 152.0;
    let col_gap = 24.0;
    let chart_w = (content_w - hero_w - col_gap).max(420.0);

    let net_wpm = s.engine.net_wpm().round() as i32;
    let raw_wpm = s.engine.raw_wpm().round() as i32;
    let acc = s.engine.accuracy().round() as i32;
    let con = s.engine.consistency().round() as i32;
    let elapsed = s.engine.elapsed_seconds().round() as i32;
    let chars = s.engine.character_breakdown();
    let err_words = s.engine.error_words();

    let lang_label = if s.engine.language == "english_200" {
        "english".to_owned()
    } else {
        format_language_label(s.engine.language)
    };
    let mode_line = if s.engine.is_practice {
        "practice".to_owned()
    } else if s.engine.mode == TestMode::Words {
        format!("words {}", s.engine.mode_limit)
    } else {
        format!("time {}", s.engine.mode_limit)
    };

    let mut type_box = col()
        .gap(2.0)
        .items_start()
        .child(
            text("test type")
                .font(fonts::style(font, 12.5, 400.0))
                .color(theme.text_subtle),
        )
        .child(
            text(mode_line)
                .font(fonts::style(font, 15.0, 500.0).lh(20.0))
                .color(theme.accent),
        )
        .child(
            text(lang_label)
                .font(fonts::style(font, 15.0, 500.0).lh(20.0))
                .color(theme.accent),
        );
    if s.engine.punctuation_enabled {
        type_box = type_box.child(
            text("punctuation")
                .font(fonts::style(font, 15.0, 500.0).lh(20.0))
                .color(theme.accent),
        );
    }
    if s.engine.numbers_enabled {
        type_box = type_box.child(
            text("numbers")
                .font(fonts::style(font, 15.0, 500.0).lh(20.0))
                .color(theme.accent),
        );
    }

    let chars_str = format!(
        "{}/{}/{}/{}",
        chars.correct, chars.incorrect, chars.extra, chars.missed
    );
    let val_style = fonts::style(font, 30.0, 600.0)
        .lh(34.0)
        .features("'tnum' 1");

    // Monkeytype secondary stats row: no divider, all primary values in theme accent, left-aligned.
    let secondary_row = row()
        .key("results-secondary")
        .w_full()
        .gap(24.0)
        .items_start()
        .justify_between()
        .child(type_box)
        .child(mt_stat_col(
            "raw",
            &raw_wpm.to_string(),
            val_style,
            font,
            theme,
        ))
        .child(mt_stat_col(
            "characters",
            &chars_str,
            val_style,
            font,
            theme,
        ))
        .child(mt_stat_col(
            "consistency",
            &format!("{con}%"),
            val_style,
            font,
            theme,
        ))
        .child(mt_stat_col(
            "time",
            &format_result_time(elapsed),
            val_style,
            font,
            theme,
        ));

    let has_errors = !err_words.is_empty();
    let practice_tip = if has_errors {
        "practice missed words  ·  p"
    } else {
        "no missed words"
    };
    let actions = col()
        .key("results-actions")
        .gap(6.0)
        .items_center()
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    result_icon_btn(
                        "btn-next",
                        &icons::CHEVRON_RIGHT,
                        19.0,
                        "next test  ·  esc",
                        false,
                        theme,
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.restart_test(tx)),
                )
                .child(
                    result_icon_btn(
                        "btn-repeat",
                        &icons::ROTATE_CW,
                        17.0,
                        "repeat test  ·  enter",
                        false,
                        theme,
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.repeat_test(tx)),
                )
                .child(
                    result_icon_btn(
                        "btn-practice",
                        &icons::ALERT_TRIANGLE,
                        17.0,
                        practice_tip,
                        !has_errors,
                        theme,
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| {
                        if !s.engine.error_words().is_empty() {
                            s.practice_errors(tx);
                        }
                    }),
                )
                .child(
                    result_icon_btn(
                        "btn-stats",
                        &icons::CHART,
                        17.0,
                        "stats  ·  s",
                        false,
                        theme,
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.show_stats(tx)),
                ),
        )
        .child(
            el().h(16.0).center().child(
                text(s.result_action_hover.unwrap_or(""))
                    .font(fonts::style(font, 11.5, 400.0))
                    .color(theme.text_subtle.alpha(0.78))
                    .nowrap(),
            ),
        );

    let footer = app_footer("results-footer", win_w, true, font, theme);

    let pb_ref = if s.engine.is_practice {
        0.0
    } else {
        s.last_result_pb_ref
    };

    let mut wpm_header = row().gap(8.0).items_center().child(
        text("wpm")
            .font(fonts::style(font, 17.0, 500.0))
            .color(theme.text_subtle),
    );
    if s.last_result_is_pb {
        wpm_header = wpm_header.child(
            el().key("results-pb-crown")
                .size(22.0, 22.0)
                .radius(4.0)
                .fill(theme.accent)
                .center()
                .animated_changes()
                .transition(
                    Transition::scale(0.85)
                        .allow_small_scale()
                        .springs(PB_CROWN_SPRINGS),
                )
                .child(icon(&icons::CROWN, 12.0).color(theme.accent_fg)),
        );
    }

    let page_content = col().w(content_w).gap(24.0).items_center();
    col()
        .key("results-page")
        .w_full()
        .items_center()
        .pt(12.0)
        .transition(Transition::none())
        .frame_motion(Anim::INSTANT)
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(spacer())
        .child(
            page_content
                .child(
                    row()
                        .w_full()
                        .gap(col_gap)
                        .items_center()
                        .child(
                            col()
                                .key("results-hero")
                                .w(hero_w)
                                .gap(12.0)
                                .items_start()
                                .child(
                                    col().gap(2.0).child(wpm_header).child(
                                        text(net_wpm.to_string())
                                            .font(
                                                fonts::style(font, 64.0, 700.0)
                                                    .lh(66.0)
                                                    .features("'tnum' 1"),
                                            )
                                            .color(theme.accent),
                                    ),
                                )
                                .child(
                                    col()
                                        .gap(2.0)
                                        .child(
                                            text("acc")
                                                .font(fonts::style(font, 17.0, 500.0))
                                                .color(theme.text_subtle),
                                        )
                                        .child(
                                            text(format!("{acc}%"))
                                                .font(
                                                    fonts::style(font, 64.0, 700.0)
                                                        .lh(66.0)
                                                        .features("'tnum' 1"),
                                                )
                                                .color(theme.accent),
                                        ),
                                ),
                        )
                        .child(
                            result_chart_view(
                                s.engine.timeline(),
                                pb_ref,
                                s.chart_hover,
                                chart_w,
                                font,
                                theme,
                            )
                            .key("results-chart"),
                        ),
                )
                .child(secondary_row)
                .child(actions),
        )
        .child(spacer())
        .child(footer)
}

fn stats_page(s: &AppState, win_w: f32, theme: &Theme) -> El {
    let font = s.active_family;
    let content_w = (win_w - 64.0).clamp(620.0, 960.0);
    let snap = &s.stats_snapshot;
    let ov = snap.overview;

    let total_secs = ov.total_time_secs as i32;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    let time_str = if hours > 0 {
        format!("{hours}h {mins}m")
    } else if mins > 0 {
        format!("{mins}m {secs}s")
    } else {
        format!("{secs}s")
    };
    let words_str = if ov.total_words_typed >= 1000 {
        format!("{:.1}k", ov.total_words_typed as f64 / 1000.0)
    } else {
        ov.total_words_typed.to_string()
    };
    let streak_str = format!(
        "{} {}",
        ov.current_streak_days,
        if ov.current_streak_days == 1 {
            "day"
        } else {
            "days"
        }
    );
    let streak_sub = format!("best {}", ov.best_streak_days);

    let nav_bar = row()
        .key("stats-nav")
        .w(content_w)
        .pb(12.0)
        .items_center()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
        .child(
            tactile(
                row()
                    .key("stats-back")
                    .h(30.0)
                    .px(10.0)
                    .gap(6.0)
                    .radius(6.0)
                    .items_center()
                    .fill(theme.surface.alpha(0.7))
                    .border(1.0, theme.border)
                    .hover(theme.sub_surface)
                    .hover_group()
                    .cursor(Cursor::Pointer)
                    .child(
                        icon(&icons::ARROW_LEFT, 13.0)
                            .color(theme.text_subtle)
                            .group_color(theme.text),
                    )
                    .child(
                        text("back (esc)")
                            .font(fonts::style(font, 12.0, 500.0))
                            .color(theme.text_subtle)
                            .group_color(theme.text)
                            .nowrap(),
                    ),
            )
            .on_press(|s: &mut AppState, tx: &mut Tx| s.close_stats(tx)),
        )
        .child(
            text("stats")
                .font(fonts::style(font, 16.0, 700.0))
                .color(theme.text),
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    tactile(
                        row()
                            .key("stats-export")
                            .h(30.0)
                            .px(12.0)
                            .radius(6.0)
                            .items_center()
                            .fill(theme.surface.alpha(0.7))
                            .border(1.0, theme.border)
                            .hover(theme.sub_surface)
                            .cursor(Cursor::Pointer)
                            .child(
                                text("export csv")
                                    .font(fonts::style(font, 12.0, 500.0))
                                    .color(theme.text)
                                    .nowrap(),
                            ),
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.export_csv(tx)),
                )
                .child(
                    tactile(
                        row()
                            .key("stats-clear")
                            .h(30.0)
                            .px(12.0)
                            .radius(6.0)
                            .items_center()
                            .fill(if s.clear_confirming {
                                theme.error.alpha(0.22)
                            } else {
                                theme.error.alpha(0.10)
                            })
                            .border(
                                1.0,
                                if s.clear_confirming {
                                    theme.error.alpha(0.6)
                                } else {
                                    theme.error.alpha(0.32)
                                },
                            )
                            .hover(theme.error.alpha(0.22))
                            .cursor(Cursor::Pointer)
                            .child(
                                text(if s.clear_confirming {
                                    "confirm clear?"
                                } else {
                                    "clear"
                                })
                                .font(fonts::style(font, 12.0, 500.0))
                                .color(theme.error)
                                .nowrap(),
                            ),
                    )
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.click_clear_history(tx)),
                ),
        );

    // Single flat borderless overview strip — one focal accent (best wpm), zero card soup.
    let v_sep = || el().w(1.0).h(36.0).fill(Color::WHITE.alpha(0.06));
    let vitals = row()
        .w_full()
        .px(20.0)
        .py(18.0)
        .radius(10.0)
        .fill(theme.surface.alpha(0.32))
        .items_center()
        .child(vital_col(
            "best wpm",
            &(ov.best_wpm.round() as i32).to_string(),
            None,
            theme.accent,
            font,
            theme,
        ))
        .child(v_sep())
        .child(vital_col(
            "tests",
            &ov.total_tests.to_string(),
            None,
            theme.text,
            font,
            theme,
        ))
        .child(v_sep())
        .child(vital_col(
            "time typing",
            &time_str,
            None,
            theme.text,
            font,
            theme,
        ))
        .child(v_sep())
        .child(vital_col(
            "words typed",
            &words_str,
            None,
            theme.text,
            font,
            theme,
        ))
        .child(v_sep())
        .child(vital_col(
            "streak",
            &streak_str,
            Some(&streak_sub),
            theme.text,
            font,
            theme,
        ));

    // Monkeytype-style 2-group personal bests (words | time).
    let peak_pb = snap
        .personal_bests
        .iter()
        .map(|p| p.wpm)
        .fold(0.0_f64, f64::max);
    let words_pbs: Vec<_> = snap
        .personal_bests
        .iter()
        .filter(|p| p.mode == "words")
        .collect();
    let time_pbs: Vec<_> = snap
        .personal_bests
        .iter()
        .filter(|p| p.mode == "time")
        .collect();
    let pb_group = |title: &str, items: Vec<&crate::stats::PersonalBestItem>| {
        let mut r = row().w_full().gap(8.0);
        for pb in items {
            let lbl = if pb.mode == "words" {
                format!("{}", pb.mode_limit)
            } else {
                format!("{}s", pb.mode_limit)
            };
            let has_pb = pb.wpm > 0.0;
            let is_top = has_pb && (pb.wpm - peak_pb).abs() < 0.01;
            let val = if has_pb {
                (pb.wpm.round() as i32).to_string()
            } else {
                "—".to_owned()
            };
            let acc_str = if has_pb {
                format!("{:.0}%", pb.accuracy)
            } else {
                " ".to_owned()
            };
            r = r.child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .items_center()
                    .gap(2.0)
                    .child(
                        text(lbl)
                            .font(fonts::style(font, 11.0, 500.0).features("'tnum' 1"))
                            .color(theme.text_subtle),
                    )
                    .child(
                        text(val)
                            .font(
                                fonts::style(font, 26.0, 800.0)
                                    .lh(30.0)
                                    .features("'tnum' 1"),
                            )
                            .color(if is_top {
                                theme.accent
                            } else if has_pb {
                                theme.text
                            } else {
                                theme.text_muted.alpha(0.5)
                            }),
                    )
                    .child(
                        text(acc_str)
                            .font(fonts::style(font, 11.0, 400.0).features("'tnum' 1"))
                            .color(theme.text_subtle.alpha(0.75)),
                    ),
            );
        }
        col()
            .grow(1.0)
            .min_w(0.0)
            .px(18.0)
            .py(14.0)
            .gap(10.0)
            .radius(10.0)
            .fill(theme.surface.alpha(0.32))
            .child(
                text(title.to_owned())
                    .font(fonts::style(font, 11.5, 600.0))
                    .color(theme.text_subtle.alpha(0.8)),
            )
            .child(r)
    };
    let mut pb_scope_parts = vec![s.config.language.replace('_', " ")];
    if s.config.punctuation {
        pb_scope_parts.push("punc".to_owned());
    }
    if s.config.numbers {
        pb_scope_parts.push("num".to_owned());
    }
    let pb_scope_label = pb_scope_parts.join(" · ");
    let pb_section = col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text("personal bests")
                        .font(fonts::style(font, 11.5, 600.0))
                        .color(theme.text_subtle),
                )
                .child(
                    text(pb_scope_label)
                        .font(fonts::style(font, 11.0, 500.0))
                        .color(theme.text_muted),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(12.0)
                .child(pb_group("words", words_pbs))
                .child(pb_group("time", time_pbs)),
        );

    let mom = snap.momentum;
    let mom_rows: Vec<(&str, String, String, String, Option<bool>)> = if mom.total_completed > 0 {
        vec![
            (
                "wpm",
                format!("{}", mom.best_wpm.round() as i32),
                format!("{:.1}", mom.avg_wpm),
                format!("{:.1}", mom.recent_wpm),
                Some(mom.recent_wpm >= mom.avg_wpm),
            ),
            (
                "raw",
                format!("{}", mom.best_raw.round() as i32),
                format!("{:.1}", mom.avg_raw),
                format!("{:.1}", mom.recent_raw),
                Some(mom.recent_raw >= mom.avg_raw),
            ),
            (
                "accuracy",
                format!("{:.1}%", mom.best_acc),
                format!("{:.1}%", mom.avg_acc),
                format!("{:.1}%", mom.recent_acc),
                Some(mom.recent_acc >= mom.avg_acc),
            ),
            (
                "consistency",
                format!("{:.0}%", mom.best_con),
                format!("{:.0}%", mom.avg_con),
                format!("{:.0}%", mom.recent_con),
                Some(mom.recent_con >= mom.avg_con),
            ),
        ]
    } else {
        vec![
            ("wpm", "—".into(), "—".into(), "—".into(), None),
            ("raw", "—".into(), "—".into(), "—".into(), None),
            ("accuracy", "—".into(), "—".into(), "—".into(), None),
            ("consistency", "—".into(), "—".into(), "—".into(), None),
        ]
    };

    let mut mom_box = col()
        .w_full()
        .gap(0.0)
        .child(
            row()
                .w_full()
                .pb(8.0)
                .items_center()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
                .child(
                    text("momentum")
                        .font(fonts::style(font, 13.0, 600.0))
                        .color(theme.text_subtle),
                )
                .child(
                    text("peak vs lifetime vs last 10")
                        .font(fonts::style(font, 11.0, 400.0))
                        .color(theme.text_subtle.alpha(0.65)),
                ),
        )
        .child(
            row()
                .w_full()
                .py(8.0)
                .gap(16.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.05))
                .child(
                    el().grow(1.0).child(
                        text("metric")
                            .font(fonts::style(font, 11.0, 500.0))
                            .color(theme.text_subtle.alpha(0.75)),
                    ),
                )
                .child(
                    el().w(120.0).justify_end().child(
                        text("peak")
                            .font(fonts::style(font, 11.0, 500.0))
                            .color(theme.text_subtle.alpha(0.75)),
                    ),
                )
                .child(
                    el().w(120.0).justify_end().child(
                        text("lifetime")
                            .font(fonts::style(font, 11.0, 500.0))
                            .color(theme.text_subtle.alpha(0.75)),
                    ),
                )
                .child(
                    el().w(130.0).justify_end().child(
                        text("last 10")
                            .font(fonts::style(font, 11.0, 500.0))
                            .color(theme.text_subtle.alpha(0.75)),
                    ),
                ),
        );
    for (idx, (lbl, best, avg, rec, up)) in mom_rows.iter().enumerate() {
        let mut r = row().w_full().py(9.0).gap(16.0).items_center();
        if idx + 1 < mom_rows.len() {
            r = r.border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.04));
        }
        let rec_cell = match up {
            Some(true) => row()
                .gap(5.0)
                .items_center()
                .child(
                    text(rec.clone())
                        .font(fonts::style(font, 14.0, 700.0).features("'tnum' 1"))
                        .color(theme.text),
                )
                .child(
                    text("↑")
                        .font(fonts::style(font, 12.0, 700.0))
                        .color(theme.accent),
                ),
            Some(false) => row()
                .gap(5.0)
                .items_center()
                .child(
                    text(rec.clone())
                        .font(fonts::style(font, 14.0, 700.0).features("'tnum' 1"))
                        .color(theme.text),
                )
                .child(
                    text("↓")
                        .font(fonts::style(font, 12.0, 700.0))
                        .color(theme.error),
                ),
            None => row().child(
                text(rec.clone())
                    .font(fonts::style(font, 14.0, 500.0))
                    .color(theme.text_subtle),
            ),
        };
        mom_box = mom_box.child(
            r.child(
                el().grow(1.0).child(
                    text(*lbl)
                        .font(fonts::style(font, 13.0, 500.0))
                        .color(theme.text),
                ),
            )
            .child(
                el().w(120.0).justify_end().child(
                    text(best.clone())
                        .font(fonts::style(font, 14.0, 700.0).features("'tnum' 1"))
                        .color(theme.accent),
                ),
            )
            .child(
                el().w(120.0).justify_end().child(
                    text(avg.clone())
                        .font(fonts::style(font, 13.5, 400.0).features("'tnum' 1"))
                        .color(theme.text_subtle),
                ),
            )
            .child(el().w(130.0).justify_end().child(rec_cell)),
        );
    }

    let mut filter_pills = row().gap(4.0).items_center();
    for mode in ["all", "words", "time"] {
        let active = s.history_filter == mode;
        let m = mode;
        filter_pills = filter_pills.child(
            tactile(
                row()
                    .key(format!("hist-filter-{mode}"))
                    .h(26.0)
                    .px(10.0)
                    .radius(5.0)
                    .items_center()
                    .fill(if active {
                        theme.accent
                    } else {
                        theme.surface.alpha(0.7)
                    })
                    .border(1.0, if active { theme.accent } else { theme.border })
                    .hover(if active {
                        theme.accent
                    } else {
                        theme.sub_surface
                    })
                    .cursor(Cursor::Pointer)
                    .child(
                        text(mode)
                            .font(fonts::style(font, 11.5, if active { 700.0 } else { 500.0 }))
                            .color(if active {
                                theme.accent_fg
                            } else {
                                theme.text_subtle
                            }),
                    ),
            )
            .on_press(move |s: &mut AppState, tx: &mut Tx| s.set_history_filter(m, tx)),
        );
    }

    let mut hist_section = col()
        .key("hist-section")
        .w_full()
        .gap(0.0)
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(
            row()
                .w_full()
                .pb(10.0)
                .justify_between()
                .items_center()
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.06))
                .child(
                    row()
                        .gap(10.0)
                        .items_center()
                        .child(
                            text("history")
                                .font(fonts::style(font, 13.0, 600.0))
                                .color(theme.text_subtle),
                        )
                        .child(
                            text(format!("{}", snap.total_filtered))
                                .font(fonts::style(font, 11.5, 400.0).features("'tnum' 1"))
                                .color(theme.text_subtle.alpha(0.6)),
                        ),
                )
                .child(filter_pills),
        )
        .child(
            row()
                .w_full()
                .px(10.0)
                .py(8.0)
                .gap(12.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.05))
                .child(hist_hdr("date", 148.0, false, font, theme))
                .child(hist_hdr("mode", 104.0, false, font, theme))
                .child(hist_hdr("wpm", 68.0, true, font, theme))
                .child(hist_hdr("raw", 64.0, true, font, theme))
                .child(hist_hdr("acc", 68.0, true, font, theme))
                .child(hist_hdr("con", 68.0, true, font, theme))
                .child(hist_hdr("chars", 150.0, true, font, theme)),
        );

    if snap.history.is_empty() {
        hist_section = hist_section.child(
            el().w_full().py(28.0).center().child(
                text("no tests recorded yet")
                    .font(fonts::style(font, 13.0, 500.0))
                    .color(theme.text_subtle),
            ),
        );
    } else {
        for (idx, item) in snap.history.iter().enumerate() {
            let mode_str = if item.mode == "words" {
                format!("words {}", item.mode_limit)
            } else {
                format!("time {}s", item.mode_limit)
            };
            let chars_str = format!(
                "{}/{}/{}/{}",
                item.correct_chars, item.incorrect_chars, item.extra_chars, item.missed_chars
            );
            let mut c_spans = Vec::with_capacity(7);
            let mut pos = 0usize;
            for (seg, col) in [
                (item.correct_chars.to_string(), theme.text),
                ("/".to_owned(), theme.text_muted),
                (item.incorrect_chars.to_string(), theme.error),
                ("/".to_owned(), theme.text_muted),
                (item.extra_chars.to_string(), theme.overflow),
                ("/".to_owned(), theme.text_muted),
                (item.missed_chars.to_string(), theme.text_subtle),
            ] {
                let len = seg.len();
                c_spans.push(Span::new(pos, pos + len).color(col));
                pos += len;
            }
            let mut hr = row()
                .key(format!("hist-row-{idx}"))
                .w_full()
                .px(10.0)
                .py(9.0)
                .gap(12.0)
                .radius(5.0)
                .items_center()
                .hover(Color::WHITE.alpha(0.035));
            if idx + 1 < snap.history.len() {
                hr = hr.border_sides([0.0, 0.0, 1.0, 0.0], Color::WHITE.alpha(0.035));
            }
            hist_section = hist_section.child(
                hr.child(hist_cell(
                    &format_local_short(item.timestamp),
                    148.0,
                    theme.text_subtle,
                    400.0,
                    false,
                    font,
                ))
                .child(hist_cell(&mode_str, 104.0, theme.text, 500.0, false, font))
                .child(hist_cell(
                    &(item.wpm.round() as i32).to_string(),
                    68.0,
                    theme.accent,
                    700.0,
                    true,
                    font,
                ))
                .child(hist_cell(
                    &(item.raw_wpm.round() as i32).to_string(),
                    64.0,
                    theme.text_subtle,
                    400.0,
                    true,
                    font,
                ))
                .child(hist_cell(
                    &format!("{:.0}%", item.accuracy),
                    68.0,
                    theme.text,
                    500.0,
                    true,
                    font,
                ))
                .child(hist_cell(
                    &format!("{:.0}%", item.consistency),
                    68.0,
                    theme.text_subtle,
                    400.0,
                    true,
                    font,
                ))
                .child(
                    el().w(150.0).grow(1.0).justify_end().child(
                        rich(chars_str, c_spans)
                            .font(fonts::style(font, 12.5, 500.0).features("'tnum' 1"))
                            .nowrap(),
                    ),
                ),
            );
        }
        if snap.total_filtered > s.history_limit as i32 {
            let label = format!(
                "load more ({} of {})",
                snap.history.len(),
                snap.total_filtered
            );
            hist_section = hist_section.child(
                el().key("stats-load-more-wrap")
                    .w_full()
                    .pt(12.0)
                    .center()
                    .child(
                        tactile(
                            row()
                                .key("stats-load-more")
                                .h(32.0)
                                .px(16.0)
                                .radius(6.0)
                                .items_center()
                                .fill(theme.surface.alpha(0.7))
                                .border(1.0, theme.border)
                                .hover(theme.sub_surface)
                                .cursor(Cursor::Pointer)
                                .child(
                                    text(label)
                                        .font(fonts::style(font, 12.0, 500.0).features("'tnum' 1"))
                                        .color(theme.text),
                                ),
                        )
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.load_more_history(tx)),
                    ),
            );
        }
    }

    let mut page = col()
        .key("stats-page")
        .w_full()
        .h_full()
        .items_center()
        .pt(TITLEBAR_HEIGHT)
        .transition(Transition::none())
        .frame_motion(Anim::INSTANT)
        .instant_changes()
        .child_exit(Transition::none())
        .child_exit_motion(Anim::INSTANT)
        .child(nav_bar);

    if let Some(err) = s.stats.last_error().or(s.stats_error.as_deref()) {
        page = page.child(
            el().key("stats-storage-error").pt(8.0).child(
                text(err.to_owned())
                    .font(fonts::style(font, 12.0, 500.0))
                    .color(theme.error),
            ),
        );
    }

    let body = col()
        .w(content_w)
        .py(20.0)
        .pb(48.0)
        .gap(28.0)
        .child(vitals)
        .child(pb_section)
        .child(heatmap_view(
            &snap.activity,
            snap.period_tests,
            s.heatmap_hover,
            content_w,
            font,
            theme,
        ))
        .child(mom_box)
        .child(hist_section);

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

fn vital_col(
    label: &str,
    value: &str,
    sub: Option<&str>,
    color: Color,
    font: Family,
    theme: &Theme,
) -> El {
    let mut c = col()
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(2.0)
        .child(
            text(label.to_owned())
                .font(fonts::style(font, 11.0, 500.0))
                .color(theme.text_subtle),
        )
        .child(
            text(value.to_owned())
                .font(
                    fonts::style(font, 26.0, 800.0)
                        .lh(30.0)
                        .features("'tnum' 1"),
                )
                .color(color),
        );
    if let Some(sub_text) = sub {
        c = c.child(
            text(sub_text.to_owned())
                .font(fonts::style(font, 10.5, 400.0).features("'tnum' 1"))
                .color(theme.text_subtle.alpha(0.7)),
        );
    }
    c
}

fn hist_hdr(label: &str, width: f32, align_end: bool, font: Family, theme: &Theme) -> El {
    let mut cell = el().w(width).grow(1.0);
    if align_end {
        cell = cell.justify_end();
    }
    cell.child(
        text(label.to_owned())
            .font(fonts::style(font, 11.0, 500.0))
            .color(theme.text_subtle.alpha(0.75))
            .nowrap(),
    )
}

fn hist_cell(
    val: &str,
    width: f32,
    color: Color,
    weight: f32,
    align_end: bool,
    font: Family,
) -> El {
    let mut cell = el().w(width).grow(1.0);
    if align_end {
        cell = cell.justify_end();
    }
    cell.child(
        text(val.to_owned())
            .font(fonts::style(font, 12.5, weight).features("'tnum' 1"))
            .color(color)
            .nowrap(),
    )
}

fn mt_stat_col(label: &str, value: &str, style: TextStyle, font: Family, theme: &Theme) -> El {
    col()
        .gap(2.0)
        .items_start()
        .child(
            text(label.to_owned())
                .font(fonts::style(font, 12.5, 400.0))
                .color(theme.text_subtle),
        )
        .child(text(value.to_owned()).font(style).color(theme.accent))
}

fn result_icon_btn(
    key: &'static str,
    ic: &'static Icon,
    size: f32,
    hint: &'static str,
    disabled: bool,
    theme: &Theme,
) -> El {
    let mut btn = el()
        .key(key)
        .w(56.0)
        .h(40.0)
        .radius(6.0)
        .center()
        .role("button")
        .label_static(hint)
        .aria_disabled(disabled)
        .cursor(if disabled {
            Cursor::Default
        } else {
            Cursor::Pointer
        });
    if disabled {
        btn = btn
            .opacity(0.28)
            .child(icon(ic, size).color(theme.text_subtle));
    } else {
        btn = tactile(btn)
            .hover_group_pointer()
            .hover(theme.surface.alpha(0.32))
            .child(
                icon(ic, size)
                    .color(theme.text_subtle)
                    .group_color(theme.text),
            );
    }
    btn.on_hover_change(move |s: &mut AppState, hovering, _tx| {
        if hovering {
            s.result_action_hover = Some(hint);
        } else if s.result_action_hover == Some(hint) {
            s.result_action_hover = None;
        }
    })
}

fn app_footer(key: &'static str, win_w: f32, interactive: bool, font: Family, theme: &Theme) -> El {
    let content_w = (win_w - 96.0).clamp(620.0, 1020.0);
    let footer_w = (win_w - 160.0).max(content_w);
    let theme_label = theme.name.to_lowercase();
    let version_label = format!("v{}", crate::updater::CURRENT_VERSION);

    let mut palette_btn = footer_link(
        "footer-palette",
        &icons::COMMAND,
        "palette",
        interactive,
        font,
        theme,
    );
    let mut stats_btn = footer_link(
        "footer-stats",
        &icons::CHART,
        "stats",
        interactive,
        font,
        theme,
    );
    let mut settings_btn = footer_link(
        "footer-settings",
        &icons::SETTINGS,
        "settings",
        interactive,
        font,
        theme,
    );
    let mut shortcuts_btn = footer_link(
        "footer-shortcuts",
        &icons::KEYBOARD,
        "shortcuts",
        interactive,
        font,
        theme,
    );
    let mut theme_btn = footer_link(
        "footer-theme",
        &icons::PALETTE,
        &theme_label,
        interactive,
        font,
        theme,
    );
    let mut version_btn = footer_link(
        "footer-version",
        &icons::GIT_BRANCH,
        &version_label,
        interactive,
        font,
        theme,
    );

    if interactive {
        palette_btn = palette_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.open_palette(tx));
        stats_btn = stats_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.show_stats(tx));
        settings_btn = settings_btn.on_press(|s: &mut AppState, tx: &mut Tx| s.show_settings(tx));
        shortcuts_btn = shortcuts_btn.on_press(|s: &mut AppState, tx: &mut Tx| {
            s.show_settings(tx);
            s.set_settings_category("shortcuts", tx);
        });
        theme_btn = theme_btn.on_press(|s: &mut AppState, _tx: &mut Tx| s.next_theme());
        version_btn = version_btn.on_press(|s: &mut AppState, tx: &mut Tx| {
            s.show_settings(tx);
            s.set_settings_category("about", tx);
        });
    }

    row()
        .key(key)
        .w(footer_w)
        .items_center()
        .justify_between()
        .frame_motion(Anim::INSTANT)
        .opacity(if interactive { 1.0 } else { 0.0 })
        .opacity_motion(Curve::tween(
            if interactive {
                FOCUS_FADE_IN_SECS
            } else {
                FOCUS_FADE_OUT_SECS
            },
            EASE_OUT,
        ))
        .child(
            row()
                .gap(12.0)
                .items_center()
                .frame_motion(Anim::INSTANT)
                .child(palette_btn)
                .child(stats_btn)
                .child(settings_btn)
                .child(shortcuts_btn),
        )
        .child(
            row()
                .gap(12.0)
                .items_center()
                .frame_motion(Anim::INSTANT)
                .child(theme_btn)
                .child(version_btn),
        )
}

fn footer_link(
    key: &'static str,
    ic: &'static Icon,
    label: &str,
    interactive: bool,
    font: Family,
    theme: &Theme,
) -> El {
    let mut ic_el = icon(ic, 13.0).color(theme.text_subtle);
    let mut lbl = text(label.to_owned())
        .font(fonts::style(font, 12.0, 500.0))
        .color(theme.text_subtle)
        .nowrap();
    let mut r = row()
        .key(key)
        .px(6.0)
        .py(4.0)
        .gap(6.0)
        .radius(4.0)
        .items_center()
        .cursor(if interactive {
            Cursor::Pointer
        } else {
            Cursor::Default
        });
    if interactive {
        r = r.hover_group_pointer();
        ic_el = ic_el.group_color(theme.text);
        lbl = lbl.group_color(theme.text);
    }
    r.child(ic_el).child(lbl)
}

fn key_hint(key: &str, desc: &str, font: Family, theme: &Theme) -> El {
    row()
        .gap(7.0)
        .items_center()
        .child(
            el().px(5.0)
                .py(2.0)
                .radius(3.0)
                .fill(theme.text_subtle)
                .child(
                    text(key.to_owned())
                        .font(fonts::style(font, 10.0, 600.0).lh(11.0))
                        .color(theme.subtle_fg)
                        .nowrap(),
                ),
        )
        .child(
            text(format!("- {desc}"))
                .font(fonts::style(font, 11.5, 400.0))
                .color(theme.text_subtle)
                .nowrap(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_cache_should_wrap_line_when_extra_letters_overflow() {
        let mut engine = Engine::with_seed("english_200", 42);
        engine.reset(TestMode::Words, 15);
        let font_size = 24u32;
        let ratio = 0.60_f32;
        let container_w = 520.0_f32;
        let char_w = font_size as f32 * ratio;
        let avail = (container_w - 8.0 - char_w * 2.5).max(char_w * 4.0);

        for align in [TextAlign::Left, TextAlign::Justify] {
            let mut cache = LayoutCache::default();
            cache.ensure(&engine, font_size, container_w, align, ratio);
            let before_end = cache.lines[0].end_word;
            assert!(before_end >= 1);

            for _ in 0..(engine.words[0].text_char_count() + 10) {
                engine.handle_key('x');
            }
            cache.ensure(&engine, font_size, container_w, align, ratio);
            assert!(
                cache.lines[0].end_word < before_end,
                "{align:?}: trailing word should wrap to next line when extra chars overflow"
            );
            assert!(
                cache.lines[0].width <= avail + 0.5,
                "{align:?}: line width {} should stay within avail {}",
                cache.lines[0].width,
                avail
            );

            engine.handle_backspace(true);
            cache.ensure(&engine, font_size, container_w, align, ratio);
            assert_eq!(cache.lines[0].end_word, before_end);
        }
    }

    #[test]
    fn active_pill_should_show_toast_on_all_pages_including_active_typing() {
        let toast = crate::ToastState::error("Disk full".to_owned());
        for (page, engine_state) in [
            (Page::Typing, EngineState::Idle),
            (Page::Typing, EngineState::Running),
            (Page::Results, EngineState::Completed),
            (Page::Stats, EngineState::Idle),
            (Page::Settings, EngineState::Idle),
        ] {
            assert_eq!(
                select_bottom_pill(PillInput {
                    page,
                    engine_state,
                    palette_open: false,
                    changelog_open: false,
                    on_about: false,
                    toast: Some(&toast),
                    update_status: &crate::updater::UpdateStatus::Idle,
                    update_check_active: false,
                    update_feedback_visible: false,
                    update_dismissed: false,
                }),
                BottomPill::Toast(&toast),
                "expected toast pill on {page:?} / {engine_state:?}"
            );
        }
    }

    #[test]
    fn toast_color_should_follow_explicit_kind_not_message_prefix() {
        let theme = crate::theme::find_theme("midnight");
        let deceptive_info = crate::ToastState::info("Failed to worry".to_owned());
        let arbitrary_err = crate::ToastState::error("Disk full".to_owned());
        assert_ne!(toast_text_color(deceptive_info.kind, theme), theme.error);
        assert_eq!(toast_text_color(arbitrary_err.kind, theme), theme.error);
    }

    #[test]
    fn expire_toast_should_clear_only_when_deadline_is_reached() {
        let mut toast = Some(crate::ToastState::info("History cleared".to_owned()));
        let mut toast_clear_at = Some(10.0);
        assert!(!crate::expire_toast_at(
            &mut toast,
            &mut toast_clear_at,
            9.9
        ));
        assert!(toast.is_some());
        assert_eq!(toast_clear_at, Some(10.0));
        assert!(crate::expire_toast_at(
            &mut toast,
            &mut toast_clear_at,
            10.0
        ));
        assert!(toast.is_none());
        assert!(toast_clear_at.is_none());
    }

    #[test]
    fn active_pill_should_show_update_states_when_no_toast_is_present() {
        let info = crate::updater::ReleaseInfo {
            version: "9.9.9".to_owned(),
            tag: "v9.9.9".to_owned(),
            html_url: "https://example.com".to_owned(),
        };
        let avail = crate::updater::UpdateStatus::Available(info.clone());
        let base = PillInput {
            page: Page::Typing,
            engine_state: EngineState::Idle,
            palette_open: false,
            changelog_open: false,
            on_about: false,
            toast: None,
            update_status: &avail,
            update_check_active: false,
            update_feedback_visible: false,
            update_dismissed: false,
        };
        assert_eq!(select_bottom_pill(base), BottomPill::UpdateAvailable(&info));
        assert_eq!(
            select_bottom_pill(PillInput {
                engine_state: EngineState::Running,
                ..base
            }),
            BottomPill::None
        );
        let checking = crate::updater::UpdateStatus::Checking;
        assert_eq!(
            select_bottom_pill(PillInput {
                page: Page::Settings,
                on_about: true,
                update_status: &checking,
                update_check_active: true,
                ..base
            }),
            BottomPill::None
        );
        assert_eq!(
            select_bottom_pill(PillInput {
                update_status: &checking,
                update_check_active: true,
                ..base
            }),
            BottomPill::UpdateCheck
        );
    }

    #[test]
    fn append_word_spans_should_render_completed_error_overflow_and_active_caret() {
        let theme = crate::theme::find_theme("midnight");
        let ctx = WordRenderCtx {
            cur_idx: 2,
            caret_style: CaretStyle::Block,
            line_y: 40.0,
            char_w: 10.0,
            theme,
        };

        let mut engine = Engine::with_seed("english_200", 1);
        engine.reset(TestMode::Words, 4);
        let w0 = engine.words[0].text.to_string();
        for c in w0.chars() {
            engine.handle_key(c);
        }
        engine.handle_key(' ');
        // Type word 1 with wrong char + extra overflow chars, then advance to word 2.
        let w1 = engine.words[1].text.to_string();
        engine.handle_key('!');
        for c in w1.chars().skip(1) {
            engine.handle_key(c);
        }
        engine.handle_key('z');
        engine.handle_key(' ');
        // Partially type active word 2.
        let w2_first = engine.words[2].text.chars().next().unwrap();
        let w2_second = engine.words[2].text.chars().nth(1).unwrap();
        engine.handle_key(w2_first);

        let mut content = String::new();
        let mut spans = Vec::new();
        let out0 = append_word_spans(&engine.words[0], 0, 0.0, &ctx, &mut content, &mut spans);
        assert_eq!(content, w0);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].color, Some(theme.text));
        assert!(out0.block_char.is_none());
        assert!(out0.caret_x.is_none());

        content.clear();
        spans.clear();
        let _ = append_word_spans(&engine.words[1], 1, 50.0, &ctx, &mut content, &mut spans);
        assert_eq!(content, format!("{w1}z"));
        assert_eq!(spans[0].color, Some(theme.error));
        assert_eq!(spans[0].underline, Some(theme.error));
        assert_eq!(spans.last().unwrap().color, Some(theme.overflow));
        assert_eq!(spans.last().unwrap().underline, Some(theme.error));

        content.clear();
        spans.clear();
        let out2 = append_word_spans(&engine.words[2], 2, 120.0, &ctx, &mut content, &mut spans);
        assert_eq!(out2.caret_x, Some(130.0));
        assert_eq!(out2.block_char, Some((w2_second, 130.0, 40.0, 1)));
    }

    #[test]
    fn layout_cache_matches_should_reuse_identical_metrics_and_invalidate_on_width() {
        let mut engine = Engine::with_seed("english_200", 7);
        engine.reset(TestMode::Words, 12);
        let mut cache = LayoutCache::default();
        let w_normal = typing_arena_width(1200.0, crate::config::TestWidth::Normal);
        cache.ensure(&engine, 30, w_normal, TextAlign::Left, 0.6);
        assert!(cache.matches(&engine, 30, w_normal, TextAlign::Left, 0.6));
        assert!(!cache.matches(&engine, 30, w_normal - 50.0, TextAlign::Left, 0.6));
        assert!(!cache.matches(&engine, 36, w_normal, TextAlign::Left, 0.6));
        assert_eq!(
            typing_arena_width(400.0, crate::config::TestWidth::Wide),
            420.0
        );
    }
}
