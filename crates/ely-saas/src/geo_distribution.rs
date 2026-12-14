//! 1081 GeoDistribution: where users are: countries as tiles sized by their count, or the same as a ranked table, switched by a strip. (compose 3f0af7ff)

use ely_nsh_base::{Size, StackVariant, TreemapVariant, data_table, segmented_control, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GeoDistribution`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GeoDistributionProps {
    /// The countries or regions.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Each one's count.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// What is counted.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<GeoDistributionVariant>,
}

/// The looks of [`GeoDistribution`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GeoDistributionVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`GeoDistribution`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GeoDistributionEvent {
    /// A region's row was chosen.
    #[args(region)]
    Select(u32),
}

/// where users are: countries as tiles sized by their count, or the same as a ranked table, switched by a strip.
#[component]
pub fn GeoDistribution(props: GeoDistributionProps, cx: Scope<GeoDistributionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let view = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = move || { let v = props.values.get(); let mut o = (0..v.len()).collect::<Vec<_>>(); o.sort_by(|a, b| v[*b].total_cmp(&v[*a])); o };
            let body = dynamic(move || if view.get() == 0 {
                treemap().label(copy::GD_LABEL()).items(props.regions.get()).values(props.values.get()).unit(props.unit.get())
                    .variant(match props.variant.get() { GeoDistributionVariant::Tiles => TreemapVariant::Tiles, GeoDistributionVariant::Outline => TreemapVariant::Outline }).into_element()
            } else {
                data_table().label(copy::GD_LABEL()).columns(split(copy::GD_COLUMNS())).empty(copy::GD_EMPTY()).sort(copy::GD_SORT()).size(Size::Small)
                    .rows(order().into_iter().map(|i| vec![props.regions.with(|r| r.get(i).cloned().unwrap_or_default()), SharedString::from(format!("{:.0} {}", props.values.with(|v| v[i]), props.unit.get()))]).collect::<Vec<_>>())
                    .on_select(move |i: &u32| { if let Some(at) = order().get(*i as usize) { cx.emit(GeoDistributionEvent::Select(*at as u32)) } }).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::GD_VIEW()).items(split(copy::GD_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small).on_change(move |i: &u32| view.set(*i))
                )
                .child(
                    body
                )
        })
    })
}
