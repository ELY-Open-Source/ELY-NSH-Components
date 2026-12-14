//! 2619 TestInputPanel: testing a workflow by hand: the input as JSON to edit, a key to run it with a lamp while it runs, and the output it gave. (compose 56501100)

use ely_nsh_base::{CodeEditorVariant, JsonViewerVariant, LedIndicatorVariant, LoadingButtonVariant, Size, StackVariant, code_editor, json_viewer, led_indicator, loading_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TestInputPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TestInputPanelProps {
    /// The test input as JSON.
    #[prop(default)]
    pub input: Prop<SharedString>,
    /// The output as JSON.
    #[prop(default)]
    pub output: Prop<SharedString>,
    /// Running now.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A panel or bare.
    #[prop(default)]
    pub variant: Prop<TestInputPanelVariant>,
}

/// The looks of [`TestInputPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TestInputPanelVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`TestInputPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TestInputPanelEvent {
    /// The test was run.
    #[args(input)]
    Run(String),
}

/// testing a workflow by hand: the input as JSON to edit, a key to run it with a lamp while it runs, and the output it gave.
#[component]
pub fn TestInputPanel(props: TestInputPanelProps, cx: Scope<TestInputPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let draft = signal(props.input.get_untracked().to_string());
            effect(move || draft.set(props.input.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    code_editor().label(copy::TX_INPUT()).value(props.input).filename(copy::TX_FILE()).labels(split(copy::TX_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TestInputPanelVariant::Panel => CodeEditorVariant::Panel, TestInputPanelVariant::Bare => CodeEditorVariant::Bare }))
                        .on_change(move |v: &String| draft.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            loading_button().label(copy::TX_RUN()).loading(props.running).variant(LoadingButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(TestInputPanelEvent::Run(draft.get_untracked())))
                        )
                        .child(
                            led_indicator().label(copy::TX_STATE()).lit(props.running).on(copy::TX_BUSY()).off(copy::TX_READY()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    json_viewer().label(copy::TX_OUTPUT()).source(props.output).expand(copy::TX_EXPAND()).collapse(copy::TX_COLLAPSE()).copy(copy::TX_COPY()).copied(copy::TX_COPIED()).variant(JsonViewerVariant::Tree)
                )
        })
    })
}
