use rune::tok::TextStyle;
use rune::{Anim, Color, El, LineCap, Path, Shape, StrokeStyle, Transition, col, el, row, text};

use crate::engine::TimelineSample;
use crate::theme::Theme;
use crate::AppState;

const LEFT_M: f32 = 48.0;
const RIGHT_M: f32 = 44.0;
const TOP_M: f32 = 22.0;
const BOTTOM_M: f32 = 24.0;
const SIDE_PAD: f32 = 14.0;
const CHART_H: f32 = 264.0;

fn sample_x(sec: usize, min_sec: usize, max_sec: usize, plot_inner_w: f32) -> f32 {
    let progress = if max_sec > min_sec {
        (sec - min_sec) as f32 / (max_sec - min_sec) as f32
    } else {
        0.5
    };
    LEFT_M + SIDE_PAD + progress * plot_inner_w
}

fn spline_path(pts: &[[f32; 2]], min_y: f32, max_y: f32) -> Path {
    let mut path = Path::new();
    if pts.is_empty() {
        return path;
    }
    path = path.move_to(pts[0]);
    if pts.len() == 1 {
        return path.line_to(pts[0]);
    }
    if pts.len() == 2 {
        return path.line_to(pts[1]);
    }
    let tension = 0.22_f32;
    for i in 0..pts.len() - 1 {
        let p0 = if i > 0 { pts[i - 1] } else { pts[i] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 < pts.len() { pts[i + 2] } else { p2 };
        let cp1 = [
            p1[0] + (p2[0] - p0[0]) * tension,
            (p1[1] + (p2[1] - p0[1]) * tension).clamp(min_y, max_y),
        ];
        let cp2 = [
            p2[0] - (p3[0] - p1[0]) * tension,
            (p2[1] - (p3[1] - p1[1]) * tension).clamp(min_y, max_y),
        ];
        path = path.cubic_to(cp1, cp2, p2);
    }
    path
}

fn circle_fill(mut s: Shape, cx: f32, cy: f32, r: f32, color: Color) -> Shape {
    let mut p = Path::new();
    let steps = 16usize;
    for i in 0..steps {
        let a = i as f32 * std::f32::consts::TAU / steps as f32;
        let pt = [cx + a.cos() * r, cy + a.sin() * r];
        p = if i == 0 { p.move_to(pt) } else { p.line_to(pt) };
    }
    p = p.close();
    s = s.fill_path(&p, color);
    s
}

pub fn result_chart_view(
    samples: &[TimelineSample],
    pb_wpm: f64,
    hovered_idx: Option<usize>,
    chart_w: f32,
    theme: &Theme,
) -> El {
    let plot_w = (chart_w - LEFT_M - RIGHT_M).max(120.0);
    let plot_h = (CHART_H - TOP_M - BOTTOM_M).max(120.0);
    let plot_inner_w = (plot_w - 2.0 * SIDE_PAD).max(40.0);

    let mut max_wpm = 40.0_f64;
    let mut min_sec = 1usize;
    let mut max_sec = 1usize;
    let mut max_errors = 4usize;

    if let Some(first) = samples.first() {
        min_sec = first.second;
        max_sec = first.second;
        for s in samples {
            min_sec = min_sec.min(s.second);
            max_sec = max_sec.max(s.second);
            max_wpm = max_wpm.max(s.raw_wpm).max(s.wpm);
            max_errors = max_errors.max(s.errors);
        }
    }
    if pb_wpm > max_wpm {
        max_wpm = pb_wpm;
    }
    max_wpm = (max_wpm / 20.0).ceil() * 20.0;
    if max_wpm < 40.0 {
        max_wpm = 40.0;
    }

    let accent = theme.accent;
    let subtle = theme.text_subtle;
    let err_col = theme.error;

    let mut shape = Shape::new().view_box(chart_w, CHART_H);

    // Outer frame border
    let border_c = subtle.alpha(0.22);
    shape = shape
        .line([LEFT_M, TOP_M], [LEFT_M + plot_w, TOP_M], 1.0, LineCap::Butt, border_c)
        .line([LEFT_M + plot_w, TOP_M], [LEFT_M + plot_w, TOP_M + plot_h], 1.0, LineCap::Butt, border_c)
        .line([LEFT_M + plot_w, TOP_M + plot_h], [LEFT_M, TOP_M + plot_h], 1.0, LineCap::Butt, border_c)
        .line([LEFT_M, TOP_M + plot_h], [LEFT_M, TOP_M], 1.0, LineCap::Butt, border_c);

    // Horizontal gridlines
    let num_grid = 4usize;
    for g in 1..num_grid {
        let y = TOP_M + plot_h - (g as f32 / num_grid as f32) * plot_h;
        shape = shape.line([LEFT_M, y], [LEFT_M + plot_w, y], 1.0, LineCap::Butt, subtle.alpha(0.10));
    }

    // Vertical gridlines
    for sec in min_sec..=max_sec {
        if sec > min_sec && sec < max_sec {
            let x = sample_x(sec, min_sec, max_sec, plot_inner_w);
            shape = shape.line([x, TOP_M], [x, TOP_M + plot_h], 1.0, LineCap::Butt, subtle.alpha(0.07));
        }
    }

    // Dashed PB reference line
    let has_pb = pb_wpm > 0.0;
    let pb_y = TOP_M + plot_h - (pb_wpm / max_wpm) as f32 * plot_h;
    if has_pb {
        let pb_path = Path::new()
            .move_to([LEFT_M, pb_y])
            .line_to([LEFT_M + plot_w, pb_y]);
        let style = StrokeStyle::new().with_dash_array([5.0, 4.0]);
        shape = shape.stroke_path_styled(&pb_path, 1.2, &style, subtle.alpha(0.55));
    }

    if !samples.is_empty() {
        let mut raw_pts = Vec::with_capacity(samples.len());
        let mut net_pts = Vec::with_capacity(samples.len());
        for s in samples {
            let x = sample_x(s.second, min_sec, max_sec, plot_inner_w);
            let yr = (TOP_M + plot_h - (s.raw_wpm / max_wpm) as f32 * plot_h)
                .clamp(TOP_M, TOP_M + plot_h);
            let yn = (TOP_M + plot_h - (s.wpm / max_wpm) as f32 * plot_h)
                .clamp(TOP_M, TOP_M + plot_h);
            raw_pts.push([x, yr]);
            net_pts.push([x, yn]);
        }

        let raw_path = spline_path(&raw_pts, TOP_M, TOP_M + plot_h);
        shape = shape.stroke_path(&raw_path, 1.8, LineCap::Round, subtle.alpha(0.65));
        for pt in &raw_pts {
            shape = circle_fill(shape, pt[0], pt[1], 2.0, subtle.alpha(0.8));
        }

        let net_path = spline_path(&net_pts, TOP_M, TOP_M + plot_h);
        shape = shape.stroke_path(&net_path, 2.6, LineCap::Round, accent);
        for pt in &net_pts {
            shape = circle_fill(shape, pt[0], pt[1], 2.5, accent);
        }

        for s in samples {
            if s.errors > 0 {
                let x = sample_x(s.second, min_sec, max_sec, plot_inner_w);
                let ey = (TOP_M + plot_h - (s.errors as f32 / max_errors as f32) * plot_h)
                    .clamp(TOP_M, TOP_M + plot_h);
                shape = circle_fill(shape, x, ey, 5.5, err_col.alpha(0.25));
                shape = circle_fill(shape, x, ey, 3.2, err_col.alpha(0.95));
            }
        }
    }

    // Hover crosshair & halos (no animation: functional chart scrubbing must feel instant).
    let mut overlay = el()
        .key("chart-overlay")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .instant_changes();

    // Clean horizontal axis titles and compact series legend (readable without tilting).
    overlay = overlay
        .child(
            el().w(LEFT_M - 8.0)
                .justify_end()
                .absolute(0.0, 0.0)
                .child(
                    text("wpm")
                        .font(TextStyle::new(10.0, 600.0).lh(12.0))
                        .color(accent.alpha(0.8))
                        .nowrap(),
                ),
        )
        .child(
            row()
                .gap(12.0)
                .items_center()
                .absolute(LEFT_M + 4.0, 0.0)
                .child(
                    row().gap(5.0).items_center()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(accent))
                        .child(text("net").font(TextStyle::new(10.0, 500.0).lh(12.0)).color(subtle.alpha(0.8)).nowrap()),
                )
                .child(
                    row().gap(5.0).items_center()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(subtle.alpha(0.8)))
                        .child(text("raw").font(TextStyle::new(10.0, 500.0).lh(12.0)).color(subtle.alpha(0.75)).nowrap()),
                )
                .child(
                    row().gap(5.0).items_center()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(err_col.alpha(0.9)))
                        .child(text("errors").font(TextStyle::new(10.0, 500.0).lh(12.0)).color(subtle.alpha(0.75)).nowrap()),
                ),
        )
        .child(
            el().absolute(LEFT_M + plot_w + 8.0, 0.0).child(
                text("err")
                    .font(TextStyle::new(10.0, 600.0).lh(12.0))
                    .color(err_col.alpha(0.8))
                    .nowrap(),
            ),
        );

    if samples.is_empty() {
        overlay = overlay.child(
            el().w(plot_w)
                .h(plot_h)
                .center()
                .absolute(LEFT_M, TOP_M)
                .child(
                    text("not enough data")
                        .font(TextStyle::new(13.0, 500.0))
                        .color(subtle.alpha(0.6)),
                ),
        );
    }

    if let Some(idx) = hovered_idx.filter(|&i| i < samples.len()) {
        let s = samples[idx];
        let hx = sample_x(s.second, min_sec, max_sec, plot_inner_w);
        let hy_net = (TOP_M + plot_h - (s.wpm / max_wpm) as f32 * plot_h)
            .clamp(TOP_M, TOP_M + plot_h);
        let hy_raw = (TOP_M + plot_h - (s.raw_wpm / max_wpm) as f32 * plot_h)
            .clamp(TOP_M, TOP_M + plot_h);
        let ch_path = Path::new().move_to([hx, TOP_M]).line_to([hx, TOP_M + plot_h]);
        let ch_style = StrokeStyle::new().with_dash_array([3.0, 3.0]);
        shape = shape.stroke_path_styled(&ch_path, 1.0, &ch_style, subtle.alpha(0.42));
        shape = circle_fill(shape, hx, hy_net, 6.0, accent.alpha(0.30));
        shape = circle_fill(shape, hx, hy_net, 3.0, accent);
        shape = circle_fill(shape, hx, hy_raw, 5.0, subtle.alpha(0.30));
        shape = circle_fill(shape, hx, hy_raw, 2.5, subtle.alpha(0.9));

        let tip_est_w = 148.0;
        let tip_h = if s.errors > 0 { 60.0 } else { 44.0 };
        let mut tip_x = hx + 12.0;
        if tip_x + tip_est_w > LEFT_M + plot_w {
            tip_x = (hx - tip_est_w - 12.0).max(LEFT_M + 4.0);
        }
        let mut tip_y = hy_net.min(hy_raw) - tip_h - 8.0;
        if tip_y < TOP_M {
            tip_y = TOP_M + 6.0;
        }
        let sec_suffix = if s.second == 1 { "" } else { "s" };

        let mut tip = col()
            .key("chart-tooltip")
            .min_w(128.0)
            .h(tip_h)
            .px(10.0)
            .py(6.0)
            .gap(2.0)
            .radius(6.0)
            .fill(theme.surface.alpha(0.96))
            .border(1.0, theme.border)
            .transition(Transition::none())
            .frame_motion(Anim::INSTANT)
            .absolute(tip_x, tip_y)
            .child(
                text(format!("{} second{sec_suffix}", s.second))
                    .font(TextStyle::new(11.0, 400.0).features("'tnum' 1"))
                    .color(subtle.alpha(0.85))
                    .nowrap(),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(
                        text(format!("{} wpm", s.wpm.round() as i32))
                            .font(TextStyle::new(12.5, 600.0).features("'tnum' 1"))
                            .color(accent)
                            .nowrap(),
                    )
                    .child(
                        text(format!("raw {}", s.raw_wpm.round() as i32))
                            .font(TextStyle::new(11.0, 400.0).features("'tnum' 1"))
                            .color(subtle.alpha(0.9))
                            .nowrap(),
                    ),
            );
        if s.errors > 0 {
            let suffix = if s.errors > 1 { "s" } else { "" };
            tip = tip.child(
                text(format!("{} error{suffix}", s.errors))
                    .font(TextStyle::new(11.0, 500.0).features("'tnum' 1"))
                    .color(err_col)
                    .nowrap(),
            );
        }
        overlay = overlay.child(tip);
    }

    // Y-axis left labels (WPM)
    for g in 0..=num_grid {
        let val = ((max_wpm / num_grid as f64) * g as f64).round() as i32;
        let y = TOP_M + plot_h - (g as f32 / num_grid as f32) * plot_h;
        let ly = if g == 0 { y - 14.0 } else { y - 6.0 };
        overlay = overlay.child(
            el().w(LEFT_M - 8.0)
                .justify_end()
                .absolute(0.0, ly)
                .child(
                    text(val.to_string())
                        .font(TextStyle::new(10.5, 400.0).lh(12.0).features("'tnum' 1"))
                        .color(subtle.alpha(0.75))
                        .nowrap(),
                ),
        );
    }

    // Y-axis right labels (Errors)
    let err_step = if max_errors > 6 { 2 } else { 1 };
    let mut e = 0usize;
    while e <= max_errors {
        let y = TOP_M + plot_h - (e as f32 / max_errors as f32) * plot_h;
        let ly = if e == 0 { y - 14.0 } else { y - 6.0 };
        overlay = overlay.child(
            el().absolute(LEFT_M + plot_w + 8.0, ly).child(
                text(e.to_string())
                    .font(TextStyle::new(10.5, 400.0).lh(12.0).features("'tnum' 1"))
                    .color(err_col.alpha(0.75))
                    .nowrap(),
            ),
        );
        e += err_step;
    }

    // X-axis tick labels
    let total_secs = max_sec.saturating_sub(min_sec);
    let tick_step = if total_secs <= 12 {
        1
    } else if total_secs <= 30 {
        2
    } else {
        5
    };
    for sec in min_sec..=max_sec {
        if (sec - min_sec).is_multiple_of(tick_step) || sec == min_sec || sec == max_sec {
            let x = sample_x(sec, min_sec, max_sec, plot_inner_w);
            overlay = overlay.child(
                el().w(28.0)
                    .justify_center()
                    .absolute(x - 14.0, TOP_M + plot_h + 6.0)
                    .child(
                        text(sec.to_string())
                            .font(TextStyle::new(10.5, 400.0).lh(12.0).features("'tnum' 1"))
                            .color(subtle.alpha(0.75))
                            .nowrap(),
                    ),
            );
        }
    }

    // PB Badge centered accurately over the plot area
    if has_pb {
        let badge_y = (pb_y - 10.0).clamp(TOP_M + 2.0, TOP_M + plot_h - 22.0);
        overlay = overlay.child(
            el().w(plot_w)
                .justify_center()
                .absolute(LEFT_M, badge_y)
                .child(
                    el().h(20.0)
                        .px(8.0)
                        .radius(4.0)
                        .center()
                        .fill(subtle.alpha(0.92))
                        .child(
                            text(format!("PB: {pb_wpm:.1}"))
                                .font(TextStyle::new(10.5, 700.0).features("'tnum' 1"))
                                .color(theme.bg)
                                .nowrap(),
                        ),
                ),
        );
    }

    el().key("result-chart")
        .w(chart_w)
        .h(CHART_H)
        .child(el().w(chart_w).h(CHART_H).shape(shape))
        .child(overlay)
        .on_pointer_move_local(move |s: &mut AppState, ev, _tx| {
            let samples = s.engine.timeline();
            if samples.is_empty() {
                s.chart_hover = None;
                return;
            }
            let pw = (ev.w - LEFT_M - RIGHT_M).max(120.0);
            let piw = (pw - 2.0 * SIDE_PAD).max(40.0);
            if ev.x < LEFT_M - 8.0 || ev.x > LEFT_M + pw + 8.0 {
                s.chart_hover = None;
                return;
            }
            let min_s = samples.iter().map(|p| p.second).min().unwrap_or(1);
            let max_s = samples.iter().map(|p| p.second).max().unwrap_or(1);
            let mut closest = 0usize;
            let mut min_dist = f32::MAX;
            for (i, sample) in samples.iter().enumerate() {
                let sx = sample_x(sample.second, min_s, max_s, piw);
                let d = (ev.x - sx).abs();
                if d < min_dist {
                    min_dist = d;
                    closest = i;
                }
            }
            s.chart_hover = Some(closest);
        })
        .on_hover_change(|s: &mut AppState, hovering, _tx| {
            if !hovering {
                s.chart_hover = None;
            }
        })
}
