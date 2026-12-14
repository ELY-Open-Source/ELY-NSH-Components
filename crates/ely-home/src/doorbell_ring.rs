//! 1543 DoorbellRing: someone rang: the doorbell's snapshot with the time, and keys to answer, send a quick reply or ignore. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, HeadingVariant, ImageVariant, StackVariant, button_group, heading, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoorbellRing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoorbellRingProps {
    /// The snapshot.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// When it rang.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A frame or plate.
    #[prop(default)]
    pub variant: Prop<DoorbellRingVariant>,
}

/// The looks of [`DoorbellRing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoorbellRingVariant {
    /// A frame.
    #[default]
    Frame,
    /// A plate.
    Plate,
}

/// What a [`DoorbellRing`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DoorbellRingEvent {
    /// A key was pressed: 0 answer, 1 quick reply, 2 ignore.
    #[args(action)]
    Act(u32),
}

/// someone rang: the doorbell's snapshot with the time, and keys to answer, send a quick reply or ignore.
#[component]
pub fn DoorbellRing(props: DoorbellRingProps, cx: Scope<DoorbellRingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DB_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    image().src(props.src).alt(copy::DB_ALT()).caption(props.time).fallback(copy::DB_FALLBACK()).ratio(1.333)
                        .variant(Prop::bind(move || match props.variant.get() { DoorbellRingVariant::Frame => ImageVariant::Frame, DoorbellRingVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    button_group().label(copy::DB_ACTIONS()).items(split(copy::DB_KEYS())).variant(ButtonGroupVariant::Primary).on_press(move |k: &u32| cx.emit(DoorbellRingEvent::Act(*k)))
                )
        })
    })
}
