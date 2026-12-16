//! 0574 TaxResidencyForm: a tax residency declaration: citizen of the US or not, every country of residence with its tax number, signed to certify. (compose e926d1c2)

use ely_nsh_base::{FormVariant, RadioGroupVariant, SelectItem, Size, form, multi_select, radio_group, signature_pad, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaxResidencyForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaxResidencyFormProps {
    /// The countries to choose from.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TaxResidencyFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TaxResidencyForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaxResidencyFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`TaxResidencyForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaxResidencyFormEvent {
    /// The declaration was signed.
    #[args(us, countries, tin)]
    Submit(u32, Vec<String>, String),
}

/// a tax residency declaration: citizen of the US or not, every country of residence with its tax number, signed to certify.
#[component]
pub fn TaxResidencyForm(props: TaxResidencyFormProps, cx: Scope<TaxResidencyFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let us = signal(1u32);
            let places = signal(Vec::<SharedString>::new());
            let tin = signal(String::new());
            let signed = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.countries.with(|c| c.iter().map(|n| SelectItem::new(n.clone(), n.clone())).collect::<Vec<_>>());
            let problem = move || if places.with(Vec::is_empty) || tin.with(String::is_empty) { copy::TX_MISSING() } else if signed.get() == 0 { copy::TX_SIGN_FIRST() } else { SharedString::default() };
            form().title(copy::TX_TITLE()).submit(copy::TX_SUBMIT())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { TaxResidencyFormVariant::Sheet => FormVariant::Sheet, TaxResidencyFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TaxResidencyFormEvent::Submit(us.get(), places.with(|p| p.iter().map(|s| s.to_string()).collect()), tin.get())))
                .child(
                    radio_group().label(copy::TX_US()).items(split(copy::TX_YES_NO())).value(Prop::bind(move || us.get())).variant(RadioGroupVariant::List).size(props.size)
                        .on_change(move |i: &u32| us.set(*i))
                )
                .child(
                    multi_select().label(copy::TX_COUNTRIES()).items(Prop::bind(items)).value(Prop::bind(move || places.get())).placeholder(copy::TX_COUNTRIES_PICK()).remove(copy::TX_REMOVE()).clear(copy::TX_CLEAR()).size(props.size)
                        .on_change(move |v: &Vec<String>| places.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    text_field().label(copy::TX_TIN()).hint(copy::TX_TIN_HINT()).value(Prop::bind(move || SharedString::from(tin.get()))).size(props.size)
                        .on_change(move |v: &String| tin.set(v.clone()))
                )
                .child(
                    signature_pad().label(copy::TX_SIGNATURE()).prompt(copy::TX_SIGN()).clear(copy::TX_SIGN_CLEAR()).undo(copy::TX_SIGN_UNDO()).signed(copy::TX_SIGNED()).baseline(copy::TX_BASELINE()).size(Size::Small)
                        .on_change(move |n: &u32| signed.set(*n))
                )
        })
    })
}
