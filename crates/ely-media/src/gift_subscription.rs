//! 2039 GiftSubscription: giving a membership: who it is for, how many months, a note, the total, and a send key. (compose 91068e5b)

use ely_nsh_base::{FormVariant, SegmentedControlVariant, TextAreaVariant, TextFieldVariant, form, segmented_control, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GiftSubscription`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GiftSubscriptionProps {
    /// Whose membership.
    #[prop(default)]
    pub creator: Prop<SharedString>,
    /// The price of a month.
    #[prop(default)]
    pub monthly: Prop<f64>,
    /// The currency mark.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<GiftSubscriptionVariant>,
}

/// The looks of [`GiftSubscription`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GiftSubscriptionVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`GiftSubscription`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GiftSubscriptionEvent {
    /// A gift was sent.
    #[args(to, months)]
    Gift(String, u32),
}

/// giving a membership: who it is for, how many months, a note, the total, and a send key.
#[component]
pub fn GiftSubscription(props: GiftSubscriptionProps, cx: Scope<GiftSubscriptionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let to = signal(SharedString::default());
            let months = signal(0u32);
            let note = signal(SharedString::default());
            let count = move || [1u32, 3, 6, 12][months.get().min(3) as usize];
            form().submit(copy::GS_SEND()).reset(copy::GS_CLEAR())
                .title(Prop::bind(move || SharedString::from(copy::GS_TITLE().replace("{name}", &props.creator.get()))))
                .message(Prop::bind(move || SharedString::from(copy::GS_TOTAL().replace("{amount}", &format!("{}{:.2}", props.currency.get(), props.monthly.get() * count() as f64)))))
                .variant(Prop::bind(move || match props.variant.get() { GiftSubscriptionVariant::Sheet => FormVariant::Sheet, GiftSubscriptionVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(GiftSubscriptionEvent::Gift(to.get_untracked().to_string(), count())))
                .on_reset(move || { to.set(SharedString::default()); note.set(SharedString::default()); months.set(0) })
                .child(
                    text_field().label(copy::GS_TO()).placeholder(copy::GS_TO_HINT()).value(Prop::bind(move || to.get())).variant(TextFieldVariant::Email)
                        .on_change(move |v: &String| to.set(v.clone().into()))
                )
                .child(
                    segmented_control().label(copy::GS_MONTHS()).items(split(copy::GS_SPANS())).value(Prop::bind(move || months.get())).variant(SegmentedControlVariant::Outline)
                        .on_change(move |i: &u32| months.set(*i))
                )
                .child(
                    text_area().label(copy::GS_NOTE()).placeholder(copy::GS_NOTE_HINT()).value(Prop::bind(move || note.get())).max(200u32).variant(TextAreaVariant::Fixed)
                        .on_change(move |v: &String| note.set(v.clone().into()))
                )
        })
    })
}
