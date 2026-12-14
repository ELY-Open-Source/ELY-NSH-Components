//! 0851 ClinicLocator: clinics near the patient: each plotted by how far east and north it lies, open now or all of them, and the list with distance and hours. (compose 3d84b62d)

use ely_nsh_base::{ScatterChartVariant, StackVariant, list, scatter_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClinicLocator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClinicLocatorProps {
    /// The clinics.
    #[prop(default)]
    pub clinics: Prop<Vec<SharedString>>,
    /// Each one's distance and hours.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each one's offset: km east, km north.
    #[prop(default)]
    pub places: Prop<Vec<Vec<f64>>>,
    /// The indexes of those open now.
    #[prop(default)]
    pub open: Prop<Vec<u32>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<ClinicLocatorVariant>,
}

/// The looks of [`ClinicLocator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClinicLocatorVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`ClinicLocator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClinicLocatorEvent {
    /// A clinic was opened, by index in the full list.
    #[args(clinic)]
    Open(u32),
}

/// clinics near the patient: each plotted by how far east and north it lies, open now or all of them, and the list with distance and hours.
#[component]
pub fn ClinicLocator(props: ClinicLocatorProps, cx: Scope<ClinicLocatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let only = signal(0u32);
            let keep = move || props.clinics.with(|c| (0..c.len()).filter(|i| only.get() == 1 || props.open.with(|o| o.contains(&(*i as u32)))).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CL_SHOW()).items(split(copy::CL_SHOWS())).value(Prop::bind(move || only.get())).on_change(move |i: &u32| only.set(*i))
                )
                .child(
                    scatter_chart().label(copy::CL_MAP()).series(split(copy::CL_SERIES())).units(split(copy::CL_UNITS()))
                        .points(Prop::bind(move || { let k = keep(); props.places.with(|p| k.iter().filter_map(|i| p.get(*i).map(|xy| vec![0.0, xy.first().copied().unwrap_or(0.0), xy.get(1).copied().unwrap_or(0.0), 1.0])).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { ClinicLocatorVariant::Scatter => ScatterChartVariant::Scatter, ClinicLocatorVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::CL_LIST()).empty(copy::CL_NONE())
                        .items(Prop::bind(move || { let k = keep(); props.clinics.with(|c| k.iter().map(|i| c[*i].clone()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = keep(); props.lines.with(|l| k.iter().map(|i| l.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(ClinicLocatorEvent::Open(*at as u32)) } })
                )
        })
    })
}
