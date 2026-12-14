//! 0632 CouponInput: a code typed and applied while the key works; once it holds, it sits as a removable tag, and a refused code shows why under the box. (compose bb3b4726)

use ely_nsh_base::{LoadingButtonVariant, StackVariant, TagVariant, input_affix, loading_button, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CouponInput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CouponInputProps {
    /// The code now in force; empty when none.
    #[prop(default)]
    pub applied: Prop<SharedString>,
    /// Why the last code was refused; empty when none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// A code is being checked.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Outlined or ink tag.
    #[prop(default)]
    pub variant: Prop<CouponInputVariant>,
}

/// The looks of [`CouponInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CouponInputVariant {
    /// An outlined tag.
    #[default]
    Outline,
    /// An ink tag.
    Ink,
}

/// What a [`CouponInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CouponInputEvent {
    /// A code was applied.
    #[args(code)]
    Apply(String),
    /// The code in force was removed.
    Remove,
}

/// a code typed and applied while the key works; once it holds, it sits as a removable tag, and a refused code shows why under the box.
#[component]
pub fn CouponInput(props: CouponInputProps, cx: Scope<CouponInputEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let code = signal(String::new());
            let held = dynamic(move || if props.applied.with(|a| a.is_empty()) { stack().into_element() } else {
                tag().label(SharedString::from(copy::CO_HELD().replace("{code}", &props.applied.get()))).remove(copy::CO_REMOVE())
                    .variant(match props.variant.get() { CouponInputVariant::Outline => TagVariant::Outline, CouponInputVariant::Ink => TagVariant::Ink })
                    .on_remove(move || cx.emit(CouponInputEvent::Remove)).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            input_affix().label(copy::CO_LABEL()).placeholder(copy::CO_PLACEHOLDER()).hint(props.error)
                                .on_change(move |v: &String| code.set(v.clone())).on_submit(move |v: &String| cx.emit(CouponInputEvent::Apply(v.clone())))
                        )
                        .child(
                            loading_button().label(copy::CO_APPLY()).loading(props.loading).variant(LoadingButtonVariant::Outline).on_press(move || cx.emit(CouponInputEvent::Apply(code.get())))
                        )
                )
                .child(
                    held
                )
        })
    })
}
