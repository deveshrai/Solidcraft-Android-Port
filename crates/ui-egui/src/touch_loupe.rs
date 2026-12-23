//! SolidCraft (Android port), port issue #3 (asked for by a2nr): a lens above a finger in a sketch
//! tool. A fingertip covers the point it places; while one finger is down on the view in a sketch
//! tool, a lens above it shows the spot under it [`ZOOM`] times larger: the model, the sketch, the
//! snap badge and the tool's preview, with a mark where the point lands. It only shows: the tool
//! gets the finger as before, so snapping and the value boxes are unchanged. A mouse and a pen
//! see nothing new; Preferences › Pen & Touch turns it off.
//!
//! The model in the lens is the view's own picture painted again, larger, clipped to the lens (no
//! second render of the scene); the sketch over it is the view layer's shapes, copied and scaled.
//!
//! The finger aims by sliding, watching the lens, and lifting places the point there: a slide the
//! tool took no notice of (no point placed, the design unchanged: a Line's first point) ends with
//! the tool's click where the finger lifted, through the same path a tap takes, snapping and all.
//! A tool that draws by dragging (a rectangle) already did its work, and gets no click.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use egui::emath::TSTransform;
use egui::{Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use egui_wgpu::wgpu;
use solidcraft_viewport_egui::ViewportCallback;
use solidcraft_viewport_gpu::view::Renderer;

use crate::SolveApp;
use crate::input_sources::Source;

/// How much larger the lens shows the spot under the finger.
pub(crate) const ZOOM: f32 = 2.5;
/// The lens, in points.
const SIZE: egui::Vec2 = vec2(170.0, 120.0);
/// The gap between the fingertip and the lens: a fingertip covers about this much above its touch.
const CLEAR: f32 = 48.0;
/// The largest viewport the device draws ([`wgpu::Limits::max_texture_dimension_2d`]); the lens
/// paints the whole view's picture at [`ZOOM`] times its size, so a small limit lowers the zoom.
static MOST_PIXELS: AtomicU32 = AtomicU32::new(2048);

/// The view's picture, shared by the view and the lens.
pub(crate) struct Scene {
    /// None without a GPU picture (no graphics card, or in tests): the lens shows the sketch alone.
    view: Option<Arc<ViewportCallback>>,
    /// The view layer's first shape after the picture: the sketch and previews drawn over it.
    after: usize,
}

/// The view's paint callback, kept for the lens.
struct Shared(Arc<ViewportCallback>);

impl egui_wgpu::CallbackTrait for Shared {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        MOST_PIXELS.store(device.limits().max_texture_dimension_2d, Ordering::Relaxed);
        self.0.prepare(device, queue, screen, encoder, resources)
    }

    fn paint(&self, info: egui::PaintCallbackInfo, pass: &mut wgpu::RenderPass<'static>, resources: &egui_wgpu::CallbackResources) {
        self.0.paint(info, pass, resources);
    }
}

/// The view's picture again, as large as `target` (points, not clamped to the screen), seen
/// through the lens the callback is clipped to.
struct Magnified {
    view: Arc<ViewportCallback>,
    target: Rect,
}

impl egui_wgpu::CallbackTrait for Magnified {
    fn paint(&self, info: egui::PaintCallbackInfo, pass: &mut wgpu::RenderPass<'static>, resources: &egui_wgpu::CallbackResources) {
        let Some(renderer) = resources.get::<Renderer>() else { return };
        let ppp = info.pixels_per_point;
        let t = self.target;
        renderer.paint(&self.view.0, pass, [t.min.x * ppp, t.min.y * ppp, t.width() * ppp, t.height() * ppp]);
    }
}

/// The view's layer as the model starts to be drawn over its background: the lens copies what
/// comes after.
pub(crate) fn over_background(painter: &Painter) -> Scene {
    let layer = painter.layer_id();
    Scene { view: None, after: painter.ctx().graphics_mut(|g| g.entry(layer).next_idx().0) }
}

