//! 1116 TaxIdForm: the business tax number on invoices: the country, the number in that country's format, and a tick for reverse charge when it applies. (compose 3f0af7ff)

use ely_nsh_base::{FormVariant, SelectItem, Size, checkbox, form, masked_input, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaxIdForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaxIdFormProps {
    /// The countries.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// Each country's tax number pattern, # for a digit.
    #[prop(default)]
    pub masks: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TaxIdFormVariant>,
    /// The fields' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TaxIdForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaxIdFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`TaxIdForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaxIdFormEvent {
    /// The tax number was saved.
    #[args(country, number, reverse)]
    Save(u32, String, bool),
}

/// the business tax number on invoices: the country, the number in that country's format, and a tick for reverse charge when it applies.
#[component]
pub fn TaxIdForm(props: TaxIdFormProps, cx: Scope<TaxIdFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let country = signal(None::<SharedString>);
            let number = signal(String::new());
            let reverse = signal(false);
            let at = move || country.get().and_then(|c| c.parse::<usize>().ok()).unwrap_or(0);
            form().title(copy::TX_TITLE()).submit(copy::TX_SAVE()).message(copy::TX_NOTE())
                .variant(Prop::bind(move || match props.variant.get() { TaxIdFormVariant::Sheet => FormVariant::Sheet, TaxIdFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TaxIdFormEvent::Save(at() as u32, number.get(), reverse.get())))
                .child(
                    select().label(copy::TX_COUNTRY()).items(Prop::bind(move || props.countries.get().into_iter().enumerate().map(|(i, c)| SelectItem::new(i.to_string(), c)).collect::<Vec<_>>())).value(Prop::bind(move || country.get())).placeholder(copy::TX_PICK()).size(props.size)
                        .on_change(move |v: &String| country.set(Some(v.clone().into())))
                )
                .child(
                    masked_input().label(copy::TX_NUMBER()).mask(Prop::bind(move || props.masks.with(|m| m.get(at()).cloned().unwrap_or_default()))).hint(Prop::bind(move || props.masks.with(|m| m.get(at()).cloned().unwrap_or_default()))).size(props.size)
                        .on_change(move |v: &String| number.set(v.clone()))
                )
                .child(
                    checkbox().label(copy::TX_REVERSE()).hint(copy::TX_REVERSE_HINT()).size(Size::Small).on_change(move |v: &bool| reverse.set(*v))
                )
        })
    })
}
