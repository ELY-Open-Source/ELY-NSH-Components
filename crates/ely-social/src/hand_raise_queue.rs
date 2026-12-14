//! 1933 HandRaiseQueue: the raised hands waiting, in the order raised: each person's place, name and how long they have waited, an invite-to-speak and a lower key, and lower-all. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CounterVariant, HeadingVariant, Size, StackVariant, button, counter, heading, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HandRaiseQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HandRaiseQueueProps {
    /// Who raised a hand, first first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How long each has waited.
    #[prop(default)]
    pub waits: Prop<Vec<SharedString>>,
    /// Primary or accent invite keys.
    #[prop(default)]
    pub variant: Prop<HandRaiseQueueVariant>,
}

/// The looks of [`HandRaiseQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HandRaiseQueueVariant {
    /// Primary keys.
    #[default]
    Primary,
    /// Accent keys.
    Accent,
}

/// What a [`HandRaiseQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HandRaiseQueueEvent {
    /// A person was invited to speak.
    #[args(person)]
    Invite(u32),
    /// A hand was lowered.
    #[args(person)]
    Lower(u32),
    /// Every hand was lowered.
    LowerAll,
}

/// the raised hands waiting, in the order raised: each person's place, name and how long they have waited, an invite-to-speak and a lower key, and lower-all.
#[component]
pub fn HandRaiseQueue(props: HandRaiseQueueProps, cx: Scope<HandRaiseQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
              stack().variant(StackVariant::Row)
                .child(counter().label(n.clone()).value(i + 1).places(2u32).variant(CounterVariant::Cells).size(Size::Small))
                .child(label().text(n).note(props.waits.with(|w| w.get(i as usize).cloned().unwrap_or_default())))
                .child(button().label(copy::HQ_INVITE()).size(Size::Small).variant(match props.variant.get() { HandRaiseQueueVariant::Primary => ButtonVariant::Primary, HandRaiseQueueVariant::Accent => ButtonVariant::Accent }).on_press(move || cx.emit(HandRaiseQueueEvent::Invite(i))))
                .child(button().label(copy::HQ_LOWER()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(HandRaiseQueueEvent::Lower(i)))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().variant(HeadingVariant::Section).text(Prop::bind(move || SharedString::from(copy::HQ_TITLE().replace("{n}", &props.names.with(|n| n.len()).to_string()))))
                        )
                        .child(
                            button().label(copy::HQ_LOWER_ALL()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(HandRaiseQueueEvent::LowerAll))
                        )
                )
                .child(
                    rows
                )
        })
    })
}
