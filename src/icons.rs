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

pub fn icon_arrow_right(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg(
            "M5 10.75h10.98l-4.864-4.866a1.25 1.25 0 0 1 1.768-1.768l7 7a1.25 1.25 0 0 1 0 1.768l-7 7a1.25 1.25 0 0 1-1.768-1.768l4.865-4.866H5a1.25 1.25 0 0 1 0-2.5Z",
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

pub fn icon_alert_circle(size: f32, color: Color) -> El {
    let shape = Shape::new()
        .fill_svg_with(
            "M12 .75a11.25 11.25 0 1 1 0 22.5 11.25 11.25 0 1 1 0-22.5Zm0 2.5a8.75 8.75 0 1 0 0 17.5 8.75 8.75 0 1 0 0-17.5Z",
            FillRule::EvenOdd,
            color,
        )
        .fill_svg("M10.75 8a1.25 1.25 0 0 1 2.5 0v4a1.25 1.25 0 0 1-2.5 0Z", color)
        .fill_svg("M12 14.75a1.25 1.25 0 1 1 0 2.5 1.25 1.25 0 0 1 0-2.5Z", color)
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
