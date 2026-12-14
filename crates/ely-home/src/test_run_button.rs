//! 1589 TestRunButton: a key to try an automation now, busy while it runs, with whether the last try passed. (compose 7fde77d6)

use ely_nsh_base::{LoadingButtonVariant, Size, StackVariant, StatusDotVariant, TextVariant, loading_button, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TestRunButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TestRunButtonProps {
    /// A test runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// The last test passed.
    #[prop(default)]
    pub done: Prop<bool>,
    /// What the last test did.
    #[prop(default)]
    pub result: Prop<SharedString>,
    /// Outline or primary key.
    #[prop(default)]
    pub variant: Prop<TestRunButtonVariant>,
}

/// The looks of [`TestRunButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TestRunButtonVariant {
    /// An outline key.
    #[default]
    Outline,
    /// A primary key.
    Primary,
}

/// What a [`TestRunButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TestRunButtonEvent {
    /// Test was pressed.
    Run,
}

/// a key to try an automation now, busy while it runs, with whether the last try passed.
#[component]
pub fn TestRunButton(props: TestRunButtonProps, cx: Scope<TestRunButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    loading_button().label(copy::TR_RUN()).loading(props.running)
                        .variant(Prop::bind(move || match props.variant.get() { TestRunButtonVariant::Outline => LoadingButtonVariant::Outline, TestRunButtonVariant::Primary => LoadingButtonVariant::Primary }))
                        .on_press(move || cx.emit(TestRunButtonEvent::Run))
                )
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(if props.done.get() { copy::TR_PASSED() } else { copy::TR_FAILED() }))).size(Size::Small)
                        .variant(Prop::bind(move || if props.done.get() { StatusDotVariant::Online } else { StatusDotVariant::Busy }))
                )
                .child(
                    text().text(props.result).variant(TextVariant::Muted)
                )
        })
    })
}
