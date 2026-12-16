//! 2296 LabSampleEntry: entering a lab result: the sample's ID, when it was taken, its pH and solids, and a key to save it. (compose 247baaca)

use ely_nsh_base::{DatePickerVariant, FormVariant, NumberFieldVariant, NumberRange, Size, date_picker, form, number_field, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabSampleEntry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabSampleEntryProps {
    /// The sample point.
    #[prop(default)]
    pub point: Prop<SharedString>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<LabSampleEntryVariant>,
}

/// The looks of [`LabSampleEntry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabSampleEntryVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`LabSampleEntry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabSampleEntryEvent {
    /// The result was saved.
    #[args(sample, ph, solids)]
    Save(String, f64, f64),
}

/// entering a lab result: the sample's ID, when it was taken, its pH and solids, and a key to save it.
#[component]
pub fn LabSampleEntry(props: LabSampleEntryProps, cx: Scope<LabSampleEntryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let id = signal(String::new());
            let ph = signal(7.0f64);
            let solids = signal(0.0f64);
            form().title(Prop::bind(move || SharedString::from(copy::LS_TITLE().replace("{point}", &props.point.get())))).submit(copy::LS_SAVE()).reset(copy::LS_CLEAR())
                .variant(Prop::bind(move || match props.variant.get() { LabSampleEntryVariant::Sheet => FormVariant::Sheet, LabSampleEntryVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(LabSampleEntryEvent::Save(id.get_untracked(), ph.get_untracked(), solids.get_untracked())))
                .on_reset(move || { id.set(String::new()); ph.set(7.0); solids.set(0.0) })
                .child(
                    text_field().label(copy::LS_ID()).placeholder(copy::LS_ID_HINT()).value(Prop::bind(move || SharedString::from(id.get()))).on_change(move |v: &String| id.set(v.clone()))
                )
                .child(
                    date_picker().label(copy::LS_TAKEN()).variant(DatePickerVariant::Time).size(Size::Small)
                )
                .child(
                    number_field().label(copy::LS_PH()).value(Prop::bind(move || ph.get())).range(NumberRange::new(0.0, 14.0, 0.1)).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| ph.set(*v))
                )
                .child(
                    number_field().label(copy::LS_SOLIDS()).value(Prop::bind(move || solids.get())).range(NumberRange::new(0.0, 100.0, 0.1)).variant(NumberFieldVariant::Percent).on_change(move |v: &f64| solids.set(*v))
                )
        })
    })
}
