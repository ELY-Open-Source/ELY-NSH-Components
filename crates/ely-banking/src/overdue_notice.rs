//! 0564 OverdueNotice: a payment overdue: the days late in a segment window beside the amount, the late fee in a red alert, paid now or moved to a plan. (compose e926d1c2)

use ely_nsh_base::{AlertVariant, ButtonVariant, LinkVariant, PanelVariant, SegmentDisplayVariant, StackVariant, alert, button, link, number_display, panel, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OverdueNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OverdueNoticeProps {
    /// Days past due.
    #[prop(default)]
    pub days: Prop<u32>,
    /// The amount overdue.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// The late fee, as the caller writes it.
    #[prop(default)]
    pub fee: Prop<SharedString>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ink or inset panel.
    #[prop(default)]
    pub variant: Prop<OverdueNoticeVariant>,
}

/// The looks of [`OverdueNotice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OverdueNoticeVariant {
    /// An inverted panel.
    #[default]
    Ink,
    /// An inset panel.
    Inset,
}

/// What a [`OverdueNotice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OverdueNoticeEvent {
    /// Paying now was asked for.
    Pay,
    /// A payment plan was asked for.
    Plan,
}

/// a payment overdue: the days late in a segment window beside the amount, the late fee in a red alert, paid now or moved to a plan.
#[component]
pub fn OverdueNotice(props: OverdueNoticeProps, cx: Scope<OverdueNoticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::OD_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { OverdueNoticeVariant::Ink => PanelVariant::Ink, OverdueNoticeVariant::Inset => PanelVariant::Inset }))
                .child(
                    alert().title(copy::OD_ALERT()).variant(AlertVariant::Danger).body(Prop::bind(move || SharedString::from(copy::OD_FEE().replace("{fee}", &props.fee.get()))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::OD_DAYS()).unit(copy::OD_DAYS_UNIT()).places(3).value(Prop::bind(move || SharedString::from(props.days.get().to_string()))).variant(SegmentDisplayVariant::Led)
                        )
                        .child(
                            number_display().value(props.amount).decimals(2).label(copy::OD_AMOUNT()).unit(props.currency)
                        )
                )
                .child(
                    button().label(copy::OD_PAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(OverdueNoticeEvent::Pay))
                )
                .child(
                    link().text(copy::OD_PLAN()).variant(LinkVariant::Inline).on_press(move || cx.emit(OverdueNoticeEvent::Plan))
                )
        })
    })
}
