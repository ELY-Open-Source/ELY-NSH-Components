//! 0388 FillNotification: a fill announced as a toast with its price and size, the order one press away. (compose b5d59089)

use ely_nsh_base::{ToastVariant, toast};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FillNotification`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FillNotificationProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Side, quantity, symbol and price, as the caller writes them.
    #[prop(default)]
    pub fill: Prop<Vec<SharedString>>,
    /// Ink, outline or snackbar.
    #[prop(default)]
    pub variant: Prop<FillNotificationVariant>,
}

/// The looks of [`FillNotification`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FillNotificationVariant {
    /// An inverted toast.
    #[default]
    Ink,
    /// An outlined toast.
    Outline,
    /// A snackbar along the bottom.
    Snack,
}

/// What a [`FillNotification`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FillNotificationEvent {
    /// The order was asked for.
    View,
    /// It was dismissed or timed out.
    Close,
}

/// a fill announced as a toast with its price and size, the order one press away.
#[component]
pub fn FillNotification(props: FillNotificationProps, cx: Scope<FillNotificationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let field = move |i: usize| props.fill.with(|f| f.get(i).cloned().unwrap_or_default());
            toast().open(props.open).title(copy::FN_TITLE()).action(copy::FN_VIEW()).dismiss(copy::FN_DISMISS())
                .body(Prop::bind(move || SharedString::from(copy::FN_BODY().replace("{side}", &field(0)).replace("{qty}", &field(1)).replace("{symbol}", &field(2)).replace("{price}", &field(3)))))
                .variant(Prop::bind(move || match props.variant.get() { FillNotificationVariant::Ink => ToastVariant::Ink, FillNotificationVariant::Outline => ToastVariant::Outline, FillNotificationVariant::Snack => ToastVariant::Snack }))
                .on_action(move || cx.emit(FillNotificationEvent::View))
                .on_close(move || cx.emit(FillNotificationEvent::Close))
        })
    })
}
