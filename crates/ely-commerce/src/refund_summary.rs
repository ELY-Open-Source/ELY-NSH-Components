//! 0654 RefundSummary: what comes back for a return: the items, shipping and any restocking fee as rows, the refund large, where it lands and how far along it is. (compose bb3b4726)

use ely_nsh_base::{DescriptionListVariant, PanelVariant, Size, TextVariant, description_list, number_display, panel, step_indicator, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RefundSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RefundSummaryProps {
    /// Items, shipping back and the restocking fee.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// Requested, received or refunded.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Where the refund lands.
    #[prop(default)]
    pub method: Prop<SharedString>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<RefundSummaryVariant>,
}

/// The looks of [`RefundSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RefundSummaryVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// what comes back for a return: the items, shipping and any restocking fee as rows, the refund large, where it lands and how far along it is.
#[component]
pub fn RefundSummary(props: RefundSummaryProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |i: usize| props.amounts.with(|a| a.get(i).copied().unwrap_or_default());
            panel().title(copy::RF_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    step_indicator().items(split(copy::RF_STAGES())).value(props.stage).step_label(copy::RF_STEP()).complete(copy::RF_DONE()).current(copy::RF_NOW()).upcoming(copy::RF_NEXT()).size(Size::Small)
                )
                .child(
                    description_list().title(copy::RF_BREAKDOWN()).terms(split(copy::RF_TERMS()))
                        .details(Prop::bind(move || vec![SharedString::from(format!("{:.2}", at(0))), SharedString::from(format!("{:.2}", at(1))), SharedString::from(format!("-{:.2}", at(2)))]))
                        .variant(Prop::bind(move || match props.variant.get() { RefundSummaryVariant::Rows => DescriptionListVariant::Rows, RefundSummaryVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    number_display().label(copy::RF_TOTAL()).value(Prop::bind(move || at(0) + at(1) - at(2))).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::RF_TO().replace("{method}", &props.method.get()))))
                )
        })
    })
}
