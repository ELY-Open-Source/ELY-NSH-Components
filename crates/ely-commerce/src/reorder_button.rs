//! 0656 ReorderButton: buying an order again in one press, with a menu to look it over first, and a toast saying how many lines went into the cart. (compose bb3b4726)

use ely_nsh_base::{Size, SplitButtonVariant, StackVariant, ToastVariant, split_button, stack, toast};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReorderButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReorderButtonProps {
    /// How many lines the order had.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Outlined, solid or accent key.
    #[prop(default)]
    pub variant: Prop<ReorderButtonVariant>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ReorderButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReorderButtonVariant {
    /// An outlined key.
    #[default]
    Outline,
    /// A solid key.
    Primary,
    /// An accent key.
    Accent,
}

/// What a [`ReorderButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReorderButtonEvent {
    /// The order was put back in the cart.
    Reorder,
    /// Looking it over first was asked for.
    Review,
}

/// buying an order again in one press, with a menu to look it over first, and a toast saying how many lines went into the cart.
#[component]
pub fn ReorderButton(props: ReorderButtonProps, cx: Scope<ReorderButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    split_button().label(copy::RO_AGAIN()).items(split(copy::RO_ITEMS())).more(copy::RO_MORE()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { ReorderButtonVariant::Outline => SplitButtonVariant::Outline, ReorderButtonVariant::Primary => SplitButtonVariant::Primary, ReorderButtonVariant::Accent => SplitButtonVariant::Accent }))
                        .on_press(move || { done.set(true); cx.emit(ReorderButtonEvent::Reorder) }).on_select(move |_: &u32| cx.emit(ReorderButtonEvent::Review))
                )
                .child(
                    toast().open(Prop::bind(move || done.get())).body(copy::RO_BODY()).dismiss(copy::RO_DISMISS()).variant(ToastVariant::Snack).on_close(move || done.set(false))
                        .title(Prop::bind(move || SharedString::from(copy::RO_ADDED().replace("{n}", &props.count.get().to_string()))))
                )
        })
    })
}
