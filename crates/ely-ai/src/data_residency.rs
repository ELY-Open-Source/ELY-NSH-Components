//! 2633 DataResidency: where data is kept: the region to pick with its latency, where storage, processing and backups then sit, and a note on what moves. (compose 56501100)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, RadioGroupVariant, StackVariant, callout, description_list, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataResidency`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataResidencyProps {
    /// The regions.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Each region's latency.
    #[prop(default)]
    pub latencies: Prop<Vec<SharedString>>,
    /// The region picked.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Where storage, processing and backups sit.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<DataResidencyVariant>,
}

/// The looks of [`DataResidency`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataResidencyVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`DataResidency`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataResidencyEvent {
    /// A region was picked.
    #[args(region)]
    Change(u32),
}

/// where data is kept: the region to pick with its latency, where storage, processing and backups then sit, and a note on what moves.
#[component]
pub fn DataResidency(props: DataResidencyProps, cx: Scope<DataResidencyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::DR_REGION()).items(props.regions).meta(props.latencies).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { DataResidencyVariant::Card => RadioGroupVariant::Card, DataResidencyVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| cx.emit(DataResidencyEvent::Change(*i)))
                )
                .child(
                    description_list().title(copy::DR_WHERE()).terms(split(copy::DR_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    callout().title(copy::DR_NOTE()).body(copy::DR_NOTE_BODY()).variant(CalloutVariant::Note)
                )
        })
    })
}
