//! ImageCompare: two pictures on one frame and a divider dragged on the UI thread; the after side is clipped by two opposite translations, never by layout.

use nsh_base::theme;
use nsh_core::{
    AccessibilityValue,
    element::{Image, ImageSrc, ResizeMode, TransformKind},
    geometry::Axis,
    prelude::*,
};

use super::{
    adapt::touch_height,
    tokens::{LINE, RADIUS, focus_ring},
    typography::label,
};
use crate::{copy, headless::drag::DragModel, headless::range::ValueRange};

/// The props of [`ImageCompare`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCompareProps {
    /// The picture as it was, right of the divider.
    #[prop(default)]
    pub before: Prop<Option<ImageSrc>>,
    /// The picture as it is now, left of the divider.
    #[prop(default)]
    pub after: Prop<Option<ImageSrc>>,
    /// The name of the before side, uppercased in its corner.
    #[prop(default)]
    pub before_label: Prop<SharedString>,
    /// The name of the after side, uppercased in its corner.
    #[prop(default)]
    pub after_label: Prop<SharedString>,
    /// What screen readers call the divider; Comparison divider when empty.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Width over height; 3:2 when 0.
    #[prop(default)]
    pub ratio: Prop<f32>,
}

/// The events of an [`ImageCompare`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCompareEvent {
    /// The divider settled: the percent of the width the after side covers.
    Change(f64),
}

/// The divider's cap, square.
const CAP: f32 = 12.0;

/// What screen readers hear of the divider.
pub fn spoken(after: &str, before: &str, percent: f64) -> String {
    copy::COMPARE_VALUE
        .replace("{after}", after)
        .replace("{before}", before)
        .replace("{n}", &format!("{}", percent.round() as i64))
}

/// A side's name, or the writer's default when the app gives none.
fn side(given: SharedString, default: &'static str) -> SharedString {
    if given.is_empty() {
        default.into()
    } else {
        given
    }
}

/// One picture filling the frame.
fn picture(src: ImageSrc) -> Image {
    nsh_core::prelude::image(src)
        .absolute()
        .inset_0()
        .object_fit(ResizeMode::Cover)
        .accessibility_elements_hidden(true)
}

/// Starts at half; a drag, the arrows or an assistive step move the divider, which reports once it settles.
#[component]
pub fn ImageCompare(props: ImageCompareProps, cx: Scope<ImageCompareEvent>) -> impl IntoElement {
    let at = signal(50.0_f64);
    let width = signal(1.0_f32);
    let range = move || ValueRange::new(0.0, 100.0, 1.0);
    let span = move || width.get().max(1.0);
    let model = DragModel::new(Axis::Horizontal, range(), 1.0, 50.0);
    let name = move || {
        let given = props.label.get();
        if given.is_empty() {
            SharedString::from(copy::COMPARE_HANDLE)
        } else {
            given
        }
    };
    let after = dynamic(move || {
        let w = span();
        let src = props.after.get()?;
        Some(
            view()
                .absolute()
                .inset_0()
                .overflow_hidden()
                .bind_transform(
                    TransformKind::TranslateX,
                    &model.drag.interpolate(&[0.0, w], &[-w, 0.0]),
                )
                .child(picture(src).bind_transform(
                    TransformKind::TranslateX,
                    &model.drag.interpolate(&[0.0, w], &[w, 0.0]),
                )),
        )
    });
    // Each tag stays inside its half and fades out once its side is fully covered.
    let corner = move |text: Prop<SharedString>, fallback: &'static str, left: bool| {
        dynamic(move || {
            let w = span();
            let shown = if left {
                model.drag.interpolate(&[0.0, 1.0], &[0.0, 1.0])
            } else {
                model.drag.interpolate(&[w - 1.0, w], &[1.0, 0.0])
            };
            let tag = view()
                .absolute()
                .top(px(12.0))
                .max_w(px((w / 2.0 - 18.0).max(0.0)))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(2.0))
                .bg(move || theme().background)
                .accessibility_elements_hidden(true)
                .bind_opacity(&shown)
                .child(
                    label(move || side(text.get(), fallback))
                        .truncate()
                        .min_w(px(0.0)),
                );
            if left {
                tag.left(px(12.0))
            } else {
                tag.right(px(12.0))
            }
        })
    };
    // The line and its cap stay inside the frame at either end, a drag past an edge included.
    let divider = dynamic(move || {
        let w = span();
        let line = view()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .left(px(0.0))
            .w(LINE)
            .bg(move || theme().foreground)
            .bind_transform(
                TransformKind::TranslateX,
                &model
                    .drag
                    .interpolate(&[0.0, w], &[0.0, (w - LINE.0).max(0.0)]),
            );
        let cap = view()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .bottom(px(0.0))
            .w(px(CAP))
            .justify_center()
            .bind_transform(
                TransformKind::TranslateX,
                &model.drag.interpolate(
                    &[CAP / 2.0, (w - CAP / 2.0).max(CAP / 2.0 + 0.001)],
                    &[0.0, (w - CAP).max(0.0)],
                ),
            )
            .child(
                view()
                    .w(px(CAP))
                    .h(px(CAP))
                    .rounded(px(2.0))
                    .border(LINE)
                    .border_color(move || theme().foreground)
                    .bg(move || theme().background)
                    .bind_transform(
                        TransformKind::ScaleX,
                        &model.held.interpolate(&[0.0, 1.0], &[1.0, 1.333]),
                    )
                    .bind_transform(
                        TransformKind::ScaleY,
                        &model.held.interpolate(&[0.0, 1.0], &[1.0, 1.333]),
                    ),
            );
        view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None)
            .child(line)
            .child(cap)
    });
    let frame = view()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(RADIUS)
        .bg(move || theme().muted)
        .aspect_ratio(move || {
            let r = props.ratio.get();
            if r > 0.0 { r } else { 1.5 }
        })
        .min_h(px(touch_height(0.0)))
        .focus(focus_ring)
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(dynamic(move || props.before.get().map(picture)))
        .child(after)
        .child(corner(props.after_label, copy::COMPARE_AFTER, true))
        .child(corner(props.before_label, copy::COMPARE_BEFORE, false))
        .child(divider);
    model
        .bind(
            frame,
            range,
            span,
            name,
            move || at.get(),
            || false,
            move |to| {
                at.set(to);
                cx.emit(ImageCompareEvent::Change(to));
            },
        )
        .accessibility_value(move || {
            let now = model.current.get();
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(100.0),
                now: Some(now as f32),
                text: Some(
                    spoken(
                        &side(props.after_label.get(), copy::COMPARE_AFTER),
                        &side(props.before_label.get(), copy::COMPARE_BEFORE),
                        now,
                    )
                    .into(),
                ),
            })
        })
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_divider_reads_both_sides_and_the_share() {
        let said = spoken("Edited", "Original", 62.4);
        assert!(
            said.contains("Edited 62") && said.contains("Original"),
            "{said}"
        );
    }
}
