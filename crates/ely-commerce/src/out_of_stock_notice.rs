//! 0642 OutOfStockNotice: a product that has run out: a warning, an email box to be told when it is back, a thanks once asked, and a link to similar products. (compose bb3b4726)

use ely_nsh_base::{AlertVariant, ButtonVariant, StackVariant, TextFieldVariant, alert, button, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutOfStockNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutOfStockNoticeProps {
    /// The product.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The email to start with.
    #[prop(default)]
    pub email: Prop<SharedString>,
    /// A warning or danger alert.
    #[prop(default)]
    pub variant: Prop<OutOfStockNoticeVariant>,
}

/// The looks of [`OutOfStockNotice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutOfStockNoticeVariant {
    /// A warning.
    #[default]
    Warning,
    /// A danger alert.
    Danger,
}

/// What a [`OutOfStockNotice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutOfStockNoticeEvent {
    /// A back-in-stock email was asked for.
    #[args(email)]
    Notify(String),
    /// Similar products were asked for.
    Similar,
}

/// a product that has run out: a warning, an email box to be told when it is back, a thanks once asked, and a link to similar products.
#[component]
pub fn OutOfStockNotice(props: OutOfStockNoticeProps, cx: Scope<OutOfStockNoticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(String::new());
            effect(move || email.set(props.email.get().to_string()));
            let asked = signal(false);
            let form = dynamic(move || if asked.get() {
                alert().title(copy::OS_ASKED()).body(SharedString::from(copy::OS_ASKED_BODY().replace("{email}", &email.get()))).variant(AlertVariant::Success).into_element()
            } else {
                stack().variant(StackVariant::Row)
                    .child(text_field().label(copy::OS_EMAIL()).variant(TextFieldVariant::Email).value(email.get()).on_change(move |v: &String| email.set(v.clone())))
                    .child(button().label(copy::OS_NOTIFY()).variant(ButtonVariant::Primary).on_press(move || { asked.set(true); cx.emit(OutOfStockNoticeEvent::Notify(email.get())) }))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::OS_TITLE()).body(Prop::bind(move || SharedString::from(copy::OS_BODY().replace("{product}", &props.product.get())))).action(copy::OS_SIMILAR())
                        .variant(Prop::bind(move || match props.variant.get() { OutOfStockNoticeVariant::Warning => AlertVariant::Warning, OutOfStockNoticeVariant::Danger => AlertVariant::Danger }))
                        .on_action(move || cx.emit(OutOfStockNoticeEvent::Similar))
                )
                .child(
                    form
                )
        })
    })
}
