//! 2398 MudLog: the mud log: total gas down the hole, and each depth interval with its rock, gas and shows, to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, Size, SparklineVariant, StackVariant, data_table, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MudLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MudLogProps {
    /// Total gas at each interval, top first.
    #[prop(default)]
    pub gas: Prop<Vec<f64>>,
    /// Each interval: depths, lithology, gas and shows.
    #[prop(default)]
    pub intervals: Prop<Vec<Vec<SharedString>>>,
    /// A ledger or an outline.
    #[prop(default)]
    pub variant: Prop<MudLogVariant>,
}

/// The looks of [`MudLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MudLogVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// An outline.
    Outline,
}

/// What a [`MudLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MudLogEvent {
    /// An interval was opened.
    #[args(interval)]
    Open(u32),
}

/// the mud log: total gas down the hole, and each depth interval with its rock, gas and shows, to open.
#[component]
pub fn MudLog(props: MudLogProps, cx: Scope<MudLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    sparkline().label(copy::ML_GAS()).values(props.gas).unit(copy::ML_UNITS()).variant(SparklineVariant::Line).size(Size::Large)
                )
                .child(
                    data_table().label(copy::ML_TITLE()).columns(split(copy::ML_COLUMNS())).rows(props.intervals).empty(copy::ML_EMPTY()).sort(copy::ML_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MudLogVariant::Ledger => DataTableVariant::Ledger, MudLogVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(MudLogEvent::Open(*i)))
                )
        })
    })
}
