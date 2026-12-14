//! 2634 PromptInjectionAlert: a prompt injection caught: the alert, the text it came in with the injected words marked, where it came from and what was done, and keys to allow once or block the source. (compose 56501100)

use ely_nsh_base::{AlertVariant, ButtonVariant, DescriptionListVariant, HighlightVariant, Size, StackVariant, alert, button, description_list, highlight, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PromptInjectionAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PromptInjectionAlertProps {
    /// The text it came in.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The injected words.
    #[prop(default)]
    pub phrase: Prop<SharedString>,
    /// The source, the tool and the action taken.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// A fill or an underline.
    #[prop(default)]
    pub variant: Prop<PromptInjectionAlertVariant>,
}

/// The looks of [`PromptInjectionAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PromptInjectionAlertVariant {
    /// A fill.
    #[default]
    Fill,
    /// An underline.
    Underline,
}

/// What a [`PromptInjectionAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PromptInjectionAlertEvent {
    /// Allow once was pressed.
    Allow,
    /// Block source was pressed.
    Block,
}

/// a prompt injection caught: the alert, the text it came in with the injected words marked, where it came from and what was done, and keys to allow once or block the source.
#[component]
pub fn PromptInjectionAlert(props: PromptInjectionAlertProps, cx: Scope<PromptInjectionAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::IA_TITLE()).body(copy::IA_BODY()).variant(AlertVariant::Danger)
                )
                .child(
                    highlight().text(props.text).query(props.phrase)
                        .variant(Prop::bind(move || match props.variant.get() { PromptInjectionAlertVariant::Fill => HighlightVariant::Fill, PromptInjectionAlertVariant::Underline => HighlightVariant::Underline }))
                )
                .child(
                    description_list().title(copy::IA_FACTS()).terms(split(copy::IA_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::IA_ALLOW()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PromptInjectionAlertEvent::Allow))
                        )
                        .child(
                            button().label(copy::IA_BLOCK()).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(PromptInjectionAlertEvent::Block))
                        )
                )
        })
    })
}
