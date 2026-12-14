//! 2016 TitleDescriptionForm: a video's title and description: a title field with its count, a growing description, a list of what is still missing, and save. (compose 91068e5b)

use ely_nsh_base::{FormVariant, StackVariant, TextAreaVariant, ValidationSummaryVariant, form, stack, text_area, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TitleDescriptionForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TitleDescriptionFormProps {
    /// The title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The description.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// The most characters in the title.
    #[prop(default)]
    pub max: Prop<u32>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<TitleDescriptionFormVariant>,
}

/// The looks of [`TitleDescriptionForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TitleDescriptionFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`TitleDescriptionForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TitleDescriptionFormEvent {
    /// The form was saved.
    #[args(title, description)]
    Save(String, String),
}

/// a video's title and description: a title field with its count, a growing description, a list of what is still missing, and save.
#[component]
pub fn TitleDescriptionForm(props: TitleDescriptionFormProps, cx: Scope<TitleDescriptionFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let name = signal(props.title.get_untracked());
            effect(move || name.set(props.title.get()));
            let about = signal(props.description.get_untracked());
            effect(move || about.set(props.description.get()));
            let tried = signal(false);
            let missing = move || { let mut m = Vec::new(); if name.with(|n| n.is_empty()) { m.push(0usize) } if about.with(|a| a.is_empty()) { m.push(1) } m };
            let gaps = dynamic(move || { let m = missing(); if !tried.get() || m.is_empty() { return stack().variant(StackVariant::Column).into_element() }
              validation_summary().heading(copy::TD_MISSING()).label(copy::TD_MISSING()).jump(copy::TD_JUMP()).variant(ValidationSummaryVariant::Box)
                .items(m.iter().map(|&i| split(copy::TD_NEEDS()).get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())
                .fields(m.iter().map(|&i| split(copy::TD_FIELDS()).get(i).cloned().unwrap_or_default()).collect::<Vec<_>>()).into_element() });
            form().title(copy::TD_FORM()).submit(copy::TD_SAVE()).reset(copy::TD_CLEAR())
                .variant(Prop::bind(move || match props.variant.get() { TitleDescriptionFormVariant::Sheet => FormVariant::Sheet, TitleDescriptionFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { tried.set(true); if missing().is_empty() { cx.emit(TitleDescriptionFormEvent::Save(name.get_untracked().to_string(), about.get_untracked().to_string())) } })
                .on_reset(move || { name.set(SharedString::default()); about.set(SharedString::default()); tried.set(false) })
                .child(
                    gaps
                )
                .child(
                    text_area().label(copy::TD_TITLE()).value(Prop::bind(move || name.get())).placeholder(copy::TD_TITLE_HINT()).max(props.max).variant(TextAreaVariant::Fixed)
                        .on_change(move |v: &String| name.set(v.clone().into()))
                )
                .child(
                    text_area().label(copy::TD_DESCRIPTION()).value(Prop::bind(move || about.get())).placeholder(copy::TD_DESCRIPTION_HINT()).max(5000u32).variant(TextAreaVariant::Grow)
                        .on_change(move |v: &String| about.set(v.clone().into()))
                )
        })
    })
}
