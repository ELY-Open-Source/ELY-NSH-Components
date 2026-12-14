//! 0385 OrderConfirmSheet: the order's terms on a bottom sheet for a last look; holding the send key sends it, cancel or a swipe down drops it. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, DrawerVariant, HoldButtonVariant, StackVariant, button, callout, description_list, drawer, hold_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderConfirmSheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderConfirmSheetProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Each term's value, in the sheet's order: symbol, side, type, quantity, price, total.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// A caution to show above the send key; none when empty.
    #[prop(default)]
    pub warning: Prop<SharedString>,
    /// Bottom sheet or side panel.
    #[prop(default)]
    pub variant: Prop<OrderConfirmSheetVariant>,
}

/// The looks of [`OrderConfirmSheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderConfirmSheetVariant {
    /// A sheet from the bottom.
    #[default]
    Bottom,
    /// A panel from the right.
    Right,
}

/// What a [`OrderConfirmSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderConfirmSheetEvent {
    /// The send key was held through.
    Confirm,
    /// It was cancelled or swiped away.
    Close,
}

/// the order's terms on a bottom sheet for a last look; holding the send key sends it, cancel or a swipe down drops it.
#[component]
pub fn OrderConfirmSheet(props: OrderConfirmSheetProps, cx: Scope<OrderConfirmSheetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            drawer().open(props.open).title(copy::CS_TITLE()).close(copy::CS_CLOSE()).grabber(copy::CS_GRABBER())
                .variant(Prop::bind(move || match props.variant.get() { OrderConfirmSheetVariant::Bottom => DrawerVariant::Bottom, OrderConfirmSheetVariant::Right => DrawerVariant::Right }))
                .on_close(move || cx.emit(OrderConfirmSheetEvent::Close))
                .child(
                    description_list().title(copy::CS_TERMS()).terms(split(copy::CS_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    callout().title(copy::CS_CAUTION()).body(props.warning).variant(CalloutVariant::Warning)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CS_CANCEL()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(OrderConfirmSheetEvent::Close))
                        )
                        .child(
                            hold_button().label(copy::CS_SEND()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(OrderConfirmSheetEvent::Confirm))
                        )
                )
        })
    })
}
