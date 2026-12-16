//! 0532 CheckoutPaymentSheet: the checkout sheet: the order's subtotal, tax and total, the method picked as cards, paid with a key that shows it is working. (compose e926d1c2)

use ely_nsh_base::{DescriptionListVariant, DrawerVariant, LoadingButtonVariant, RadioGroupVariant, Size, description_list, drawer, loading_button, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CheckoutPaymentSheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CheckoutPaymentSheetProps {
    /// Whether the sheet is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Subtotal, tax and total, as the caller writes them.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The payment methods.
    #[prop(default)]
    pub methods: Prop<Vec<SharedString>>,
    /// A line under each method.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Up from the bottom or in from the side.
    #[prop(default)]
    pub variant: Prop<CheckoutPaymentSheetVariant>,
}

/// The looks of [`CheckoutPaymentSheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckoutPaymentSheetVariant {
    /// A sheet from the bottom.
    #[default]
    Bottom,
    /// A panel from the right.
    Right,
}

/// What a [`CheckoutPaymentSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckoutPaymentSheetEvent {
    /// Paying was asked for.
    #[args(method)]
    Pay(u32),
    /// The sheet was closed.
    Close,
}

/// the checkout sheet: the order's subtotal, tax and total, the method picked as cards, paid with a key that shows it is working.
#[component]
pub fn CheckoutPaymentSheet(props: CheckoutPaymentSheetProps, cx: Scope<CheckoutPaymentSheetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            let busy = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            drawer().open(props.open).title(copy::CK_TITLE()).close(copy::CK_CLOSE()).grabber(copy::CK_GRAB())
                .variant(Prop::bind(move || match props.variant.get() { CheckoutPaymentSheetVariant::Bottom => DrawerVariant::Bottom, CheckoutPaymentSheetVariant::Right => DrawerVariant::Right }))
                .on_close(move || cx.emit(CheckoutPaymentSheetEvent::Close))
                .child(
                    description_list().title(copy::CK_ORDER()).terms(split(copy::CK_LINES())).details(props.lines).variant(DescriptionListVariant::Rows)
                )
                .child(
                    radio_group().label(copy::CK_METHOD()).items(props.methods).hints(props.details).value(Prop::bind(move || method.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| method.set(*i))
                )
                .child(
                    loading_button().label(copy::CK_PAY()).variant(LoadingButtonVariant::Primary).size(Size::Large).loading(Prop::bind(move || busy.get()))
                        .on_press(move || { busy.set(true); cx.emit(CheckoutPaymentSheetEvent::Pay(method.get())) })
                )
        })
    })
}