/// Paint the view's picture (`callback`) over `rect`, as the view did, and keep it for the lens.
pub(crate) fn add_scene(painter: &Painter, rect: Rect, callback: ViewportCallback) -> Scene {
    let view = Arc::new(callback);
    let at = painter.add(egui_wgpu::Callback::new_paint_callback(rect, Shared(Arc::clone(&view))));
    Scene { view: Some(view), after: at.0 + 1 }
}

/// Where the finger the lens follows is: one finger, down on the view, in a sketch tool. Not one
/// that turns the view (a pen is in use, and does the tools' work).
pub(crate) fn finger(app: &SolveApp) -> Option<Pos2> {
    if !app.preferences.finger_magnifier || app.tool.is_none() || app.session.active_sketch.is_none() || app.viewport.touch.owned() {
        return None;
    }
    let [one] = app.pointers.contacts() else { return None };
    (one.source == Source::Touch && one.on_canvas).then_some(one.last.pos)
}

/// How far a finger slides before its lift is a slide, not a tap (egui's click distance).
const SLIDE: f32 = 6.0;

/// A finger sliding in a sketch tool: where it landed and last was, and the tool and the design
/// as they were then.
#[derive(Clone, Copy, Debug)]
struct Slide {
    from: Pos2,
    last: Pos2,
    moved: bool,
    tool: &'static str,
    points: usize,
    revision: u64,
}

/// Follow a finger in a sketch tool, and when it lifts after a slide the tool took no notice of,
/// click the tool where it lifted.
pub(crate) fn follow(app: &mut SolveApp, ctx: &egui::Context, proj: &crate::viewport::Proj) {
    let id = egui::Id::unique("sc_finger_lens_slide");
    let before: Option<Slide> = ctx.data(|d| d.get_temp(id));
    let state = |app: &SolveApp| app.tool.as_ref().map(|t| (t.cmd, t.pts.len(), app.session.doc_revision()));
    match (finger(app), before) {
        (Some(at), Some(mut slide)) => {
            slide.moved |= slide.from.distance(at) > SLIDE;
            slide.last = at;
            ctx.data_mut(|d| d.insert_temp(id, slide));
        }
        (Some(at), None) => {
            if let Some((tool, points, revision)) = state(app) {
                ctx.data_mut(|d| d.insert_temp(id, Slide { from: at, last: at, moved: false, tool, points, revision }));
            }
        }
        (None, Some(slide)) => {
            ctx.data_mut(|d| d.remove::<Slide>(id));
            let lifted = app.pointers.contacts().is_empty();
            if lifted && slide.moved && state(app) == Some((slide.tool, slide.points, slide.revision)) {
                crate::tools::on_click(app, proj, slide.last, false);
            }
        }
        (None, None) => {}
    }
}

/// Where the lens goes for a finger at `at` in the view `view`: above the finger, or beside it when
/// there is no room above.
pub(crate) fn place(view: Rect, at: Pos2) -> Rect {
    let above = Rect::from_center_size(pos2(at.x, at.y - CLEAR - SIZE.y / 2.0), SIZE);
    let lens = if above.top() >= view.top() {
        above
    } else {
        let side = if at.x > view.center().x { -1.0 } else { 1.0 };
        Rect::from_center_size(pos2(at.x + side * (CLEAR + SIZE.x / 2.0), at.y), SIZE)
    };
    let shift = |lo: f32, hi: f32, min: f32, max: f32| {
        if lo < min {
            min - lo
        } else if hi > max {
            (max - hi).max(min - lo)
        } else {
            0.0
        }
    };
    lens.translate(vec2(shift(lens.left(), lens.right(), view.left(), view.right()), shift(lens.top(), lens.bottom(), view.top(), view.bottom())))
}

