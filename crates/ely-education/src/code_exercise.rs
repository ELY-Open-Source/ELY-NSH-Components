//! 0945 CodeExercise: a coding task: the brief, the learner's code in an editor, a key that runs the checks, their output in a console, and a lamp that lights once every check passes. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, CalloutVariant, CodeEditorVariant, LedIndicatorVariant, Size, StackVariant, TerminalViewVariant, button, callout, code_editor, led_indicator, stack, terminal_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CodeExercise`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodeExerciseProps {
    /// What to write.
    #[prop(default)]
    pub brief: Prop<SharedString>,
    /// The file name; its extension picks the highlighting.
    #[prop(default)]
    pub filename: Prop<SharedString>,
    /// The starting code.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The last run's output, a line each.
    #[prop(default)]
    pub output: Prop<Vec<SharedString>>,
    /// Every check passed on the last run.
    #[prop(default)]
    pub done: Prop<bool>,
    /// Panel or bare editor.
    #[prop(default)]
    pub variant: Prop<CodeExerciseVariant>,
}

/// The looks of [`CodeExercise`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeExerciseVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`CodeExercise`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeExerciseEvent {
    /// The checks were run on this code.
    #[args(code)]
    Run(String),
}

/// a coding task: the brief, the learner's code in an editor, a key that runs the checks, their output in a console, and a lamp that lights once every check passes.
#[component]
pub fn CodeExercise(props: CodeExerciseProps, cx: Scope<CodeExerciseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let code = signal(String::new());
            effect(move || code.set(props.value.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::CE_TASK()).body(props.brief).variant(CalloutVariant::Note)
                )
                .child(
                    code_editor().label(copy::CE_EDITOR()).value(props.value).filename(props.filename).labels(split(copy::CE_EDITOR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CodeExerciseVariant::Panel => CodeEditorVariant::Panel, CodeExerciseVariant::Bare => CodeEditorVariant::Bare }))
                        .on_change(move |v: &String| code.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CE_RUN()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CodeExerciseEvent::Run(code.get())))
                        )
                        .child(
                            led_indicator().label(copy::CE_PASSED()).lit(props.done).on(copy::CE_ON()).off(copy::CE_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    terminal_view().label(copy::CE_OUTPUT()).prompt(copy::CE_PROMPT()).lines(props.output).labels(split(copy::CE_CONSOLE())).size(Size::Small).variant(TerminalViewVariant::Bare)
                )
        })
    })
}
