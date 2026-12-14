//! 1802 CancellationPolicy: what cancelling costs: each deadline with the refund before it, how much comes back if cancelled now on a ring, and a cancel that asks first. (compose f117ead0)

use ely_nsh_base::{DescriptionListVariant, InlineConfirmVariant, ProgressRingVariant, StackVariant, description_list, inline_confirm, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CancellationPolicy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CancellationPolicyProps {
    /// The deadlines.
    #[prop(default)]
    pub deadlines: Prop<Vec<SharedString>>,
    /// The refund before each, as shown.
    #[prop(default)]
    pub refunds: Prop<Vec<SharedString>>,
    /// The share refunded if cancelled now, 0 to 100.
    #[prop(default)]
    pub now: Prop<f64>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<CancellationPolicyVariant>,
}

/// The looks of [`CancellationPolicy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CancellationPolicyVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`CancellationPolicy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CancellationPolicyEvent {
    /// The cancel was confirmed.
    Cancel,
}

/// what cancelling costs: each deadline with the refund before it, how much comes back if cancelled now on a ring, and a cancel that asks first.
#[component]
pub fn CancellationPolicy(props: CancellationPolicyProps, cx: Scope<CancellationPolicyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::CP_TITLE()).terms(props.deadlines).details(props.refunds)
                        .variant(Prop::bind(move || match props.variant.get() { CancellationPolicyVariant::Rows => DescriptionListVariant::Rows, CancellationPolicyVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::CP_NOW()).value(props.now).format(copy::CP_NOW_READ()).variant(ProgressRingVariant::Segments)
                        )
                        .child(
                            inline_confirm().action(copy::CP_CANCEL()).prompt(copy::CP_SURE()).confirm(copy::CP_YES()).cancel(copy::CP_KEEP()).done(copy::CP_DONE()).variant(InlineConfirmVariant::Danger)
                                .on_confirm(move || cx.emit(CancellationPolicyEvent::Cancel))
                        )
                )
        })
    })
}
