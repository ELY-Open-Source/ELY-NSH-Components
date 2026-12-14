//! 0762 TruckLoad3D: the pallets in a trailer seen from above or the side, each a dot at its place, the view turned on a segment, and the floor used on a lamp bar. (compose ad5a89da)

use ely_nsh_base::{PanelVariant, ScatterChartVariant, Size, led_bar, panel, scatter_chart, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TruckLoad3D`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TruckLoad3DProps {
    /// Each pallet: metres along, across and up.
    #[prop(default)]
    pub pallets: Prop<Vec<Vec<f64>>>,
    /// The share of the floor used, 0 to 1.
    #[prop(default)]
    pub used: Prop<f64>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<TruckLoad3DVariant>,
}

/// The looks of [`TruckLoad3D`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TruckLoad3DVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`TruckLoad3D`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TruckLoad3DEvent {
    /// The view turned.
    #[args(view)]
    View(u32),
}

/// the pallets in a trailer seen from above or the side, each a dot at its place, the view turned on a segment, and the floor used on a lamp bar.
#[component]
pub fn TruckLoad3D(props: TruckLoad3DProps, cx: Scope<TruckLoad3DEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let view = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let points = move || props.pallets.get().into_iter().map(|p| vec![0.0, p.first().copied().unwrap_or_default(), p.get(if view.get() == 0 { 1 } else { 2 }).copied().unwrap_or_default()]).collect::<Vec<_>>();
            panel().title(copy::TK_TITLE()).variant(PanelVariant::Ink)
                .child(
                    segmented_control().label(copy::TK_VIEW()).items(split(copy::TK_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small).on_change(move |i: &u32| { view.set(*i); cx.emit(TruckLoad3DEvent::View(*i)) })
                )
                .child(
                    scatter_chart().label(copy::TK_PLAN()).series(split(copy::TK_SERIES())).points(Prop::bind(points))
                        .units(Prop::bind(move || split(if view.get() == 0 { copy::TK_TOP_AXES() } else { copy::TK_SIDE_AXES() })))
                        .variant(Prop::bind(move || match props.variant.get() { TruckLoad3DVariant::Scatter => ScatterChartVariant::Scatter, TruckLoad3DVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    led_bar().label(copy::TK_FLOOR()).value(Prop::bind(move || props.used.get() as f32)).readout(Prop::bind(move || SharedString::from(format!("{:.0}%", props.used.get() * 100.0)))).segments(12)
                )
        })
    })
}
