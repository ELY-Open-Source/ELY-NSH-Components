//! 0716 RateCompareTable: carriers' rates side by side: price, transit days and cover per carrier in columns, the best value tagged; the carrier pressed is named under the table and booked with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, ComparisonVariant, MonoReadoutVariant, StackVariant, button, comparison, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RateCompareTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RateCompareTableProps {
    /// The carriers compared.
    #[prop(default)]
    pub carriers: Prop<Vec<SharedString>>,
    /// What they are compared on.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// Each feature's value per carrier.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The carrier tagged best value.
    #[prop(default)]
    pub best: Prop<SharedString>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<RateCompareTableVariant>,
}

/// The looks of [`RateCompareTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RateCompareTableVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`RateCompareTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RateCompareTableEvent {
    /// The picked carrier was booked.
    #[args(carrier)]
    Book(u32),
}

/// carriers' rates side by side: price, transit days and cover per carrier in columns, the best value tagged; the carrier pressed is named under the table and booked with a key.
#[component]
pub fn RateCompareTable(props: RateCompareTableProps, cx: Scope<RateCompareTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    comparison().label(copy::RC_LABEL()).products(props.carriers).features(props.features).values(props.values).recommended(props.best).pick(Prop::bind(move || pick.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RateCompareTableVariant::Table => ComparisonVariant::Table, RateCompareTableVariant::Columns => ComparisonVariant::Columns }))
                        .on_select(move |i: &u32| pick.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::RC_PICKED()).value(Prop::bind(move || props.carriers.with(|c| c.get(pick.get() as usize).cloned().unwrap_or_default()))).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            button().label(copy::RC_BOOK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RateCompareTableEvent::Book(pick.get())))
                        )
                )
        })
    })
}
