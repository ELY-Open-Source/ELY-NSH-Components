//! 1892 StatusSetter: where a status is set: an emoji key, the status line, when it clears, your presence, and set and clear keys. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, EmojiPickerVariant, RadioGroupVariant, SegmentedControlVariant, Size, StackVariant, button, caption, emoji_picker, radio_group, segmented_control, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StatusSetter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StatusSetterProps {
    /// The status as it stands.
    #[prop(default)]
    pub status: Prop<SharedString>,
    /// 0 online, 1 away, 2 busy, 3 invisible.
    #[prop(default)]
    pub presence: Prop<u32>,
    /// Presence as a list or as cards.
    #[prop(default)]
    pub variant: Prop<StatusSetterVariant>,
}

/// The looks of [`StatusSetter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatusSetterVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`StatusSetter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatusSetterEvent {
    /// The status was set.
    #[args(status)]
    Set(String),
    /// The presence changed.
    #[args(presence)]
    Presence(u32),
    /// The status was cleared.
    Clear,
}

/// where a status is set: an emoji key, the status line, when it clears, your presence, and set and clear keys.
#[component]
pub fn StatusSetter(props: StatusSetterProps, cx: Scope<StatusSetterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let line = signal(props.status.get_untracked());
            effect(move || line.set(props.status.get()));
            let emoji = signal(SharedString::from(copy::SS_DEFAULT_EMOJI()));
            let picking = signal(false);
            let picker = dynamic(move || if picking.get() { emoji_picker().label(copy::SS_PICK()).placeholder(copy::SS_FIND()).groups(split(copy::SS_GROUPS())).labels(split(copy::SS_PICK_WORDS())).variant(EmojiPickerVariant::Compact)
              .on_select(move |v: &String| { emoji.set(v.clone().into()); picking.set(false) }).into_element() } else { caption().text(copy::SS_EMOJI_HINT()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(emoji).variant(ButtonVariant::Outline).on_press(move || picking.update(|p| *p = !*p))
                        )
                        .child(
                            text_field().label(copy::SS_LABEL()).placeholder(copy::SS_HINT()).value(line).on_change(move |v: &String| line.set(v.clone().into()))
                        )
                )
                .child(
                    picker
                )
                .child(
                    segmented_control().label(copy::SS_CLEARS()).items(split(copy::SS_AFTER())).value(0u32).size(Size::Small).variant(SegmentedControlVariant::Outline)
                )
                .child(
                    radio_group().label(copy::SS_PRESENCE()).items(split(copy::SS_STATES())).value(props.presence)
                        .variant(Prop::bind(move || match props.variant.get() { StatusSetterVariant::List => RadioGroupVariant::List, StatusSetterVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(StatusSetterEvent::Presence(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::SS_CLEAR()).variant(ButtonVariant::Quiet).on_press(move || { line.set(SharedString::default()); cx.emit(StatusSetterEvent::Clear) })
                        )
                        .child(
                            button().label(copy::SS_SET()).variant(ButtonVariant::Primary).on_press(move || cx.emit(StatusSetterEvent::Set(format!("{} {}", emoji.get_untracked(), line.get_untracked()))))
                        )
                )
        })
    })
}
