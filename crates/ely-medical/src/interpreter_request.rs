//! 0853 InterpreterRequest: asking for an interpreter for a visit: the language found by typing, in person, by video or by phone, and a request key once a language is picked. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, MonoReadoutVariant, PanelVariant, SegmentedControlVariant, Size, button, list, mono_readout, panel, search_field, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InterpreterRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InterpreterRequestProps {
    /// The languages offered.
    #[prop(default)]
    pub languages: Prop<Vec<SharedString>>,
    /// Outlined or solid mode keys.
    #[prop(default)]
    pub variant: Prop<InterpreterRequestVariant>,
}

/// The looks of [`InterpreterRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InterpreterRequestVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`InterpreterRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InterpreterRequestEvent {
    /// An interpreter was requested.
    #[args(language, mode)]
    Request(String, u32),
}

/// asking for an interpreter for a visit: the language found by typing, in person, by video or by phone, and a request key once a language is picked.
#[component]
pub fn InterpreterRequest(props: InterpreterRequestProps, cx: Scope<InterpreterRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let picked = signal(String::new());
            let mode = signal(0u32);
            let shown = move || props.languages.with(|l| l.iter().filter(|x| { let q = query.with(|q| q.trim().to_lowercase()); q.is_empty() || x.to_lowercase().contains(&q) }).cloned().collect::<Vec<_>>());
            panel().title(copy::IR_TITLE()).variant(PanelVariant::Inset)
                .child(
                    search_field().label(copy::IR_LANGUAGE()).placeholder(copy::IR_PLACEHOLDER()).clear(copy::IR_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    list().label(copy::IR_LANGUAGES()).items(Prop::bind(shown)).empty(copy::IR_NONE()).size(Size::Small).on_select(move |i: &u32| picked.set(shown().get(*i as usize).map(|x| x.to_string()).unwrap_or_default()))
                )
                .child(
                    mono_readout().label(copy::IR_PICKED()).value(Prop::bind(move || SharedString::from(picked.get()))).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    segmented_control().label(copy::IR_MODE()).items(split(copy::IR_MODES())).value(Prop::bind(move || mode.get())).on_change(move |i: &u32| mode.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { InterpreterRequestVariant::Outline => SegmentedControlVariant::Outline, InterpreterRequestVariant::Solid => SegmentedControlVariant::Solid }))
                )
                .child(
                    button().label(copy::IR_REQUEST()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.is_empty()))).on_press(move || cx.emit(InterpreterRequestEvent::Request(picked.get(), mode.get())))
                )
        })
    })
}
