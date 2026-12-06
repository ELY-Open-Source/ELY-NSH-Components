//! ImageCropper: a picture with a crop frame; a drag on the picture moves it, its corner resizes it, both on the UI thread; an aspect choice and Reset sit under it.

use nsh_base::theme;
use nsh_core::{element::TransformKind, prelude::*};

use super::{
    adapt::TOUCH_TARGET,
    button::{ButtonVariant, button},
    image::image,
    resolve,
    segmented_control::segmented_control,
    tokens::{SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{
    copy,
    headless::{
        crop::{Crop, corner_span, fit, full, move_span, moved, resized},
        keys::bind_while,
    },
};

/// A crop as fractions of the picture.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CropBox {
    /// The left edge, 0 to 1.
    pub x: f32,
    /// The top edge, 0 to 1.
    pub y: f32,
    /// The width, 0 to 1.
    pub width: f32,
    /// The height, 0 to 1.
    pub height: f32,
}

/// The props of [`ImageCropper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCropperProps {
    /// The name above it, uppercased; also what screen readers call the picture.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The picture: a URL, an `asset:/` URI, a `data:` URI or an imported image.
    #[prop(default)]
    pub src: Prop<Option<nsh_core::element::ImageSrc>>,
    /// The picture's width over its height.
    #[prop(default = 1.5)]
    pub ratio: Prop<f32>,
    /// Small, default or large controls.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of an [`ImageCropper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCropperEvent {
    /// A drag, key, aspect choice or Reset settled on a new crop.
    Change(CropBox),
}

/// The aspect choices after Free, and their ratios.
const ASPECTS: [(&str, f32); 3] = [("1:1", 1.0), ("4:3", 4.0 / 3.0), ("16:9", 16.0 / 9.0)];

/// The ratio of an aspect choice; Free has none.
fn aspect_of(choice: &str) -> Option<f32> {
    ASPECTS
        .iter()
        .find(|(name, _)| *name == choice)
        .map(|(_, a)| *a)
}

