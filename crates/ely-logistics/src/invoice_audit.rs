//! 0803 InvoiceAudit: an invoice checked against the contract: billed and contracted per charge with the difference, the overcharge totalled and called out, approved or disputed. (compose ad5a89da)

use ely_nsh_base::{ButtonGroupVariant, CalloutVariant, DataTableVariant, PanelVariant, Size, button_group, callout, data_table, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InvoiceAudit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InvoiceAuditProps {
    /// The invoice.
    #[prop(default)]
    pub invoice: Prop<SharedString>,
    /// The charges.
    #[prop(default)]
    pub charges: Prop<Vec<SharedString>>,
    /// What was billed for each.
    #[prop(default)]
    pub billed: Prop<Vec<f64>>,
    /// What the contract allows for each.
    #[prop(default)]
    pub contracted: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Outlined or solid keys.
    #[prop(default)]
    pub variant: Prop<InvoiceAuditVariant>,
}

/// The looks of [`InvoiceAudit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InvoiceAuditVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Primary,
}

/// What a [`InvoiceAudit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InvoiceAuditEvent {
    /// The invoice was approved.
    Approve,
    /// The invoice was disputed.
    #[args(overcharge)]
    Dispute(f64),
}

/// an invoice checked against the contract: billed and contracted per charge with the difference, the overcharge totalled and called out, approved or disputed.
#[component]
pub fn InvoiceAudit(props: InvoiceAuditProps, cx: Scope<InvoiceAuditEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let get = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or_default();
            let over = move || props.billed.with(|b| props.contracted.with(|c| (0..b.len()).map(|i| (get(b, i) - get(c, i)).max(0.0)).sum::<f64>()));
            let rows = move || props.charges.with(|n| props.billed.with(|b| props.contracted.with(|c| n.iter().enumerate().map(|(i, name)|
                vec![name.clone(), SharedString::from(format!("{:.2}", get(b, i))), SharedString::from(format!("{:.2}", get(c, i))), SharedString::from(format!("{:+.2}", get(b, i) - get(c, i)))]).collect::<Vec<_>>())));
            let flagged = dynamic(move || if over() > 0.0 { callout().title(copy::AU_OVER()).body(SharedString::from(copy::AU_OVER_BODY().replace("{amount}", &format!("{:.2} {}", over(), props.currency.get())))).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            panel().title(props.invoice).meta(copy::AU_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    data_table().label(copy::AU_LINES()).columns(split(copy::AU_COLUMNS())).rows(Prop::bind(rows)).empty(copy::AU_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                )
                .child(
                    flagged
                )
                .child(
                    button_group().label(copy::AU_ACTIONS()).items(split(copy::AU_ACTION_NAMES()))
                        .variant(Prop::bind(move || match props.variant.get() { InvoiceAuditVariant::Outline => ButtonGroupVariant::Outline, InvoiceAuditVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { InvoiceAuditEvent::Approve } else { InvoiceAuditEvent::Dispute(over()) }))
                )
        })
    })
}
