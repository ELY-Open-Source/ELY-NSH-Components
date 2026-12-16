//! 0533 PaymentMethodList: the saved ways to pay: one marked default, one removed after a confirm, a new one added. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, InlineConfirmVariant, ListBoxVariant, SelectItem, Size, StackVariant, button, inline_confirm, list_box, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PaymentMethodList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PaymentMethodListProps {
    /// The saved methods.
    #[prop(default)]
    pub methods: Prop<Vec<SharedString>>,
    /// The default method's index.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Outlined or quiet list.
    #[prop(default)]
    pub variant: Prop<PaymentMethodListVariant>,
    /// The rows' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PaymentMethodList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PaymentMethodListVariant {
    /// An outlined list.
    #[default]
    Outline,
    /// A quiet list.
    Quiet,
}

/// What a [`PaymentMethodList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentMethodListEvent {
    /// A method became the default.
    #[args(index)]
    Default(u32),
    /// A method was removed.
    #[args(index)]
    Remove(u32),
    /// A new method was asked for.
    Add,
}

/// the saved ways to pay: one marked default, one removed after a confirm, a new one added.
#[component]
pub fn PaymentMethodList(props: PaymentMethodListProps, cx: Scope<PaymentMethodListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            effect(move || picked.set(props.value.get()));
            let items = move || props.methods.with(|m| m.iter().enumerate().map(|(i, name)| SelectItem::new(i.to_string(), name.clone())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    list_box().label(copy::PM_LABEL()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(picked.get().to_string())))).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { PaymentMethodListVariant::Outline => ListBoxVariant::Outline, PaymentMethodListVariant::Quiet => ListBoxVariant::Quiet }))
                        .on_change(move |v: &String| if let Ok(i) = v.parse::<u32>() { picked.set(i); cx.emit(PaymentMethodListEvent::Default(i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::PM_ADD()).variant(ButtonVariant::Outline).size(props.size).on_press(move || cx.emit(PaymentMethodListEvent::Add))
                        )
                        .child(
                            inline_confirm().action(copy::PM_REMOVE()).prompt(copy::PM_PROMPT()).confirm(copy::PM_YES()).cancel(copy::PM_NO()).done(copy::PM_REMOVED()).variant(InlineConfirmVariant::Danger).size(props.size)
                                .on_confirm(move || cx.emit(PaymentMethodListEvent::Remove(picked.get())))
                        )
                )
        })
    })
}
