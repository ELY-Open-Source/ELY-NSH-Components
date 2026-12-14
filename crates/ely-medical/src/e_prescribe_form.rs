//! 0899 EPrescribeForm: writing an electronic prescription: the medicine found by name, quantity, how often and for how many days, the directions read back as they are built, whether a generic may be given, and a key to send. (compose 3d84b62d)

use ely_nsh_base::{FormVariant, MonoReadoutVariant, NumberFieldVariant, NumberRange, SelectItem, StackVariant, checkbox, combobox, form, mono_readout, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EPrescribeForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EPrescribeFormProps {
    /// The medicines that can be prescribed.
    #[prop(default)]
    pub drugs: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<EPrescribeFormVariant>,
}

/// The looks of [`EPrescribeForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EPrescribeFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`EPrescribeForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EPrescribeFormEvent {
    /// The prescription was sent.
    #[args(drug, quantity, frequency, days, generic)]
    Send(String, f64, u32, f64, bool),
}

/// writing an electronic prescription: the medicine found by name, quantity, how often and for how many days, the directions read back as they are built, whether a generic may be given, and a key to send.
#[component]
pub fn EPrescribeForm(props: EPrescribeFormProps, cx: Scope<EPrescribeFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let drug = signal(String::new());
            let qty = signal(1.0f64);
            let freq = signal(0u32);
            let days = signal(7.0f64);
            let generic = signal(true);
            let items = move || props.drugs.with(|d| d.iter().enumerate().map(|(i, x)| SelectItem::new(i.to_string(), x.clone())).collect::<Vec<_>>());
            let sig = move || SharedString::from(copy::EP_SIG().replace("{qty}", &format!("{}", qty.get())).replace("{freq}", &split(copy::EP_FREQUENCIES())[freq.get() as usize]).replace("{days}", &format!("{}", days.get())));
            form().title(copy::EP_TITLE()).submit(copy::EP_SEND()).invalid(Prop::bind(move || drug.with(|d| d.is_empty()))).message(Prop::bind(move || SharedString::from(if drug.with(|d| d.is_empty()) { copy::EP_PICK() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { EPrescribeFormVariant::Sheet => FormVariant::Sheet, EPrescribeFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { if drug.with(|d| !d.is_empty()) { cx.emit(EPrescribeFormEvent::Send(drug.get(), qty.get(), freq.get(), days.get(), generic.get())) } })
                .child(
                    combobox().label(copy::EP_DRUG()).items(Prop::bind(items)).placeholder(copy::EP_DRUG_HINT()).empty(copy::EP_NONE())
                        .on_change(move |id: &String| drug.set(id.parse::<usize>().ok().and_then(|i| props.drugs.with(|d| d.get(i).map(|x| x.to_string()))).unwrap_or_default()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::EP_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(0.5, 10.0, 0.5)).variant(NumberFieldVariant::Stepper).on_change(move |x: &f64| qty.set(*x))
                        )
                        .child(
                            number_field().label(copy::EP_DAYS()).value(Prop::bind(move || days.get())).range(NumberRange::new(1.0, 365.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |x: &f64| days.set(*x))
                        )
                )
                .child(
                    segmented_control().label(copy::EP_FREQUENCY()).items(split(copy::EP_FREQUENCIES())).value(Prop::bind(move || freq.get())).on_change(move |i: &u32| freq.set(*i))
                )
                .child(
                    mono_readout().label(copy::EP_DIRECTIONS()).value(Prop::bind(sig)).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    checkbox().label(copy::EP_GENERIC()).checked(Prop::bind(move || generic.get())).on_change(move |b: &bool| generic.set(*b))
                )
        })
    })
}
