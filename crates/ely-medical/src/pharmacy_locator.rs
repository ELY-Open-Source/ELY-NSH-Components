//! 0908 PharmacyLocator: pharmacies nearby plotted by how far east and north they lie, narrowed by services such as open all night or vaccines, and each as a tile with its distance and hours. (compose 7c58d73b)

use ely_nsh_base::{ScatterChartVariant, StackVariant, card_grid, chip_select, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PharmacyLocator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PharmacyLocatorProps {
    /// The pharmacies.
    #[prop(default)]
    pub pharmacies: Prop<Vec<SharedString>>,
    /// Each one's distance and hours.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each one's offset: km east, km north.
    #[prop(default)]
    pub places: Prop<Vec<Vec<f64>>>,
    /// The services each offers, as indexes in the service chips.
    #[prop(default)]
    pub services: Prop<Vec<Vec<u32>>>,
    /// Bubbles or dots.
    #[prop(default)]
    pub variant: Prop<PharmacyLocatorVariant>,
}

/// The looks of [`PharmacyLocator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PharmacyLocatorVariant {
    /// Bubbles.
    #[default]
    Bubble,
    /// Dots.
    Scatter,
}

/// What a [`PharmacyLocator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PharmacyLocatorEvent {
    /// A pharmacy was opened, by index in the full list.
    #[args(pharmacy)]
    Open(u32),
}

/// pharmacies nearby plotted by how far east and north they lie, narrowed by services such as open all night or vaccines, and each as a tile with its distance and hours.
#[component]
pub fn PharmacyLocator(props: PharmacyLocatorProps, cx: Scope<PharmacyLocatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let want = signal(Vec::<String>::new());
            let keep = move || { let names = split(copy::PF_SERVICES()); props.pharmacies.with(|p| (0..p.len()).filter(|i| want.with(|w| w.iter().all(|x| props.services.with(|s| s.get(*i).map(|have| have.iter().any(|k| names.get(*k as usize).map(|n| n.as_ref() == x).unwrap_or(false))).unwrap_or(false))))).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::PF_FILTER()).items(split(copy::PF_SERVICES())).value(Prop::bind(move || want.with(|w| w.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| want.set(v.clone()))
                )
                .child(
                    scatter_chart().label(copy::PF_MAP()).series(split(copy::PF_SERIES())).units(split(copy::PF_UNITS()))
                        .points(Prop::bind(move || { let k = keep(); props.places.with(|p| k.iter().filter_map(|i| p.get(*i).map(|xy| vec![0.0, xy.first().copied().unwrap_or(0.0), xy.get(1).copied().unwrap_or(0.0), 2.0])).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { PharmacyLocatorVariant::Bubble => ScatterChartVariant::Bubble, PharmacyLocatorVariant::Scatter => ScatterChartVariant::Scatter }))
                )
                .child(
                    card_grid().label(copy::PF_LIST())
                        .titles(Prop::bind(move || { let k = keep(); props.pharmacies.with(|p| k.iter().map(|i| p[*i].clone()).collect::<Vec<_>>()) }))
                        .meta(Prop::bind(move || { let k = keep(); props.lines.with(|l| k.iter().map(|i| l.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(PharmacyLocatorEvent::Open(*at as u32)) } })
                )
        })
    })
}
