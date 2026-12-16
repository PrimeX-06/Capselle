//! Pure window geometry used by the Windows window-operation worker.
//! Coordinates are signed physical screen pixels; rectangles are half-open.

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rect {
    pub left: i64,
    pub top: i64,
    pub right: i64,
    pub bottom: i64,
}

impl Rect {
    pub fn width(self) -> i64 {
        self.right.saturating_sub(self.left).max(0)
    }
    pub fn height(self) -> i64 {
        self.bottom.saturating_sub(self.top).max(0)
    }
    pub fn translated(self, dx: i64, dy: i64) -> Self {
        Self {
            left: self.left.saturating_add(dx),
            right: self.right.saturating_add(dx),
            top: self.top.saturating_add(dy),
            bottom: self.bottom.saturating_add(dy),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TrackSize {
    pub min_width: i64,
    pub min_height: i64,
    pub max_width: Option<i64>,
    pub max_height: Option<i64>,
}

impl Default for TrackSize {
    fn default() -> Self {
        Self {
            min_width: 1,
            min_height: 1,
            max_width: None,
            max_height: None,
        }
    }
}

fn clamp_size(value: i64, min: i64, max: Option<i64>) -> i64 {
    value
        .max(min.max(1))
        .min(max.unwrap_or(i64::MAX).max(min.max(1)))
}

/// Move an actual rectangle by the pointer delta since its last readback.
pub fn move_from(start: Rect, start_pointer: Point, pointer: Point) -> Rect {
    start.translated(
        pointer.x.saturating_sub(start_pointer.x),
        pointer.y.saturating_sub(start_pointer.y),
    )
}

/// Resize by the pointer's movement since the last applied rectangle, preserving
/// the opposite edge (or corner) as the fixed anchor.
pub fn resize_by(
    start: Rect,
    edge: ResizeEdge,
    start_pointer: Point,
    pointer: Point,
    track: TrackSize,
) -> Rect {
    let dx = pointer.x.saturating_sub(start_pointer.x);
    let dy = pointer.y.saturating_sub(start_pointer.y);
    let moves_left = matches!(
        edge,
        ResizeEdge::Left | ResizeEdge::TopLeft | ResizeEdge::BottomLeft
    );
    let moves_top = matches!(
        edge,
        ResizeEdge::Top | ResizeEdge::TopLeft | ResizeEdge::TopRight
    );
    resize_from(
        start,
        edge,
        Point {
            x: if moves_left {
                start.left.saturating_add(dx)
            } else {
                start.right.saturating_add(dx)
            },
            y: if moves_top {
                start.top.saturating_add(dy)
            } else {
                start.bottom.saturating_add(dy)
            },
        },
        track,
    )
}

/// Resize while preserving the opposite edge (or corner) as the fixed anchor.
pub fn resize_from(start: Rect, edge: ResizeEdge, pointer: Point, track: TrackSize) -> Rect {
    let mut r = start;
    let min_w = track.min_width.max(1);
    let min_h = track.min_height.max(1);
    let max_w = track.max_width;
    let max_h = track.max_height;
    if matches!(
        edge,
        ResizeEdge::Left | ResizeEdge::TopLeft | ResizeEdge::BottomLeft
    ) {
        let w = clamp_size(start.right.saturating_sub(pointer.x), min_w, max_w);
        r.left = start.right.saturating_sub(w);
    } else if matches!(
        edge,
        ResizeEdge::Right | ResizeEdge::TopRight | ResizeEdge::BottomRight
    ) {
        r.right = start.left.saturating_add(clamp_size(
            pointer.x.saturating_sub(start.left),
            min_w,
            max_w,
        ));
    }
    if matches!(
        edge,
        ResizeEdge::Top | ResizeEdge::TopLeft | ResizeEdge::TopRight
    ) {
        let h = clamp_size(start.bottom.saturating_sub(pointer.y), min_h, max_h);
        r.top = start.bottom.saturating_sub(h);
    } else if matches!(
        edge,
        ResizeEdge::Bottom | ResizeEdge::BottomLeft | ResizeEdge::BottomRight
    ) {
        r.bottom = start.top.saturating_add(clamp_size(
            pointer.y.saturating_sub(start.top),
            min_h,
            max_h,
        ));
    }
    r
}

/// Pick a fixed resize edge from the pointer's position relative to the window center.
pub fn resize_edge(rect: Rect, pointer: Point) -> ResizeEdge {
    let mid_x = rect.left.saturating_add(rect.width() / 2);
    let mid_y = rect.top.saturating_add(rect.height() / 2);
    match (pointer.x < mid_x, pointer.y < mid_y) {
        (true, true) => ResizeEdge::TopLeft,
        (false, true) => ResizeEdge::TopRight,
        (true, false) => ResizeEdge::BottomLeft,
        (false, false) => ResizeEdge::BottomRight,
    }
}

/// Translate a rectangle between work areas, preserving its relative position and size.
pub fn translate_work_area(rect: Rect, from: Rect, to: Rect) -> Rect {
    let fx = from.width().max(1);
    let fy = from.height().max(1);
    let x_ratio = (rect.left.saturating_sub(from.left) as f64) / (fx as f64);
    let y_ratio = (rect.top.saturating_sub(from.top) as f64) / (fy as f64);
    let x = to
        .left
        .saturating_add((x_ratio * to.width() as f64).round() as i64);
    let y = to
        .top
        .saturating_add((y_ratio * to.height() as f64).round() as i64);
    Rect {
        left: x,
        top: y,
        right: x.saturating_add(rect.width()),
        bottom: y.saturating_add(rect.height()),
    }
}

/// Recreate the normal-window pointer anchor after restoring a maximized window.
pub fn restore_anchor(
    work: Rect,
    normal_size: (i64, i64),
    pointer: Point,
    horizontal_fraction: f64,
) -> Rect {
    let w = normal_size.0.max(1);
    let h = normal_size.1.max(1);
    let fraction = horizontal_fraction.clamp(0.0, 1.0);
    let left = pointer
        .x
        .saturating_sub((fraction * w as f64).round() as i64);
    let top = pointer
        .y
        .saturating_sub((pointer.y.saturating_sub(work.top)).clamp(0, work.height()));
    Rect {
        left,
        top,
        right: left.saturating_add(w),
        bottom: top.saturating_add(h),
    }
}

/// Keep a usable strip of the title bar inside a monitor work area.
pub fn keep_title_visible(rect: Rect, work: Rect, title_visible: i64) -> Rect {
    let visible = title_visible.max(1).min(rect.width().max(1));
    let min_left = work
        .left
        .saturating_sub(rect.width())
        .saturating_add(visible);
    let max_left = work.right.saturating_sub(visible);
    let min_top = work.top;
    let max_top = work
        .bottom
        .saturating_sub(visible.min(rect.height().max(1)));
    let left = rect
        .left
        .clamp(min_left.min(max_left), max_left.max(min_left));
    let top = rect.top.clamp(min_top.min(max_top), max_top.max(min_top));
    rect.translated(left.saturating_sub(rect.left), top.saturating_sub(rect.top))
}
