//! 0364 MarketIndexStrip: the main indices in a strip with their sparklines, one region at a time on a segmented switch. (compose b5d59089)

use ely_nsh_base::{KpiStripVariant, Size, StackVariant, kpi_strip, segmented_control, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarketIndexStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarketIndexStripProps {
    /// Per region: index names, then their levels, as `name|level|change`.
    #[prop(default)]
    pub regions: Prop<Vec<Vec<SharedString>>>,
    /// Per index of the shown region, its intraday line.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f64>>>,
    /// The region shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Strip or ink.
    #[prop(default)]
    pub variant: Prop<MarketIndexStripVariant>,
    /// The switch size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MarketIndexStrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarketIndexStripVariant {
    /// A ruled strip.
    #[default]
    Strip,
    /// An inverted strip.
    Ink,
}

/// What a [`MarketIndexStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarketIndexStripEvent {
    /// Another region was chosen.
    #[args(index)]
    Region(u32),
}

/// the main indices in a strip with their sparklines, one region at a time on a segmented switch.
#[component]
pub fn MarketIndexStrip(props: MarketIndexStripProps, cx: Scope<MarketIndexStripEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let region = signal(0u32);
            effect(move || region.set(props.value.get()));
            let field = move |k: usize| props.regions.with(|r| r.get(region.get() as usize).map(|row| row.iter().map(|cell| SharedString::from(cell.split('|').nth(k).unwrap_or_default().to_owned())).collect::<Vec<_>>()).unwrap_or_default());
            let names: Vec<SharedString> = [copy::MI_US(), copy::MI_EUROPE(), copy::MI_ASIA()].map(SharedString::from).to_vec();
            let lines = dynamic(move || props.trends.get().into_iter().map(|t| sparkline().label(copy::MI_TREND()).values(t).size(Size::Small)).collect::<Vec<_>>());
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    segmented_control().label(copy::MI_REGION()).items(names).value(Prop::bind(move || region.get())).size(props.size)
                        .on_change(move |i: &u32| { region.set(*i); cx.emit(MarketIndexStripEvent::Region(*i)); })
                )
                .child(
                    kpi_strip().label(copy::MI_TITLE()).items(Prop::bind(move || field(0)))
                        .values(Prop::bind(move || field(1).into_iter().zip(field(2)).map(|(l, c)| SharedString::from(format!("{l} {c}"))).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { MarketIndexStripVariant::Strip => KpiStripVariant::Strip, MarketIndexStripVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row).size(Size::Small)
                        .child(lines)
                )
        })
    })
}
