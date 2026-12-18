//! neronmoon: a UI zoom for the whole app, like Electron's `window.zoomLevel`. The window keeps drawing at the
//! display's full resolution, but GPUI lays out in units `zoom` times the platform's: the scale factor GPUI renders
//! with is the platform's times `zoom`, and every size, position and pointer event crossing between the window and
//! the platform is converted. `zoom` below 1 makes everything smaller and sharp, not a scaled bitmap.

use std::sync::atomic::{AtomicU32, Ordering};

use crate::{Bounds, PlatformInput, Pixels, Point, ScrollDelta, Size, WindowBounds};

static ZOOM: AtomicU32 = AtomicU32::new(0);

/// The zoom, 1 unless [`set_ui_zoom`] or `GPUI_UI_ZOOM` set another.
pub fn ui_zoom() -> f32 {
    let bits = ZOOM.load(Ordering::Relaxed);
    if bits != 0 {
        return f32::from_bits(bits);
    }
    let zoom = std::env::var("GPUI_UI_ZOOM").ok().and_then(|value| value.trim().parse::<f32>().ok()).map_or(1., clamp);
    ZOOM.store(zoom.to_bits(), Ordering::Relaxed);
    zoom
}

/// Sets the zoom for windows opened from now on; open ones keep theirs until they are resized.
pub fn set_ui_zoom(zoom: f32) {
    ZOOM.store(clamp(zoom).to_bits(), Ordering::Relaxed);
}

fn clamp(zoom: f32) -> f32 {
    if zoom.is_finite() { zoom.clamp(0.3, 3.) } else { 1. }
}

pub(crate) fn to_ui_point(point: Point<Pixels>, zoom: f32) -> Point<Pixels> {
    point.map(|value| value * (1. / zoom))
}

pub(crate) fn to_platform_point(point: Point<Pixels>, zoom: f32) -> Point<Pixels> {
    point.map(|value| value * zoom)
}

pub(crate) fn to_ui_size(size: Size<Pixels>, zoom: f32) -> Size<Pixels> {
    size.map(|value| value * (1. / zoom))
}

pub(crate) fn to_platform_size(size: Size<Pixels>, zoom: f32) -> Size<Pixels> {
    size.map(|value| value * zoom)
}

pub(crate) fn to_ui_bounds(bounds: Bounds<Pixels>, zoom: f32) -> Bounds<Pixels> {
    Bounds { origin: to_ui_point(bounds.origin, zoom), size: to_ui_size(bounds.size, zoom) }
}

pub(crate) fn to_platform_bounds(bounds: Bounds<Pixels>, zoom: f32) -> Bounds<Pixels> {
    Bounds { origin: to_platform_point(bounds.origin, zoom), size: to_platform_size(bounds.size, zoom) }
}

fn map_window_bounds(bounds: WindowBounds, map: impl Fn(Bounds<Pixels>) -> Bounds<Pixels>) -> WindowBounds {
    match bounds {
        WindowBounds::Windowed(bounds) => WindowBounds::Windowed(map(bounds)),
        WindowBounds::Maximized(bounds) => WindowBounds::Maximized(map(bounds)),
        WindowBounds::Fullscreen(bounds) => WindowBounds::Fullscreen(map(bounds)),
    }
}

pub(crate) fn to_ui_window_bounds(bounds: WindowBounds, zoom: f32) -> WindowBounds {
    map_window_bounds(bounds, |bounds| to_ui_bounds(bounds, zoom))
}

pub(crate) fn to_platform_window_bounds(bounds: WindowBounds, zoom: f32) -> WindowBounds {
    map_window_bounds(bounds, |bounds| to_platform_bounds(bounds, zoom))
}

/// The platform's event in the window's zoomed coordinates.
pub(crate) fn to_ui_input(event: PlatformInput, zoom: f32) -> PlatformInput {
    if zoom == 1. {
        return event;
    }
    let point = |point: Point<Pixels>| to_ui_point(point, zoom);
    match event {
        PlatformInput::MouseDown(mut event) => {
            event.position = point(event.position);
            PlatformInput::MouseDown(event)
        }
        PlatformInput::MouseUp(mut event) => {
            event.position = point(event.position);
            PlatformInput::MouseUp(event)
        }
        PlatformInput::MousePressure(mut event) => {
            event.position = point(event.position);
            PlatformInput::MousePressure(event)
        }
        PlatformInput::MouseMove(mut event) => {
            event.position = point(event.position);
            PlatformInput::MouseMove(event)
        }
        PlatformInput::MouseExited(mut event) => {
            event.position = point(event.position);
            PlatformInput::MouseExited(event)
        }
        PlatformInput::Scroll(mut event) => {
            event.position = point(event.position);
            if let ScrollDelta::Pixels(delta) = event.delta {
                event.delta = ScrollDelta::Pixels(point(delta));
            }
            PlatformInput::Scroll(event)
        }
        PlatformInput::Pinch(mut event) => {
            event.position = point(event.position);
            PlatformInput::Pinch(event)
        }
        PlatformInput::LongPress(mut event) => {
            event.start_position = point(event.start_position);
            event.position = point(event.position);
            PlatformInput::LongPress(event)
        }
        PlatformInput::TouchDrag(mut event) => {
            event.start_position = point(event.start_position);
            event.position = point(event.position);
            PlatformInput::TouchDrag(event)
        }
        PlatformInput::BackGesture(mut event) => {
            event.start_position = point(event.start_position);
            PlatformInput::BackGesture(event)
        }
        PlatformInput::Touch(mut event) => {
            event.position = point(event.position);
            event.predicted_position = event.predicted_position.map(point);
            PlatformInput::Touch(event)
        }
        PlatformInput::FileDrop(event) => PlatformInput::FileDrop(match event {
            crate::FileDropEvent::Entered { position, paths } => crate::FileDropEvent::Entered { position: point(position), paths },
            crate::FileDropEvent::Pending { position } => crate::FileDropEvent::Pending { position: point(position) },
            crate::FileDropEvent::Submit { position } => crate::FileDropEvent::Submit { position: point(position) },
            other => other,
        }),
        other => other,
    }
}
