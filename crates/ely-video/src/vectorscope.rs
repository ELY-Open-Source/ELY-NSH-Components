//! 1410 Vectorscope: the vectorscope: the frame's color spread toward each target hue, a zoom, and the skin tone line. (compose dd463052)

use ely_nsh_base::{RadarChartVariant, Size, StackVariant, ToggleChipVariant, radar_chart, segmented_control, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Vectorscope`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VectorscopeProps {
    /// The spread toward each target hue, 0 to 100.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Filled or outline trace.
    #[prop(default)]
    pub variant: Prop<VectorscopeVariant>,
}

/// The looks of [`Vectorscope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VectorscopeVariant {
    /// A filled trace.
    #[default]
    Filled,
    /// An outline trace.
    Outline,
}

/// What a [`Vectorscope`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VectorscopeEvent {
    /// The zoom changed: 0 one times, 1 two times.
    #[args(zoom)]
    Zoom(u32),
    /// The skin tone line was switched.
    #[args(on)]
    Skin(bool),
}

/// the vectorscope: the frame's color spread toward each target hue, a zoom, and the skin tone line.
#[component]
pub fn Vectorscope(props: VectorscopeProps, cx: Scope<VectorscopeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let zoom = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    radar_chart().label(copy::VS_SCOPE()).axes(split(copy::VS_TARGETS())).series(split(copy::VS_SERIES())).values(Prop::bind(move || vec![props.values.with(|v| v.iter().map(|x| (x * (zoom.get() + 1) as f64).min(100.0)).collect::<Vec<_>>())]))
                        .variant(Prop::bind(move || match props.variant.get() { VectorscopeVariant::Filled => RadarChartVariant::Filled, VectorscopeVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::VS_ZOOM()).items(split(copy::VS_ZOOMS())).value(Prop::bind(move || zoom.get())).size(Size::Small).on_change(move |i: &u32| { zoom.set(*i); cx.emit(VectorscopeEvent::Zoom(*i)) })
                        )
                        .child(
                            toggle_chip().label(copy::VS_SKIN()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(VectorscopeEvent::Skin(*v)))
                        )
                )
        })
    })
}
