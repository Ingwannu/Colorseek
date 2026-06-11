#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offset {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayPosition {
    pub x: i32,
    pub y: i32,
}

#[must_use]
pub const fn overlay_position(cursor: CursorPoint, offset: Offset) -> OverlayPosition {
    OverlayPosition {
        x: cursor.x + offset.x,
        y: cursor.y + offset.y,
    }
}
