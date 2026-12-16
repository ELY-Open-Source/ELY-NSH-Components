//! 0883 MeasurementTool: measuring on an image: two points set on a pad laid over it, which point the pad moves, the distance between them in millimetres, and a key to keep the measure. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, ImageVariant, Size, StackVariant, XYPadEvent, XYPadVariant, button, image, number_display, segmented_control, stack, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MeasurementTool`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MeasurementToolProps {
    /// The image.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Millimetres across the full image.
    #[prop(default)]
    pub span: Prop<f64>,
    /// Grid or scope pad.
    #[prop(default)]
    pub variant: Prop<MeasurementToolVariant>,
    /// The pad's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MeasurementTool`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MeasurementToolVariant {
    /// A grid pad.
    #[default]
    Grid,
    /// A scope pad.
    Scope,
}

/// What a [`MeasurementTool`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MeasurementToolEvent {
    /// The measure was kept.
    #[args(millimetres)]
    Keep(f64),
}

/// measuring on an image: two points set on a pad laid over it, which point the pad moves, the distance between them in millimetres, and a key to keep the measure.
#[component]
pub fn MeasurementTool(props: MeasurementToolProps, cx: Scope<MeasurementToolEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let which = signal(0u32);
            let a = signal((0.25f32, 0.25f32));
            let b = signal((0.75f32, 0.75f32));
            let mm = move || { let (p, q) = (a.get(), b.get()); (((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt() as f64) * props.span.get() };
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(copy::MT_IMAGE()).fallback(copy::MT_NO_IMAGE()).ratio(1.0).variant(ImageVariant::Frame)
                )
                .child(
                    segmented_control().label(copy::MT_POINT()).items(split(copy::MT_POINTS())).value(Prop::bind(move || which.get())).on_change(move |i: &u32| which.set(*i)).size(Size::Small)
                )
                .child(
                    xy_pad().label(copy::MT_PAD()).labels(split(copy::MT_PAD_WORDS())).size(props.size)
                        .value(Prop::bind(move || { let p = if which.get() == 0 { a.get() } else { b.get() }; vec![p.0, p.1] }))
                        .variant(Prop::bind(move || match props.variant.get() { MeasurementToolVariant::Grid => XYPadVariant::Grid, MeasurementToolVariant::Scope => XYPadVariant::Scope }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; if which.get() == 0 { a.set((*x, *y)) } else { b.set((*x, *y)) } })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::MT_DISTANCE()).value(Prop::bind(mm)).decimals(1).unit(copy::MT_MM()).size(Size::Large)
                        )
                        .child(
                            button().label(copy::MT_KEEP()).variant(ButtonVariant::Primary).on_press(move || cx.emit(MeasurementToolEvent::Keep(mm())))
                        )
                )
        })
    })
}
