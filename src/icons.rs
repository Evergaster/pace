use rune::{Color, El, FillRule, LineCap, Shape, el};

pub fn icon_type(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg(
            "M2.75 7V4c0-.69.56-1.25 1.25-1.25h16c.69 0 1.25.56 1.25 1.25v3a1.25 1.25 0 0 1-2.5 0V5.25h-5.5v13.5H15a1.25 1.25 0 0 1 0 2.5H9a1.25 1.25 0 0 1 0-2.5h1.75V5.25h-5.5V7a1.25 1.25 0 0 1-2.5 0Z",
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_clock(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg_with(
            "M12 .75a11.25 11.25 0 1 1 0 22.5 11.25 11.25 0 1 1 0-22.5Zm0 2.5a8.75 8.75 0 1 0 0 17.5 8.75 8.75 0 1 0 0-17.5Z",
            FillRule::EvenOdd,
            color,
        )
        .fill_svg(
            "M10.75 6a1.25 1.25 0 0 1 2.5 0v5.23l3.309 1.652a1.25 1.25 0 0 1-1.118 2.236l-4-2A1.25 1.25 0 0 1 10.75 12Z",
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_punctuation(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg("M11 5.75a1.25 1.25 0 0 1 2 0v7a1.25 1.25 0 0 1-2 0v-7Z", color)
        .fill_svg("M12 15.25a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3Z", color)
        .fill_svg("M6 9.25c0-1.5 1-2.5 2.5-2.5v2c-.5 0-1 .2-1 .5s.2.5.5.5h.5v2.5H6v-3Z", color)
        .fill_svg("M16 9.25c0-1.5 1-2.5 2.5-2.5v2c-.5 0-1 .2-1 .5s.2.5.5.5h.5v2.5h-2.5v-3Z", color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_numbers(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg(
            "M10 4a1 1 0 0 0-.99.85l-.36 2.15H5a1 1 0 1 0 0 2h3.32l-.67 4H4a1 1 0 1 0 0 2h3.32l-.46 2.76a1 1 0 0 0 .83 1.15 1 1 0 0 0 1.15-.83l.49-2.93h4.02l-.46 2.76a1 1 0 0 0 .83 1.15 1 1 0 0 0 1.15-.83l.49-2.93H19a1 1 0 1 0 0-2h-3.32l.67-4H20a1 1 0 1 0 0-2h-3.32l.46-2.76a1 1 0 0 0-.83-1.15 1 1 0 0 0-1.15.83l-.49 2.93h-4.02l.46-2.76A1 1 0 0 0 10 4Zm-.02 5h4.02l-.67 4H9.31l.67-4Z",
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_globe(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(
            "M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20Z",
            2.1,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20",
            2.0,
            LineCap::Round,
            color,
        )
        .line([2.2, 12.0], [21.8, 12.0], 2.0, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_search(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg_with(
            "M 11 1.75 A 9.25 9.25 0 1 1 11 20.25 A 9.25 9.25 0 1 1 11 1.75 Z M 11 4.25 A 6.75 6.75 0 1 0 11 17.75 A 6.75 6.75 0 1 0 11 4.25 Z",
            FillRule::EvenOdd,
            color,
        )
        .fill_svg(
            "M 17.584 15.816 L 21.884 20.116 A 1.25 1.25 0 0 1 20.116 21.884 L 15.816 17.584 A 1.25 1.25 0 0 1 17.584 15.816 Z",
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_rotate_cw(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg(
            "M22.25 12a10.25 10.25 0 1 1-10.25-10.25c2.92 0 5.66 1.15 7.75 3.23V3a1.25 1.25 0 0 1 2.5 0v5c0 .69-.56 1.25-1.25 1.25h-5a1.25 1.25 0 0 1 0-2.5h1.92A7.75 7.75 0 1 0 19.75 12a1.25 1.25 0 0 1 2.5 0Z",
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_chart(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .rounded_rect([3.0, 13.0, 4.5, 8.0], 1.25, color)
        .rounded_rect([9.75, 7.0, 4.5, 14.0], 1.25, color)
        .rounded_rect([16.5, 3.0, 4.5, 18.0], 1.25, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_settings(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(
            "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z",
            2.0,
            LineCap::Round,
            color,
        )
        .stroke_svg(
            "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z",
            1.75,
            LineCap::Round,
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_arrow_left(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg("M19 12H5m6 6-6-6 6-6", 1.9, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_chevron_down(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg("m6 9 6 6 6-6", 2.0, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_check(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg("m5 12.5 4.5 4.5L19 7.5", 2.4, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_sliders(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .line([4.0, 7.0], [11.0, 7.0], 1.75, LineCap::Round, color)
        .line([15.0, 7.0], [20.0, 7.0], 1.75, LineCap::Round, color)
        .line([4.0, 17.0], [7.0, 17.0], 1.75, LineCap::Round, color)
        .line([11.0, 17.0], [20.0, 17.0], 1.75, LineCap::Round, color)
        .stroke_svg("M13 5a2 2 0 1 0 0 4 2 2 0 0 0 0-4Z", 1.75, LineCap::Round, color)
        .stroke_svg("M9 15a2 2 0 1 0 0 4 2 2 0 0 0 0-4Z", 1.75, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_palette(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(
            "M12 3a9 9 0 1 0 0 18c1.1 0 2-.9 2-2v-.5c0-.5.2-1 .6-1.3.4-.4.9-.5 1.4-.5h1.5a4.5 4.5 0 0 0 4.5-4.5C22 7 17.5 3 12 3Z",
            1.75,
            LineCap::Round,
            color,
        )
        .fill_svg("M8.5 10.5a1.25 1.25 0 1 0 0-2.5 1.25 1.25 0 0 0 0 2.5Z", color)
        .fill_svg("M13 8.5a1.25 1.25 0 1 0 0-2.5 1.25 1.25 0 0 0 0 2.5Z", color)
        .fill_svg("M7.5 15a1.25 1.25 0 1 0 0-2.5 1.25 1.25 0 0 0 0 2.5Z", color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_keyboard(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(
            "M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2Z",
            1.75,
            LineCap::Round,
            color,
        )
        .fill_svg("M6.5 10a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z", color)
        .fill_svg("M10 10a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z", color)
        .fill_svg("M14 10a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z", color)
        .fill_svg("M17.5 10a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z", color)
        .line([7.5, 14.5], [16.5, 14.5], 1.75, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_volume(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg("M11 5 6 9H3v6h3l5 4V5Z", 1.75, LineCap::Round, color)
        .stroke_svg("M15.5 8.5a5 5 0 0 1 0 7", 1.75, LineCap::Round, color)
        .stroke_svg("M18.5 5.5a9 9 0 0 1 0 13", 1.75, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_command(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(
            "M18 3a3 3 0 0 0-3 3v12a3 3 0 0 0 3 3 3 3 0 0 0 3-3 3 3 0 0 0-3-3H6a3 3 0 0 0-3 3 3 3 0 0 0 3 3 3 3 0 0 0 3-3V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 3 3 0 0 0-3-3Z",
            1.75,
            LineCap::Round,
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_info(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg("M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20Z", 1.75, LineCap::Round, color)
        .line([12.0, 16.0], [12.0, 12.0], 1.75, LineCap::Round, color)
        .fill_svg("M12 7.25a1.15 1.15 0 1 0 0 2.3 1.15 1.15 0 0 0 0-2.3Z", color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_chevron_right(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg("m9 18 6-6-6-6", 2.2, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_crown(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg(
            "M3.5 18.5 2 7.5l5.5 4L12 5l4.5 6.5L22 7.5l-1.5 11a1 1 0 0 1-1 .85h-15a1 1 0 0 1-1-.85Z",
            color,
        )
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_alert_triangle(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .stroke_svg(
            "M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0Z",
            2.0,
            LineCap::Round,
            color,
        )
        .line([12.0, 9.0], [12.0, 13.0], 2.0, LineCap::Round, color)
        .fill_svg("M12 16.25a1.15 1.15 0 1 0 0 2.3 1.15 1.15 0 0 0 0-2.3Z", color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}

pub fn icon_git_branch(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .line([6.0, 3.0], [6.0, 15.0], 1.85, LineCap::Round, color)
        .stroke_svg("M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z", 1.85, LineCap::Round, color)
        .stroke_svg("M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z", 1.85, LineCap::Round, color)
        .stroke_svg("M18 9a9 9 0 0 1-9 9", 1.85, LineCap::Round, color)
        .view_box(24.0, 24.0);
    el().size(size, size).shape(shape)
}
