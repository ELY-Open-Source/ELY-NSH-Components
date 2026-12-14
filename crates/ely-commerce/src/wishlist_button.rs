//! 0607 WishlistButton: a save key that latches when the product is on the wishlist, counts the saves beside it and offers an undo in a toast. (compose bb3b4726)

use ely_nsh_base::{Size, StackVariant, TextVariant, ToastVariant, ToggleButtonVariant, stack, text, toast, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WishlistButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WishlistButtonProps {
    /// Whether the product is on the wishlist.
    #[prop(default)]
    pub saved: Prop<bool>,
    /// How many shoppers saved it.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Ink or accent latch.
    #[prop(default)]
    pub variant: Prop<WishlistButtonVariant>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`WishlistButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WishlistButtonVariant {
    /// An ink latch.
    #[default]
    Ink,
    /// An accent latch.
    Accent,
}

/// What a [`WishlistButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WishlistButtonEvent {
    /// The product was saved or removed.
    #[args(saved)]
    Change(bool),
}

/// a save key that latches when the product is on the wishlist, counts the saves beside it and offers an undo in a toast.
#[component]
pub fn WishlistButton(props: WishlistButtonProps, cx: Scope<WishlistButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(false);
            effect(move || on.set(props.saved.get()));
            let toast_open = signal(false);
            let flip = move |v: bool| { on.set(v); toast_open.set(v); cx.emit(WishlistButtonEvent::Change(v)) };
            stack().variant(StackVariant::Row)
                .child(
                    toggle_button().pressed(Prop::bind(move || on.get())).size(props.size)
                        .label(Prop::bind(move || SharedString::from(if on.get() { copy::WL_SAVED() } else { copy::WL_SAVE() })))
                        .variant(Prop::bind(move || match props.variant.get() { WishlistButtonVariant::Ink => ToggleButtonVariant::Ink, WishlistButtonVariant::Accent => ToggleButtonVariant::Accent }))
                        .on_change(move |v: &bool| flip(*v))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::WL_COUNT().replace("{n}", &(props.count.get() + u32::from(on.get() && !props.saved.get())).to_string()))))
                )
                .child(
                    toast().open(Prop::bind(move || toast_open.get())).title(copy::WL_TOAST()).action(copy::WL_UNDO()).dismiss(copy::WL_DISMISS()).variant(ToastVariant::Snack)
                        .on_action(move || flip(false)).on_close(move || toast_open.set(false))
                )
        })
    })
}
