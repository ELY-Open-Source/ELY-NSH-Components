//! 2265 AlarmShelving: shelving a nuisance alarm: the alarm, how long to shelve it, why, and a key to shelve it, or the time it returns and a key to unshelve. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, SegmentedControlVariant, Size, StackVariant, button, caption, label, segmented_control, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmShelving`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmShelvingProps {
    /// The alarm's tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// The alarm's message.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// When it returns, empty when not shelved.
    #[prop(default)]
    pub until: Prop<SharedString>,
    /// Outline or solid choices.
    #[prop(default)]
    pub variant: Prop<AlarmShelvingVariant>,
}

/// The looks of [`AlarmShelving`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmShelvingVariant {
    /// Outline choices.
    #[default]
    Outline,
    /// Solid choices.
    Solid,
}

/// What a [`AlarmShelving`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmShelvingEvent {
    /// The alarm was shelved.
    #[args(duration, reason)]
    Shelve(u32, String),
    /// The alarm was put back.
    Unshelve,
}

/// shelving a nuisance alarm: the alarm, how long to shelve it, why, and a key to shelve it, or the time it returns and a key to unshelve.
#[component]
pub fn AlarmShelving(props: AlarmShelvingProps, cx: Scope<AlarmShelvingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(0u32);
            let why = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    label().text(props.tag).note(props.message)
                )
                .child(
                    dynamic(move || if props.until.with(|u| u.is_empty()) {
                        stack().variant(StackVariant::Column)
                        .child(segmented_control().label(copy::AS_FOR()).items(split(copy::AS_SPANS())).value(Prop::bind(move || span.get())).size(Size::Small)
                        .variant(match props.variant.get() { AlarmShelvingVariant::Outline => SegmentedControlVariant::Outline, AlarmShelvingVariant::Solid => SegmentedControlVariant::Solid })
                        .on_change(move |i: &u32| span.set(*i)))
                        .child(text_area().label(copy::AS_WHY()).placeholder(copy::AS_WHY_HINT()).value(Prop::bind(move || SharedString::from(why.get()))).on_change(move |v: &String| why.set(v.clone())))
                        .child(button().label(copy::AS_SHELVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || why.with(|w| w.trim().is_empty())))
                        .on_press(move || cx.emit(AlarmShelvingEvent::Shelve(span.get_untracked(), why.get_untracked())))).into_element()
                        } else {
                        stack().variant(StackVariant::Row)
                        .child(caption().text(SharedString::from(copy::AS_UNTIL().replace("{time}", &props.until.get()))).variant(CaptionVariant::Note))
                        .child(button().label(copy::AS_UNSHELVE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(AlarmShelvingEvent::Unshelve))).into_element()
                        })
                )
        })
    })
}
