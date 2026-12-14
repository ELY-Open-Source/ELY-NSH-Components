//! 1661 RearEntertainment: the rear screens: shows to swipe through, the rear volume, and a key to play the one shown in the back. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, CarouselVariant, Size, StackVariant, button, carousel, stack, volume_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RearEntertainment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RearEntertainmentProps {
    /// Each show's picture.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each show.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The rear volume, 0 to 1.
    #[prop(default)]
    pub volume: Prop<f64>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<RearEntertainmentVariant>,
}

/// The looks of [`RearEntertainment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RearEntertainmentVariant {
    /// Full slides.
    #[default]
    Full,
    /// Peeking slides.
    Peek,
}

/// What a [`RearEntertainment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RearEntertainmentEvent {
    /// Play in the back was pressed.
    #[args(show)]
    Play(u32),
    /// The rear volume moved.
    #[args(level)]
    Volume(f64),
}

/// the rear screens: shows to swipe through, the rear volume, and a key to play the one shown in the back.
#[component]
pub fn RearEntertainment(props: RearEntertainmentProps, cx: Scope<RearEntertainmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(0_u32);
            stack().variant(StackVariant::Column)
                .child(
                    carousel().label(copy::RE_LABEL()).images(props.images).captions(props.titles).value(Prop::bind(move || shown.get())).labels(split(copy::RE_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { RearEntertainmentVariant::Full => CarouselVariant::Full, RearEntertainmentVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| shown.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            volume_control().label(copy::RE_VOLUME()).value(props.volume).mute(copy::RE_MUTE()).unmute(copy::RE_UNMUTE()).size(Size::Small)
                                .on_change(move |v: &f64| cx.emit(RearEntertainmentEvent::Volume(*v)))
                        )
                        .child(
                            button().label(copy::RE_PLAY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RearEntertainmentEvent::Play(shown.get())))
                        )
                )
        })
    })
}
