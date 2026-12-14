//! 2163 RefundEligibility: whether a purchase can be refunded: when it was bought, how long it was played, the window left, a verdict, a reason to pick, and a key to ask. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, HeadingVariant, Size, StackVariant, button, callout, description_list, heading, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RefundEligibility`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RefundEligibilityProps {
    /// The purchase.
    #[prop(default)]
    pub item: Prop<SharedString>,
    /// When it was bought.
    #[prop(default)]
    pub bought: Prop<SharedString>,
    /// Hours played.
    #[prop(default)]
    pub played: Prop<f64>,
    /// Days since it was bought.
    #[prop(default)]
    pub days: Prop<u32>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<RefundEligibilityVariant>,
}

/// The looks of [`RefundEligibility`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RefundEligibilityVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`RefundEligibility`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RefundEligibilityEvent {
    /// A refund was asked for, with its reason.
    #[args(reason)]
    Request(u32),
}

/// whether a purchase can be refunded: when it was bought, how long it was played, the window left, a verdict, a reason to pick, and a key to ask.
#[component]
pub fn RefundEligibility(props: RefundEligibilityProps, cx: Scope<RefundEligibilityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ok = move || props.days.get() <= 14 && props.played.get() < 2.0;
            let reason = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.item).variant(HeadingVariant::Section)
                )
                .child(
                    description_list().terms(split(copy::RE_TERMS()))
                        .details(Prop::bind(move || vec![props.bought.get(), SharedString::from(copy::RE_HOURS().replace("{n}", &format!("{:.1}", props.played.get()))), SharedString::from(copy::RE_DAYS().replace("{n}", &(14u32.saturating_sub(props.days.get())).to_string()))]))
                        .variant(Prop::bind(move || match props.variant.get() { RefundEligibilityVariant::Rows => DescriptionListVariant::Rows, RefundEligibilityVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    callout().title(Prop::bind(move || SharedString::from(if ok() { copy::RE_OK() } else { copy::RE_NO() }))).body(Prop::bind(move || SharedString::from(if ok() { copy::RE_OK_BODY() } else { copy::RE_NO_BODY() })))
                        .variant(Prop::bind(move || if ok() { CalloutVariant::Note } else { CalloutVariant::Warning }))
                )
                .child(
                    radio_group().label(copy::RE_REASON()).items(split(copy::RE_REASONS())).value(Prop::bind(move || reason.get())).size(Size::Small).on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    button().label(copy::RE_ASK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !ok())).on_press(move || cx.emit(RefundEligibilityEvent::Request(reason.get_untracked())))
                )
        })
    })
}
