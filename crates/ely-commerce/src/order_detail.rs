//! 0648 OrderDetail: everything about one order: its facts as pairs, its lines as a table, and what has happened to it as a timeline; a help key at the foot. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, DataTableVariant, DescriptionListVariant, Size, StackVariant, TimelineVariant, button, data_table, description_list, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderDetailProps {
    /// Order number, placed, payment and address.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each line: product, quantity, amount.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// What happened, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A rail or ledger timeline.
    #[prop(default)]
    pub variant: Prop<OrderDetailVariant>,
}

/// The looks of [`OrderDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderDetailVariant {
    /// A rail timeline.
    #[default]
    Rail,
    /// A ledger timeline.
    Ledger,
}

/// What a [`OrderDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderDetailEvent {
    /// Help with the order was asked for.
    Help,
}

/// everything about one order: its facts as pairs, its lines as a table, and what has happened to it as a timeline; a help key at the foot.
#[component]
pub fn OrderDetail(props: OrderDetailProps, cx: Scope<OrderDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::OD_TITLE()).terms(split(copy::OD_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::OD_ITEMS()).columns(split(copy::OD_COLUMNS())).rows(props.rows).empty(copy::OD_EMPTY()).variant(DataTableVariant::Outline).size(Size::Small)
                )
                .child(
                    timeline().label(copy::OD_HISTORY()).events(props.events).times(props.times).now(copy::OD_NOW())
                        .current(Prop::bind(move || props.events.with(|e| e.len().saturating_sub(1) as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { OrderDetailVariant::Rail => TimelineVariant::Rail, OrderDetailVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    button().label(copy::OD_HELP()).variant(ButtonVariant::Outline).on_press(move || cx.emit(OrderDetailEvent::Help))
                )
        })
    })
}
