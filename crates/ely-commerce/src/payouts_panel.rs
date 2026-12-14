//! 0700 PayoutsPanel: what the shop is owed: the balance and next payout, payouts by month as bars, past payouts as a table, and a key to pay out now. (compose bb3b4726)

use ely_nsh_base::{BarChartVariant, ButtonVariant, DataTableVariant, PanelVariant, Size, StackVariant, TextVariant, bar_chart, button, data_table, number_display, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PayoutsPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PayoutsPanelProps {
    /// The balance held.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// When the next payout is.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// The months charted.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Each month's payouts.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// Past payouts: date, amount, account, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or ledger table.
    #[prop(default)]
    pub variant: Prop<PayoutsPanelVariant>,
}

/// The looks of [`PayoutsPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PayoutsPanelVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A ledger table.
    Ledger,
}

/// What a [`PayoutsPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PayoutsPanelEvent {
    /// Paying out now was asked for.
    Withdraw,
}

/// what the shop is owed: the balance and next payout, payouts by month as bars, past payouts as a table, and a key to pay out now.
#[component]
pub fn PayoutsPanel(props: PayoutsPanelProps, cx: Scope<PayoutsPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PY_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::PY_BALANCE()).value(props.balance).decimals(2).unit(props.currency).size(Size::Large)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::PY_NEXT().replace("{when}", &props.next.get()))))
                        )
                )
                .child(
                    bar_chart().label(copy::PY_CHART()).series(split(copy::PY_SERIES())).values(Prop::bind(move || vec![props.amounts.get()])).categories(props.months).unit(props.currency).variant(BarChartVariant::Grouped)
                )
                .child(
                    data_table().label(copy::PY_HISTORY()).columns(split(copy::PY_COLUMNS())).rows(props.rows).empty(copy::PY_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PayoutsPanelVariant::Outline => DataTableVariant::Outline, PayoutsPanelVariant::Ledger => DataTableVariant::Ledger }))
                )
                .child(
                    button().label(copy::PY_WITHDRAW()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.balance.get() <= 0.0)).on_press(move || cx.emit(PayoutsPanelEvent::Withdraw))
                )
        })
    })
}
