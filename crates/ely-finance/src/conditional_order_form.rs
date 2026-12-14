//! 0391 ConditionalOrderForm: an order held until a condition fires: the trigger, its comparison and threshold, then the order it sends, read back as one sentence. (compose b5d59089)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, SelectItem, Size, StackVariant, form, number_field, segmented_control, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConditionalOrderForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConditionalOrderFormProps {
    /// The instrument the condition watches.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// The last price the threshold starts at.
    #[prop(default)]
    pub price: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<ConditionalOrderFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ConditionalOrderForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConditionalOrderFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`ConditionalOrderForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConditionalOrderFormEvent {
    /// The condition and its order were armed.
    #[args(trigger, compare, threshold, side, qty)]
    Submit(u32, u32, f64, u32, f64),
}

/// an order held until a condition fires: the trigger, its comparison and threshold, then the order it sends, read back as one sentence.
#[component]
pub fn ConditionalOrderForm(props: ConditionalOrderFormProps, cx: Scope<ConditionalOrderFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let trigger = signal(Some(SharedString::from("0")));
            let compare = signal(0u32);
            let threshold = signal(0.0f64);
            effect(move || threshold.set(props.price.get()));
            let side = signal(0u32);
            let qty = signal(1.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let triggers = split(copy::CO_TRIGGERS()).into_iter().enumerate().map(|(i, t)| SelectItem::new(i.to_string(), t)).collect::<Vec<_>>();
            let index = move || trigger.with(|t| t.as_ref().and_then(|v| v.parse::<u32>().ok()).unwrap_or_default());
            let pick = move |list: SharedString, i: u32| list.split(" | ").nth(i as usize).unwrap_or_default().to_owned();
            let sentence = move || copy::CO_READBACK().replace("{trigger}", &pick(copy::CO_TRIGGERS(), index())).replace("{compare}", &pick(copy::CO_COMPARES(), compare.get()))
                .replace("{threshold}", &format!("{:.2}", threshold.get())).replace("{side}", &pick(copy::CO_SIDES(), side.get())).replace("{qty}", &qty.get().to_string()).replace("{symbol}", &props.symbol.get());
            form().title(copy::CO_TITLE()).submit(copy::CO_ARM()).message(Prop::bind(move || SharedString::from(sentence())))
                .variant(Prop::bind(move || match props.variant.get() { ConditionalOrderFormVariant::Sheet => FormVariant::Sheet, ConditionalOrderFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(ConditionalOrderFormEvent::Submit(index(), compare.get(), threshold.get(), side.get(), qty.get())))
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            select().label(copy::CO_TRIGGER()).items(triggers).value(Prop::bind(move || trigger.get())).size(props.size).on_change(move |t: &String| trigger.set(Some(t.clone().into())))
                        )
                        .child(
                            segmented_control().label(copy::CO_COMPARE()).items(split(copy::CO_COMPARES())).value(Prop::bind(move || compare.get())).size(props.size).on_change(move |i: &u32| compare.set(*i))
                        )
                        .child(
                            number_field().label(copy::CO_THRESHOLD()).value(Prop::bind(move || threshold.get())).range(NumberRange::new(0.0, 1e7, 0.01)).size(props.size).on_change(move |v: &f64| threshold.set(*v))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row).size(props.size)
                        .child(
                            segmented_control().label(copy::CO_SIDE()).items(split(copy::CO_SIDES())).value(Prop::bind(move || side.get())).variant(SegmentedControlVariant::Solid).size(props.size).on_change(move |i: &u32| side.set(*i))
                        )
                        .child(
                            number_field().label(copy::CO_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 1e6, 1.0)).variant(NumberFieldVariant::Stepper).size(props.size).on_change(move |v: &f64| qty.set(*v))
                        )
                )
        })
    })
}
