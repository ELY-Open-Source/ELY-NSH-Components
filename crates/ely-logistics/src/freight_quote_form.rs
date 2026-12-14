//! 0715 FreightQuoteForm: asking for a freight price: origin and destination, the mode on a segment, the weight, and the quote shown big once it comes back. (compose ad5a89da)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, Size, TextVariant, form, number_display, number_field, segmented_control, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FreightQuoteForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FreightQuoteFormProps {
    /// The price quoted; 0 before one comes back.
    #[prop(default)]
    pub quote: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A quote is on its way.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<FreightQuoteFormVariant>,
}

/// The looks of [`FreightQuoteForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FreightQuoteFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`FreightQuoteForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FreightQuoteFormEvent {
    /// A quote was asked for: origin, destination, mode, weight.
    #[args(request)]
    Request(Vec<String>),
}

/// asking for a freight price: origin and destination, the mode on a segment, the weight, and the quote shown big once it comes back.
#[component]
pub fn FreightQuoteForm(props: FreightQuoteFormProps, cx: Scope<FreightQuoteFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let origin = signal(String::new());
            let dest = signal(String::new());
            let mode = signal(0u32);
            let weight = signal(100.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let quoted = dynamic(move || if props.quote.get() > 0.0 {
                number_display().label(copy::FQ_QUOTE()).value(props.quote.get()).decimals(2).unit(props.currency.get()).size(Size::Large).into_element()
            } else { text().text(copy::FQ_HINT()).variant(TextVariant::Muted).into_element() });
            form().title(copy::FQ_TITLE()).submit(copy::FQ_SUBMIT()).loading(props.loading)
                .variant(Prop::bind(move || match props.variant.get() { FreightQuoteFormVariant::Sheet => FormVariant::Sheet, FreightQuoteFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(FreightQuoteFormEvent::Request(vec![origin.get(), dest.get(), split(copy::FQ_MODES()).get(mode.get() as usize).map(|m| m.to_string()).unwrap_or_default(), format!("{:.1}", weight.get())])))
                .child(
                    text_field().label(copy::FQ_ORIGIN()).placeholder(copy::FQ_ORIGIN_HINT()).on_change(move |v: &String| origin.set(v.clone()))
                )
                .child(
                    text_field().label(copy::FQ_DEST()).placeholder(copy::FQ_DEST_HINT()).on_change(move |v: &String| dest.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::FQ_MODE()).items(split(copy::FQ_MODES())).value(Prop::bind(move || mode.get())).on_change(move |i: &u32| mode.set(*i))
                )
                .child(
                    number_field().label(copy::FQ_WEIGHT()).value(Prop::bind(move || weight.get())).units(split(copy::FQ_UNITS())).range(NumberRange::new(1.0, 40000.0, 1.0)).variant(NumberFieldVariant::Unit)
                        .on_change(move |x: &f64| weight.set(*x))
                )
                .child(
                    quoted
                )
        })
    })
}
