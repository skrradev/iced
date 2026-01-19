//! Build pinch gesture events.

/// A pinch gesture event from a touchpad.
///
/// This is typically used for zoom/magnification gestures on macOS and Wayland.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    /// The magnification delta.
    ///
    /// Positive values indicate zooming in (magnification),
    /// negative values indicate zooming out.
    pub delta: f64,

    /// The phase of the pinch gesture.
    pub phase: Phase,
}

/// The phase of a pinch gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The pinch gesture has started.
    Started,

    /// The pinch gesture has changed.
    Changed,

    /// The pinch gesture has ended.
    Ended,

    /// The pinch gesture was cancelled.
    Cancelled,
}
