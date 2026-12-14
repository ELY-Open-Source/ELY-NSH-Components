//! 1940 DisappearingMessages: messages that delete themselves: a switch, a drum to pick how long they last, and a note of what the timer covers. (compose 514165b9)

use ely_nsh_base::{CalloutVariant, PanelVariant, PickerWheelEvent, PickerWheelVariant, StackVariant, callout, panel, picker_wheel, power_toggle, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DisappearingMessages`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DisappearingMessagesProps {
    /// Messages disappear.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// How long they last: 0 1 hour, 1 1 day, 2 7 days, 3 90 days.
    #[prop(default)]
    pub span: Prop<u32>,
    /// A drum or flat picker.
    #[prop(default)]
    pub variant: Prop<DisappearingMessagesVariant>,
}

/// The looks of [`DisappearingMessages`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DisappearingMessagesVariant {
    /// A drum.
    #[default]
    Drum,
    /// Flat.
    Flat,
}

/// What a [`DisappearingMessages`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DisappearingMessagesEvent {
    /// The timer was turned on or off.
    #[args(on)]
    Change(bool),
    /// How long they last changed.
    #[args(span)]
    Span(u32),
}

/// messages that delete themselves: a switch, a drum to pick how long they last, and a note of what the timer covers.
#[component]
pub fn DisappearingMessages(props: DisappearingMessagesProps, cx: Scope<DisappearingMessagesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            panel().title(copy::DM_TITLE()).meta(copy::DM_META()).variant(PanelVariant::Inset)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            power_toggle().label(copy::DM_LABEL()).on(copy::DM_ON()).off(copy::DM_OFF()).checked(on)
                                .on_change(move |v: &bool| { on.set(*v); cx.emit(DisappearingMessagesEvent::Change(*v)) })
                        )
                        .child(
                            picker_wheel().label(copy::DM_SPAN()).names(split(copy::DM_COLUMN())).columns(vec![split(copy::DM_SPANS())]).values(Prop::bind(move || vec![props.span.get()]))
                                .variant(Prop::bind(move || match props.variant.get() { DisappearingMessagesVariant::Drum => PickerWheelVariant::Drum, DisappearingMessagesVariant::Flat => PickerWheelVariant::Flat }))
                                .on_change(move |e: &PickerWheelEvent| { let PickerWheelEvent::Change(_, v) = e; cx.emit(DisappearingMessagesEvent::Span(*v)) })
                        )
                        .child(
                            callout().title(copy::DM_NOTE_TITLE()).body(copy::DM_NOTE()).variant(CalloutVariant::Note)
                        )
                )
        })
    })
}
