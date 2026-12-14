//! 2404 PigTracking: a pig in the line: where it is on the run past each valve and station, and when it reaches the receiver. (compose df1b3680)

use ely_nsh_base::{CountdownVariant, HeadingVariant, ScrubberVariant, Size, StackVariant, countdown, heading, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PigTracking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PigTrackingProps {
    /// Where the pig is, in km from the launcher.
    #[prop(default)]
    pub position: Prop<f64>,
    /// The run's length, in km.
    #[prop(default)]
    pub length: Prop<f64>,
    /// Each valve or station, in km.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// Each one's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When it reaches the receiver, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub arrival: Prop<f64>,
    /// Chapters or a rail.
    #[prop(default)]
    pub variant: Prop<PigTrackingVariant>,
}

/// The looks of [`PigTracking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PigTrackingVariant {
    /// Chapters.
    #[default]
    Chapters,
    /// A rail.
    Rail,
}

/// a pig in the line: where it is on the run past each valve and station, and when it reaches the receiver.
#[component]
pub fn PigTracking(props: PigTrackingProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PT_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    scrubber().label(copy::PT_RUN()).value(props.position).duration(props.length).buffered(props.position).marks(props.marks).chapters(props.names).buffer_label(copy::PT_TRAVELLED())
                        .variant(Prop::bind(move || match props.variant.get() { PigTrackingVariant::Chapters => ScrubberVariant::Chapters, PigTrackingVariant::Rail => ScrubberVariant::Rail }))
                )
                .child(
                    countdown().label(copy::PT_ARRIVAL()).target(props.arrival).units(split(copy::PT_UNITS())).done(copy::PT_ARRIVED()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
