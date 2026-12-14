//! 2336 ScadaSummary: the SCADA overview: fleet totals, a view per technology with its count, and each site with output, availability and alarms, to open. (compose df1b3680)

use ely_nsh_base::{KpiStripVariant, SegmentedNavVariant, Size, StackVariant, data_table, kpi_strip, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScadaSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScadaSummaryProps {
    /// Output, capacity, availability and active alarms.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// Sites of each technology.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The technology shown.
    #[prop(default)]
    pub view: Prop<u32>,
    /// Each site shown: name, output, availability and alarms.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A strip or open.
    #[prop(default)]
    pub variant: Prop<ScadaSummaryVariant>,
}

/// The looks of [`ScadaSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScadaSummaryVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open.
    Open,
}

/// What a [`ScadaSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScadaSummaryEvent {
    /// The view changed.
    #[args(view)]
    View(u32),
    /// A site was opened.
    #[args(site)]
    Open(u32),
}

/// the SCADA overview: fleet totals, a view per technology with its count, and each site with output, availability and alarms, to open.
#[component]
pub fn ScadaSummary(props: ScadaSummaryProps, cx: Scope<ScadaSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::SC_TOTALS()).items(split(copy::SC_ITEMS())).values(props.totals).variant(KpiStripVariant::Ink)
                )
                .child(
                    segmented_nav().label(copy::SC_VIEWS()).items(split(copy::SC_TECH())).counts(props.counts).current(props.view)
                        .variant(Prop::bind(move || match props.variant.get() { ScadaSummaryVariant::Strip => SegmentedNavVariant::Strip, ScadaSummaryVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| cx.emit(ScadaSummaryEvent::View(*i)))
                )
                .child(
                    data_table().label(copy::SC_SITES()).columns(split(copy::SC_COLUMNS())).rows(props.rows).empty(copy::SC_EMPTY()).sort(copy::SC_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ScadaSummaryEvent::Open(*i)))
                )
        })
    })
}
