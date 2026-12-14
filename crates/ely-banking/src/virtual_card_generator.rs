//! 0517 VirtualCardGenerator: a virtual card made to order: single-use, merchant-locked or recurring, a spending cap and expiry; the new number shows once made. (compose 4b766c6f)

use ely_nsh_base::{CalloutVariant, LoadingButtonVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, Size, StackVariant, callout, date_picker, loading_button, number_field, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VirtualCardGenerator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VirtualCardGeneratorProps {
    /// Card or list choices.
    #[prop(default)]
    pub variant: Prop<VirtualCardGeneratorVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`VirtualCardGenerator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VirtualCardGeneratorVariant {
    /// Choices as cards.
    #[default]
    Card,
    /// Choices as a list.
    List,
}

/// What a [`VirtualCardGenerator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VirtualCardGeneratorEvent {
    /// A card was asked for.
    #[args(kind, cap, expiry)]
    Generate(u32, f64, String),
}

/// a virtual card made to order: single-use, merchant-locked or recurring, a spending cap and expiry; the new number shows once made.
#[component]
pub fn VirtualCardGenerator(props: VirtualCardGeneratorProps, cx: Scope<VirtualCardGeneratorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let cap = signal(100.0f64);
            let expiry = signal(String::new());
            let made = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let result = dynamic(move || if made.get() {
                callout().title(copy::VG_MADE()).body(copy::VG_MADE_BODY()).variant(CalloutVariant::Note).into_element()
            } else { stack().variant(StackVariant::Plain).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::VG_KIND()).items(split(copy::VG_KINDS())).hints(split(copy::VG_KIND_HINTS())).value(Prop::bind(move || kind.get())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { VirtualCardGeneratorVariant::Card => RadioGroupVariant::Card, VirtualCardGeneratorVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    number_field().label(copy::VG_CAP()).value(Prop::bind(move || cap.get())).range(NumberRange::new(1.0, 1e5, 1.0)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| cap.set(*v))
                )
                .child(
                    date_picker().label(copy::VG_EXPIRY()).value(Prop::bind(move || SharedString::from(expiry.get()))).keys(split(copy::VG_KEYS())).weekdays(split(copy::VG_WEEKDAYS())).months(split(copy::VG_MONTHS())).size(props.size)
                        .on_change(move |v: &String| expiry.set(v.clone()))
                )
                .child(
                    loading_button().label(copy::VG_MAKE()).variant(LoadingButtonVariant::Primary).size(props.size)
                        .on_press(move || { made.set(true); cx.emit(VirtualCardGeneratorEvent::Generate(kind.get(), cap.get(), expiry.get())) })
                )
                .child(
                    result
                )
        })
    })
}