/// Paint the lens over the view `view` when a finger is down in a sketch tool: the picture
/// `scene`, the shapes drawn over it since, then the lens's frame.
pub(crate) fn show(app: &SolveApp, painter: &Painter, view: Rect, scene: Option<Scene>) {
    let Some(at) = finger(app) else { return };
    let lens = place(view, at);
    let ppp = painter.ctx().pixels_per_point();
    let most = MOST_PIXELS.load(Ordering::Relaxed) as f32;
    let zoom = ZOOM.min(most / (view.width() * ppp).max(1.0)).min(most / (view.height() * ppp).max(1.0)).max(1.0);
    // The spot under the finger lands at the lens's centre.
    let to_lens = TSTransform { scaling: zoom, translation: lens.center().to_vec2() - at.to_vec2() * zoom };
    let t = solidcraft_theme::Tokens::view();
    let radius = f32::from(t.radius_sm);
    let clipped = painter.with_clip_rect(lens);
    painter.add(egui::epaint::RectShape::filled(lens.translate(vec2(0.0, 3.0)).expand(2.0), radius + 2.0, t.figure_shadow.gamma_multiply(0.35)));
    let fraction = ((at.y - view.top()) / view.height().max(1.0)).clamp(0.0, 1.0);
    painter.rect_filled(lens, radius, t.viewport_top.lerp_to_gamma(t.viewport_bottom, fraction));
    let layer = painter.layer_id();
    let drawn_over: Vec<Shape> = painter.ctx().graphics(|g| {
        let Some(list) = g.get(layer) else { return Vec::new() };
        let from = scene.as_ref().map_or(list.next_idx().0, |s| s.after);
        list.all_entries().skip(from).filter(|e| !matches!(e.shape, Shape::Callback(_))).map(|e| e.shape.clone()).collect()
    });
    if let Some(picture) = scene.and_then(|s| s.view) {
        let target = Rect::from_min_max(to_lens * view.min, to_lens * view.max);
        clipped.add(egui_wgpu::Callback::new_paint_callback(lens, Magnified { view: picture, target }));
    }
    solidcraft_ui_registry::publish_count("view:finger_lens_shapes", drawn_over.len() as f64);
    for mut shape in drawn_over {
        shape.transform(to_lens);
        clipped.add(shape);
    }
    // Where the point lands, then the glass: a soft sheen over the top, the rim.
    let c = lens.center();
    for (width, colour) in [(3.0, t.icons.marker_halo), (1.5, t.accent)] {
        for (a, b) in [
            (vec2(-9.0, 0.0), vec2(-3.0, 0.0)),
            (vec2(3.0, 0.0), vec2(9.0, 0.0)),
            (vec2(0.0, -9.0), vec2(0.0, -3.0)),
            (vec2(0.0, 3.0), vec2(0.0, 9.0)),
        ] {
            clipped.line_segment([c + a, c + b], Stroke::new(width, colour));
        }
    }
    let mut sheen = egui::Mesh::default();
    let top = lens.shrink(2.0);
    let mid = top.top() + top.height() * 0.45;
    let light = t.panel.gamma_multiply(0.18);
    for (p, colour) in [
        (top.left_top(), light),
        (top.right_top(), light),
        (pos2(top.right(), mid), egui::Color32::TRANSPARENT),
        (pos2(top.left(), mid), egui::Color32::TRANSPARENT),
    ] {
        sheen.colored_vertex(p, colour);
    }
    sheen.add_triangle(0, 1, 2);
    sheen.add_triangle(0, 2, 3);
    clipped.add(Shape::mesh(sheen));
    painter.rect_stroke(lens, radius, Stroke::new(3.0, t.icons.marker_halo), StrokeKind::Inside);
    painter.rect_stroke(lens, radius, Stroke::new(1.5, t.accent.gamma_multiply(0.8)), StrokeKind::Inside);
    solidcraft_ui_registry::publish_rect("view:finger_lens", lens);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lens_sits_above_the_finger_or_beside_it_near_the_top() {
        let view = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 800.0));
        let lens = place(view, pos2(200.0, 400.0));
        assert!(lens.bottom() <= 400.0 - CLEAR + 0.5 && view.contains_rect(lens), "{lens:?}");
        let near_top = place(view, pos2(100.0, 40.0));
        assert!(near_top.left() > 100.0 && view.contains_rect(near_top), "to the right of a finger on the left: {near_top:?}");
        let near_top_right = place(view, pos2(330.0, 40.0));
        assert!(near_top_right.right() < 330.0 && view.contains_rect(near_top_right), "{near_top_right:?}");
        let corner = place(view, pos2(5.0, 795.0));
        assert!(view.contains_rect(corner), "kept in the view: {corner:?}");
    }
}
