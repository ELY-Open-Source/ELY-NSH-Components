//! 0505 QrReceiveCode: a code to be paid by: the account in a QR code that takes the typed amount along, its link copyable and shareable. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, NumberFieldVariant, NumberRange, PanelVariant, QrCodeVariant, Size, StackVariant, button, copy_button, number_field, panel, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QrReceiveCode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QrReceiveCodeProps {
    /// The account the code pays into.
    #[prop(default)]
    pub account: Prop<SharedString>,
    /// The holder's name, under the code.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Ink or accent code.
    #[prop(default)]
    pub variant: Prop<QrReceiveCodeVariant>,
    /// The code's side.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`QrReceiveCode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QrReceiveCodeVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`QrReceiveCode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QrReceiveCodeEvent {
    /// Sharing the link was asked for.
    #[args(link)]
    Share(String),
}

/// a code to be paid by: the account in a QR code that takes the typed amount along, its link copyable and shareable.
#[component]
pub fn QrReceiveCode(props: QrReceiveCodeProps, cx: Scope<QrReceiveCodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            let target = move || SharedString::from(if amount.get() > 0.0 { format!("{}?amount={:.2}", props.account.get(), amount.get()) } else { props.account.get().to_string() });
            panel().title(copy::QR_TITLE()).variant(PanelVariant::Inset)
                .child(
                    qr_code().value(Prop::bind(target)).label(copy::QR_CODE()).caption(props.name).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { QrReceiveCodeVariant::Ink => QrCodeVariant::Ink, QrReceiveCodeVariant::Accent => QrCodeVariant::Accent }))
                )
                .child(
                    number_field().label(copy::QR_AMOUNT()).hint(copy::QR_AMOUNT_HINT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            copy_button().value(Prop::bind(target)).label(copy::QR_COPY()).variant(CopyButtonVariant::Outline)
                        )
                        .child(
                            button().label(copy::QR_SHARE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(QrReceiveCodeEvent::Share(target().to_string())))
                        )
                )
        })
    })
}
