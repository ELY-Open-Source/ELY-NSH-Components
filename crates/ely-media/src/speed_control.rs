//! 2000 SpeedControl: how fast an episode plays: the rate from half to double, and switches to trim silences and lift voices. (compose 91068e5b)

use ely_nsh_base::{PlaybackSpeedVariant, Size, StackVariant, SwitchVariant, playback_speed, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpeedControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeedControlProps {
    /// The rate.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// Silences are trimmed.
    #[prop(default)]
    pub trim: Prop<bool>,
    /// Voices are lifted.
    #[prop(default)]
    pub boost: Prop<bool>,
    /// Segments or a ruler.
    #[prop(default)]
    pub variant: Prop<SpeedControlVariant>,
}

/// The looks of [`SpeedControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeedControlVariant {
    /// Segments.
    #[default]
    Segments,
    /// A ruler.
    Ruler,
}

/// What a [`SpeedControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpeedControlEvent {
    /// The rate changed.
    #[args(rate)]
    Rate(f64),
    /// Trimming changed.
    #[args(on)]
    Trim(bool),
    /// Voice lift changed.
    #[args(on)]
    Boost(bool),
}

/// how fast an episode plays: the rate from half to double, and switches to trim silences and lift voices.
#[component]
pub fn SpeedControl(props: SpeedControlProps, cx: Scope<SpeedControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    playback_speed().label(copy::SC_LABEL()).value(props.rate).normal(copy::SC_NORMAL())
                        .variant(Prop::bind(move || match props.variant.get() { SpeedControlVariant::Segments => PlaybackSpeedVariant::Segments, SpeedControlVariant::Ruler => PlaybackSpeedVariant::Ruler }))
                        .on_change(move |v: &f64| cx.emit(SpeedControlEvent::Rate(*v)))
                )
                .child(
                    switch().label(copy::SC_TRIM()).hint(copy::SC_TRIM_HINT()).on(copy::SC_ON()).off(copy::SC_OFF()).checked(props.trim).variant(SwitchVariant::Fill).size(Size::Small)
                        .on_change(move |v: &bool| cx.emit(SpeedControlEvent::Trim(*v)))
                )
                .child(
                    switch().label(copy::SC_BOOST()).hint(copy::SC_BOOST_HINT()).on(copy::SC_ON()).off(copy::SC_OFF()).checked(props.boost).variant(SwitchVariant::Fill).size(Size::Small)
                        .on_change(move |v: &bool| cx.emit(SpeedControlEvent::Boost(*v)))
                )
        })
    })
}
