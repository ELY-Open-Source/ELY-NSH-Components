//! 0482 UpcomingBills: bills on a rail in due order, the picked one opened with its amount and paid with one key. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, PanelVariant, TimelineVariant, button, panel, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UpcomingBills`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UpcomingBillsProps {
    /// Each bill's payee.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each bill's due date, as the caller writes it.
    #[prop(default)]
    pub dues: Prop<Vec<SharedString>>,
    /// Each bill's amount, as the caller writes it.
    #[prop(default)]
    pub amounts: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<UpcomingBillsVariant>,
}

/// The looks of [`UpcomingBills`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UpcomingBillsVariant {
    /// Stops on a rail.
    #[default]
    Rail,
    /// Ruled rows.
    Ledger,
}

/// What a [`UpcomingBills`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UpcomingBillsEvent {
    /// Paying a bill was asked for.
    #[args(index)]
    Pay(u32),
}

/// bills on a rail in due order, the picked one opened with its amount and paid with one key.
#[component]
pub fn UpcomingBills(props: UpcomingBillsProps, cx: Scope<UpcomingBillsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            panel().title(copy::UB_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    timeline().label(copy::UB_TITLE()).events(props.names).times(props.dues).details(props.amounts).now(copy::UB_NEXT()).current(Prop::bind(move || picked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { UpcomingBillsVariant::Rail => TimelineVariant::Rail, UpcomingBillsVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| picked.set(*i))
                )
                .child(
                    button().label(copy::UB_PAY()).variant(ButtonVariant::Primary)
                        .on_press(move || cx.emit(UpcomingBillsEvent::Pay(picked.get())))
                )
        })
    })
}
