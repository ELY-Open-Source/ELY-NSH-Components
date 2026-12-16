//! 2599 PreferencePair: picking the better of two answers: both side by side, the choice of A, a tie or B, a reason, and a key to submit. (compose 20975926)

use ely_nsh_base::{ButtonVariant, SplitPaneVariant, StackVariant, TextVariant, button, segmented_control, split_pane, stack, text, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PreferencePair`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PreferencePairProps {
    /// The prompt.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// Answers A and B.
    #[prop(default)]
    pub answers: Prop<Vec<SharedString>>,
    /// Columns or rows.
    #[prop(default)]
    pub variant: Prop<PreferencePairVariant>,
}

/// The looks of [`PreferencePair`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PreferencePairVariant {
    /// Columns.
    #[default]
    Columns,
    /// Rows.
    Rows,
}

/// What a [`PreferencePair`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreferencePairEvent {
    /// A preference was submitted.
    #[args(choice, reason)]
    Prefer(u32, String),
}

/// picking the better of two answers: both side by side, the choice of A, a tie or B, a reason, and a key to submit.
#[component]
pub fn PreferencePair(props: PreferencePairProps, cx: Scope<PreferencePairEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let choice = signal(1u32);
            let why = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    text().text(props.prompt).variant(TextVariant::Card)
                )
                .child(
                    split_pane().label(copy::PP_HANDLE()).panes(split(copy::PP_SIDES())).bodies(props.answers)
                        .variant(Prop::bind(move || match props.variant.get() { PreferencePairVariant::Columns => SplitPaneVariant::Columns, PreferencePairVariant::Rows => SplitPaneVariant::Rows }))
                )
                .child(
                    segmented_control().label(copy::PP_CHOICE()).items(split(copy::PP_CHOICES())).value(Prop::bind(move || choice.get())).on_change(move |i: &u32| choice.set(*i))
                )
                .child(
                    text_area().label(copy::PP_REASON()).placeholder(copy::PP_HINT()).max(500u32).value(Prop::bind(move || SharedString::from(why.get()))).on_change(move |v: &String| why.set(v.clone()))
                )
                .child(
                    button().label(copy::PP_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PreferencePairEvent::Prefer(choice.get_untracked(), why.get_untracked())))
                )
        })
    })
}
