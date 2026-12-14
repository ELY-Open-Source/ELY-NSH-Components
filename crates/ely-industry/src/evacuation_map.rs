//! 2273 EvacuationMap: the evacuation map: the floor plan with routes, how many are inside, out and unaccounted, and each exit with its distance. (compose 0b56c0d9)

use ely_nsh_base::{ImageVariant, KpiStripVariant, Size, StackVariant, image, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvacuationMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvacuationMapProps {
    /// The floor plan picture.
    #[prop(default)]
    pub plan: Prop<SharedString>,
    /// Inside, out and unaccounted.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Each exit.
    #[prop(default)]
    pub exits: Prop<Vec<SharedString>>,
    /// The walk to each exit.
    #[prop(default)]
    pub distances: Prop<Vec<SharedString>>,
    /// A frame or bleed.
    #[prop(default)]
    pub variant: Prop<EvacuationMapVariant>,
}

/// The looks of [`EvacuationMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvacuationMapVariant {
    /// A frame.
    #[default]
    Frame,
    /// Bleed.
    Bleed,
}

/// What a [`EvacuationMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvacuationMapEvent {
    /// An exit's route was asked for.
    #[args(exit)]
    Route(u32),
}

/// the evacuation map: the floor plan with routes, how many are inside, out and unaccounted, and each exit with its distance.
#[component]
pub fn EvacuationMap(props: EvacuationMapProps, cx: Scope<EvacuationMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.plan).alt(copy::EM_PLAN()).fallback(copy::EM_NO_PLAN()).ratio(1.4)
                        .variant(Prop::bind(move || match props.variant.get() { EvacuationMapVariant::Frame => ImageVariant::Frame, EvacuationMapVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    kpi_strip().label(copy::EM_HEADCOUNT()).items(split(copy::EM_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    list().label(copy::EM_EXITS()).items(props.exits).descriptions(props.distances).empty(copy::EM_EMPTY()).size(Size::Small).on_select(move |i: &u32| cx.emit(EvacuationMapEvent::Route(*i)))
                )
        })
    })
}
