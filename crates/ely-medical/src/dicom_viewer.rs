//! 0880 DicomViewer: reading an imaging series: the slice on screen, a rail to step through the slices with the slice number, the tool in hand, and keys to invert and reset. (compose 7c58d73b)

use ely_nsh_base::{ImageVariant, NumberRange, PanelVariant, Size, SliderVariant, button_group, image, panel, segmented_control, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DicomViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DicomViewerProps {
    /// The series name.
    #[prop(default)]
    pub series: Prop<SharedString>,
    /// The slice images, in order.
    #[prop(default)]
    pub slices: Prop<Vec<SharedString>>,
    /// Framed or bled image.
    #[prop(default)]
    pub variant: Prop<DicomViewerVariant>,
}

/// The looks of [`DicomViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DicomViewerVariant {
    /// A bled image.
    #[default]
    Bleed,
    /// A framed image.
    Frame,
}

/// What a [`DicomViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DicomViewerEvent {
    /// Another tool was taken.
    #[args(tool)]
    Tool(u32),
    /// Invert (0) or reset (1) was pressed.
    #[args(key)]
    Action(u32),
}

/// reading an imaging series: the slice on screen, a rail to step through the slices with the slice number, the tool in hand, and keys to invert and reset.
#[component]
pub fn DicomViewer(props: DicomViewerProps, cx: Scope<DicomViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(1.0f64);
            let total = move || props.slices.with(|s| s.len().max(1));
            let tool = signal(0u32);
            panel().title(props.series).meta(Prop::bind(move || SharedString::from(copy::DV_SLICE().replace("{n}", &(at.get() as usize).to_string()).replace("{total}", &total().to_string())))).variant(PanelVariant::Ink)
                .child(
                    image().src(Prop::bind(move || props.slices.with(|s| s.get(at.get() as usize - 1).cloned().unwrap_or_default()))).alt(props.series).fallback(copy::DV_NO_IMAGE()).ratio(1.0)
                        .variant(Prop::bind(move || match props.variant.get() { DicomViewerVariant::Bleed => ImageVariant::Bleed, DicomViewerVariant::Frame => ImageVariant::Frame }))
                )
                .child(
                    slider().label(copy::DV_SLICES()).value(Prop::bind(move || vec![at.get()])).range(Prop::bind(move || NumberRange::new(1.0, total() as f64, 1.0))).format(copy::DV_FORMAT()).variant(SliderVariant::Steps).on_change(move |v: &Vec<f64>| at.set(v.first().copied().unwrap_or(1.0)))
                )
                .child(
                    segmented_control().label(copy::DV_TOOL()).items(split(copy::DV_TOOLS())).value(Prop::bind(move || tool.get())).on_change(move |i: &u32| { tool.set(*i); cx.emit(DicomViewerEvent::Tool(*i)) }).size(Size::Small)
                )
                .child(
                    button_group().label(copy::DV_ACTIONS()).items(split(copy::DV_KEYS())).size(Size::Small).on_press(move |i: &u32| { if *i == 1 { at.set(1.0) } cx.emit(DicomViewerEvent::Action(*i)) })
                )
        })
    })
}
