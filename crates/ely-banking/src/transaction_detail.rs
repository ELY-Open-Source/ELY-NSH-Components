//! 0478 TransactionDetail: one transaction: the merchant's mark and the signed amount, its terms listed, the reference copyable, split or dispute one press away. (compose e926d1c2)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CopyButtonVariant, DescriptionListVariant, HeadingVariant, NumberDisplayVariant, PanelVariant, Size, StackVariant, avatar, button, copy_button, description_list, heading, number_display, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransactionDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransactionDetailProps {
    /// Who was paid or who paid.
    #[prop(default)]
    pub merchant: Prop<SharedString>,
    /// The signed amount.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Date, category, method, reference and status, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<TransactionDetailVariant>,
}

/// The looks of [`TransactionDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransactionDetailVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// What a [`TransactionDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransactionDetailEvent {
    /// Splitting was asked for.
    Split,
    /// A dispute was asked for.
    Dispute,
}

/// one transaction: the merchant's mark and the signed amount, its terms listed, the reference copyable, split or dispute one press away.
#[component]
pub fn TransactionDetail(props: TransactionDetailProps, cx: Scope<TransactionDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::TD_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { TransactionDetailVariant::Ruled => PanelVariant::Ruled, TransactionDetailVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.merchant).variant(AvatarVariant::Square).size(Size::Large)
                        )
                        .child(
                            heading().text(props.merchant).variant(HeadingVariant::Title)
                        )
                )
                .child(
                    number_display().value(props.amount).decimals(2).label(copy::TD_AMOUNT()).unit(props.currency).variant(NumberDisplayVariant::Delta)
                )
                .child(
                    description_list().title(copy::TD_TERMS()).terms(split(copy::TD_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            copy_button().value(Prop::bind(move || props.terms.with(|t| t.get(3).cloned().unwrap_or_default()))).label(copy::TD_COPY_REF()).variant(CopyButtonVariant::Outline)
                        )
                        .child(
                            button().label(copy::TD_SPLIT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(TransactionDetailEvent::Split))
                        )
                        .child(
                            button().label(copy::TD_DISPUTE()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(TransactionDetailEvent::Dispute))
                        )
                )
        })
    })
}