/// What screen readers hear of the crop: its edges as percent of the picture.
fn spoken(c: Crop, w: f32, h: f32) -> String {
    let [x, y, cw, ch] = c
        .fractions(w, h)
        .map(|f| format!("{}", (f * 100.0).round()));
    copy::CROPPER_VALUE
        .replace("{x}", &x)
        .replace("{y}", &y)
        .replace("{w}", &cw)
        .replace("{h}", &ch)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Nudge {
    Move(f32, f32),
    Grow(f32, f32),
}

const NUDGES: &[(&str, Nudge)] = &[
    ("left", Nudge::Move(-1.0, 0.0)),
    ("right", Nudge::Move(1.0, 0.0)),
    ("up", Nudge::Move(0.0, -1.0)),
    ("down", Nudge::Move(0.0, 1.0)),
    ("shift+left", Nudge::Grow(-1.0, 0.0)),
    ("shift+right", Nudge::Grow(1.0, 0.0)),
    ("shift+up", Nudge::Grow(0.0, -1.0)),
    ("shift+down", Nudge::Grow(0.0, 1.0)),
];

/// The resize grip's touch area around the crop's bottom-right corner: up to the touch target, inside the picture, and over at most the crop's outer half each way, so the rest moves it.
fn grip_area(c: Crop, w: f32, h: f32) -> [f32; 4] {
    let half = TOUCH_TARGET.0 / 2.0;
    let x0 = (c.r - half).max(c.l + c.width() / 2.0);
    let y0 = (c.b - half).max(c.t + c.height() / 2.0);
    [
        x0,
        (c.r + half).min(w).max(x0),
        y0,
        (c.b + half).min(h).max(y0),
    ]
}

/// `node` moved by `by` points.
fn shift(node: &AnimatedNode, by: f32) -> AnimatedNode {
    let far = 1.0e5;
    node.interpolate(&[-far, far], &[-far + by, far + by])
}

/// The crop resized by `step` percent of the picture; with an aspect a vertical step resizes along it too.
fn grown(c: Crop, w: f32, h: f32, step: (f32, f32), aspect: Option<f32>) -> Crop {
    let (gx, gy) = (step.0 * w / 100.0, step.1 * h / 100.0);
    let along_x = aspect.map_or(gx, |a| gx + gy * a);
    resized(c, w, h, c.r + along_x, c.b + gy, aspect)
}

/// A key moves the crop by 1% of the picture, Shift with it resizes; the drawing re-records only when a gesture starts or a crop settles.
#[component]
pub fn ImageCropper(props: ImageCropperProps, cx: Scope<ImageCropperEvent>) -> impl IntoElement {
    let (w, h) = (signal(0.0_f32), signal(0.0_f32));
    let choice = signal(SharedString::from(copy::CROPPER_FREE));
    let aspect = move || aspect_of(&choice.get());
    let crop = signal(full(0.0, 0.0, None));
    let resizing = signal(false);
    let (bx, by, hx, hy) = (
        animated_value(0.0),
        animated_value(0.0),
        animated_value(0.0),
        animated_value(0.0),
    );
    let focused = signal(false);
    let place = move |c: Crop| {
        bx.set(c.l);
        by.set(c.t);
        hx.set(c.r);
        hy.set(c.b);
        resizing.set(false);
        crop.set(c);
    };
    let settle = move |c: Crop| {
        place(c);
        let [x, y, width, height] = c.fractions(w.get_untracked(), h.get_untracked());
        cx.emit(ImageCropperEvent::Change(CropBox {
            x,
            y,
            width,
            height,
        }));
    };
    let reset = move || {
        settle(full(
            w.get_untracked(),
            h.get_untracked(),
            untracked(aspect),
        ))
    };
    let nudge = move |n: Nudge| {
        let (cw, ch) = (w.get_untracked(), h.get_untracked());
        let (c, a) = (crop.get_untracked(), untracked(aspect));
        settle(match n {
            Nudge::Move(dx, dy) => moved(c, cw, ch, c.l + dx * cw / 100.0, c.t + dy * ch / 100.0),
            Nudge::Grow(dx, dy) => grown(c, cw, ch, (dx, dy), a),
        });
    };
    bind_while(move || focused.get(), NUDGES, nudge);
    let stage = dynamic(move || {
        let (cw, ch, c, a) = (w.get(), h.get(), crop.get(), aspect());
        let [mx0, mx1, my0, my1] = move_span(c, cw, ch);
        let [rx0, rx1, ry0, ry1] = corner_span(c, cw, ch, a);
        let (bw, bh) = (c.width(), c.height());
        let left = bx.interpolate(&[mx0, mx1.max(mx0 + 0.001)], &[mx0, mx1]);
        let top = by.interpolate(&[my0, my1.max(my0 + 0.001)], &[my0, my1]);
        let right = hx.interpolate(&[rx0, rx1.max(rx0 + 0.001)], &[rx0, rx1]);
        let bottom = match a {
            Some(_) => hx.interpolate(&[rx0, rx1.max(rx0 + 0.001)], &[ry0, ry1]),
            None => hy.interpolate(&[ry0, ry1.max(ry0 + 0.001)], &[ry0, ry1]),
        };
        let moving_right = bx.interpolate(&[mx0, mx1.max(mx0 + 0.001)], &[mx0 + bw, mx1 + bw]);
        let moving_bottom = by.interpolate(&[my0, my1.max(my0 + 0.001)], &[my0 + bh, my1 + bh]);
        let [hx0, hx1, hy0, hy1] = grip_area(c, cw, ch);
        let handle_x = shift(&right, hx0 - c.r);
        let handle_y = shift(&bottom, hy0 - c.b);
        let half_dot = 6.0;
        let marks = [&right, &bottom, &moving_right, &moving_bottom]
            .map(|n| (shift(n, -half_dot), shift(n, half_dot)));
        let frame = canvas(move || {
            let t = theme();
            let (ink, edge, accent) = (
                resolve(t.foreground),
                resolve(t.background),
                resolve(t.primary),
            );
            let (l, tp) = (&left, &top);
            let at = if resizing.get() { 0 } else { 2 };
            let (r, b) = if resizing.get() {
                (&right, &bottom)
            } else {
                (&moving_right, &moving_bottom)
            };
            let ((ml, mr), (mt, mb)) = (&marks[at], &marks[at + 1]);
            let outline = |p: Painter, width: f32, color| {
                p.begin_path()
                    .line_width(width)
                    .stroke_color(color)
                    .move_to(l, tp)
                    .line_to(r, tp)
                    .line_to(r, b)
                    .line_to(l, b)
                    .close_path()
                    .stroke()
            };
            outline(outline(Painter::new(), 3.0, edge), 1.0, ink)
                .begin_path()
                .move_to(ml, mt)
                .line_to(mr, mt)
                .line_to(mr, mb)
                .line_to(ml, mb)
                .close_path()
                .fill_color(accent)
                .fill()
                .line_width(1.0)
                .stroke_color(edge)
                .stroke()
        })
        .absolute()
        .inset_0()
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::None);
        let handle = view()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .w(px(hx1 - hx0))
            .h(px(hy1 - hy0))
            .cursor(Cursor::NwseResize)
            .bind_transform(TransformKind::TranslateX, &handle_x)
            .bind_transform(TransformKind::TranslateY, &handle_y)
            .pan_values(Some(&hx), Some(&hy))
            .on_pan_start(move |_: &PanEvent| resizing.set(true))
            .on_pan_end(move |e: &PanEvent| {
                let (dx, dy) = if e.cancelled {
                    (0.0, 0.0)
                } else {
                    (e.translation.x.0, e.translation.y.0)
                };
                settle(resized(c, cw, ch, c.r + dx, c.b + dy, a))
            });
        view().absolute().inset_0().child(frame).child(handle)
    });
    let picture = view()
        .relative()
        .w_full()
        .focusable(true)
        .focus(focus_ring)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .accessibility_value(move || {
            Some(nsh_core::AccessibilityValue {
                min: None,
                max: None,
                now: None,
                text: Some(spoken(crop.get(), w.get(), h.get()).into()),
            })
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .cursor(Cursor::Move)
        .pan_values(Some(&bx), Some(&by))
        .on_pan_start(move |_: &PanEvent| resizing.set(false))
        .on_pan_end(move |e: &PanEvent| {
            let (c, cw, ch) = (crop.get_untracked(), w.get_untracked(), h.get_untracked());
            let (dx, dy) = if e.cancelled {
                (0.0, 0.0)
            } else {
                (e.translation.x.0, e.translation.y.0)
            };
            settle(moved(c, cw, ch, c.l + dx, c.t + dy))
        })
        .on_layout(move |b: &Bounds<Points>| {
            let (nw, nh) = (b.size.width.0, b.size.height.0);
            if (nw, nh) != (w.get_untracked(), h.get_untracked()) {
                let old = crop.get_untracked();
                let f = old.fractions(w.get_untracked(), h.get_untracked());
                w.set(nw);
                h.set(nh);
                place(fit(
                    Crop::from_fractions(f, nw, nh),
                    nw,
                    nh,
                    untracked(aspect),
                ));
            }
        })
        .child(
            view().accessibility_elements_hidden(true).child(
                image()
                    .src(props.src)
                    .alt(props.label)
                    .ratio(props.ratio)
                    .size(Size::Large),
            ),
        )
        .child(stage);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .child(label(props.label))
        .child(picture)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(SPACE_SMALL)
                .child(
                    segmented_control()
                        .label(SharedString::from(copy::CROPPER_AREA))
                        .options(
                            std::iter::once(SharedString::from(copy::CROPPER_FREE))
                                .chain(ASPECTS.iter().map(|(n, _)| SharedString::from(*n)))
                                .collect::<Vec<_>>(),
                        )
                        .value(choice)
                        .size(props.size)
                        .on_change(move |v: &SharedString| {
                            choice.set(v.clone());
                            let (cw, ch) = (w.get_untracked(), h.get_untracked());
                            settle(fit(crop.get_untracked(), cw, ch, aspect_of(v)));
                        }),
                )
                .child(
                    button()
                        .label(SharedString::from(copy::CROPPER_RESET))
                        .variant(ButtonVariant::Ghost)
                        .size(props.size)
                        .on_press(reset),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_choices_name_their_ratio_and_free_has_none() {
        assert_eq!(aspect_of("1:1"), Some(1.0));
        assert_eq!(aspect_of(copy::CROPPER_FREE), None);
    }

    #[test]
    fn a_vertical_step_resizes_a_crop_with_an_aspect() {
        let c = full(300.0, 200.0, Some(1.0));
        let g = grown(c, 300.0, 200.0, (0.0, -1.0), Some(1.0));
        assert_eq!((g.width(), g.height()), (198.0, 198.0));
        let f = grown(c, 300.0, 200.0, (0.0, -1.0), None);
        assert_eq!((f.width(), f.height()), (200.0, 198.0));
    }

    #[test]
    fn the_grip_leaves_the_crop_body_to_move_even_at_the_corner() {
        let small = Crop {
            l: 288.0,
            t: 168.0,
            r: 320.0,
            b: 200.0,
        };
        assert_eq!(grip_area(small, 320.0, 200.0), [304.0, 320.0, 184.0, 200.0]);
        let big = Crop {
            l: 0.0,
            t: 0.0,
            r: 200.0,
            b: 100.0,
        };
        assert_eq!(grip_area(big, 320.0, 200.0), [178.0, 222.0, 78.0, 122.0]);
    }

    #[test]
    fn the_spoken_crop_has_no_placeholders_left() {
        let said = spoken(full(400.0, 200.0, Some(1.0)), 400.0, 200.0);
        assert!(!said.contains('{') && said.contains("25"), "{said}");
    }
}
