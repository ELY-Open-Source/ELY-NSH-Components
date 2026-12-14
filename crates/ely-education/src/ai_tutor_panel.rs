//! 1044 AiTutorPanel: a tutor that answers questions about the lesson: the topic, the conversation, suggested questions to tap, a switch that keeps answers to hints, and a box to ask. (compose 0ca0a536)

use ely_nsh_base::{ChatThreadVariant, ComposerVariant, PanelVariant, Size, button_group, chat_thread, composer, panel, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AiTutorPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AiTutorPanelProps {
    /// The lesson topic.
    #[prop(default)]
    pub topic: Prop<SharedString>,
    /// Each message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The conversation, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The learner's name.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// Bubbles or log.
    #[prop(default)]
    pub variant: Prop<AiTutorPanelVariant>,
}

/// The looks of [`AiTutorPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AiTutorPanelVariant {
    /// Bubbles.
    #[default]
    Bubbles,
    /// A log.
    Log,
}

/// What a [`AiTutorPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AiTutorPanelEvent {
    /// A question was asked, with hints only or not.
    #[args(question, hints)]
    Ask(String, bool),
}

/// a tutor that answers questions about the lesson: the topic, the conversation, suggested questions to tap, a switch that keeps answers to hints, and a box to ask.
#[component]
pub fn AiTutorPanel(props: AiTutorPanelProps, cx: Scope<AiTutorPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let suggestions = split(copy::AT_SUGGESTIONS());
            let hints = signal(true);
            panel().title(copy::AT_TITLE()).meta(props.topic).variant(PanelVariant::Ruled)
                .child(
                    chat_thread().label(copy::AT_LABEL()).authors(props.authors).messages(props.messages).times(props.times).me(props.me).labels(split(copy::AT_THREAD())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AiTutorPanelVariant::Bubbles => ChatThreadVariant::Bubbles, AiTutorPanelVariant::Log => ChatThreadVariant::Log }))
                )
                .child(
                    button_group().label(copy::AT_SUGGEST()).items(suggestions.clone()).size(Size::Small).on_press(move |i: &u32| { if let Some(q) = suggestions.get(*i as usize) { cx.emit(AiTutorPanelEvent::Ask(q.to_string(), hints.get())) } })
                )
                .child(
                    switch().label(copy::AT_HINTS()).hint(copy::AT_HINTS_HINT()).on(copy::AT_ON()).off(copy::AT_OFF()).checked(Prop::bind(move || hints.get())).size(Size::Small).on_change(move |v: &bool| hints.set(*v))
                )
                .child(
                    composer().label(copy::AT_ASK()).placeholder(copy::AT_PLACEHOLDER()).max(500).labels(split(copy::AT_COMPOSER())).variant(ComposerVariant::Bar)
                        .on_send(move |t: &String| cx.emit(AiTutorPanelEvent::Ask(t.clone(), hints.get())))
                )
        })
    })
}
