//! 2077 CompassBar: the heading as a strip from 0 to 360 with goals marked on it, the point of the compass, and the bearing in degrees. (compose d6285785)

use ely_nsh_base::{HeadingVariant, ScrubberVariant, Size, StackVariant, heading, mono_readout, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompassBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompassBarProps {
    /// Where the player faces, in degrees.
    #[prop(default)]
    pub heading: Prop<f64>,
    /// Each goal's bearing, in degrees.
    #[prop(default)]
    pub bearings: Prop<Vec<f64>>,
    /// Each goal's name.
    #[prop(default)]
    pub goals: Prop<Vec<SharedString>>,
    /// A rail or named stops.
    #[prop(default)]
    pub variant: Prop<CompassBarVariant>,
}

/// The looks of [`CompassBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompassBarVariant {
    /// A rail.
    #[default]
    Rail,
    /// Named stops.
    Stops,
}

/// What a [`CompassBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompassBarEvent {
    /// The heading was dragged.
    #[args(heading)]
    Turn(f64),
}

/// the heading as a strip from 0 to 360 with goals marked on it, the point of the compass, and the bearing in degrees.
#[component]
pub fn CompassBar(props: CompassBarProps, cx: Scope<CompassBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            const TURN: f64 = 360.0;
            let point = move || { let i = ((props.heading.get().rem_euclid(TURN) + 22.5) / 45.0) as usize % 8; ely_nsh_base::copy::parts(copy::CB_POINTS()).into_iter().nth(i).unwrap_or_default() };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(Prop::bind(move || SharedString::from(point()))).variant(HeadingVariant::Section)
                        )
                        .child(
                            mono_readout().label(copy::CB_BEARING()).value(Prop::bind(move || SharedString::from(format!("{:03.0}", props.heading.get().rem_euclid(TURN))))).unit(copy::CB_DEGREES()).places(3u32).size(Size::Small)
                        )
                )
                .child(
                    scrubber().label(copy::CB_LABEL()).value(props.heading).duration(TURN).marks(props.bearings).chapters(props.goals)
                        .variant(Prop::bind(move || match props.variant.get() { CompassBarVariant::Rail => ScrubberVariant::Rail, CompassBarVariant::Stops => ScrubberVariant::Chapters }))
                        .on_seek(move |v: &f64| cx.emit(CompassBarEvent::Turn(*v)))
                )
        })
    })
}
