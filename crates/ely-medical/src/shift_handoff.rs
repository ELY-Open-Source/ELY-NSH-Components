//! 0866 ShiftHandoff: handing a patient over at shift change: the patient picked, situation, background, assessment and recommendation written in turn, and a key to hand off. (compose 3d84b62d)

use ely_nsh_base::{FormVariant, StackVariant, TextAreaVariant, form, segmented_nav, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShiftHandoff`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShiftHandoffProps {
    /// The patients to hand over.
    #[prop(default)]
    pub patients: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<ShiftHandoffVariant>,
}

/// The looks of [`ShiftHandoff`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShiftHandoffVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`ShiftHandoff`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftHandoffEvent {
    /// A patient was handed off.
    #[args(patient, notes)]
    Handoff(u32, Vec<String>),
}

/// handing a patient over at shift change: the patient picked, situation, background, assessment and recommendation written in turn, and a key to hand off.
#[component]
pub fn ShiftHandoff(props: ShiftHandoffProps, cx: Scope<ShiftHandoffEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let who = signal(0u32);
            let notes = signal(vec![String::new(); 4]);
            let fields = dynamic(move || {
                let _ = who.get();
                stack().variant(StackVariant::Column)
                    .children(split(copy::SH_SBAR()).into_iter().zip(split(copy::SH_HINTS())).enumerate().map(|(i, (name, hint))| text_area().label(name).placeholder(hint).max(400).variant(TextAreaVariant::Grow).on_change(move |v: &String| notes.update(|n| n[i] = v.clone()))))
                    .into_element()
            });
            form().title(copy::SH_TITLE()).submit(copy::SH_HANDOFF())
                .variant(Prop::bind(move || match props.variant.get() { ShiftHandoffVariant::Sheet => FormVariant::Sheet, ShiftHandoffVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { cx.emit(ShiftHandoffEvent::Handoff(who.get(), notes.get())); notes.set(vec![String::new(); 4]) })
                .child(
                    segmented_nav().label(copy::SH_PATIENT()).items(props.patients).current(Prop::bind(move || who.get())).on_change(move |i: &u32| { who.set(*i); notes.set(vec![String::new(); 4]) })
                )
                .child(
                    fields
                )
        })
    })
}
