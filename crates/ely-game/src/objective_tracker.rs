//! 2078 ObjectiveTracker: the quest being tracked: its name, its steps on a track with the done ones filled, how many are done, and a key to pin it. (compose d6285785)

use ely_nsh_base::{HeadingVariant, PanelVariant, Size, StepIndicatorVariant, heading, panel, step_indicator, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ObjectiveTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ObjectiveTrackerProps {
    /// The quest's name.
    #[prop(default)]
    pub quest: Prop<SharedString>,
    /// Its steps, in order.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// How many are done.
    #[prop(default)]
    pub done: Prop<u32>,
    /// Whether it stays on screen.
    #[prop(default)]
    pub pinned: Prop<bool>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<ObjectiveTrackerVariant>,
}

/// The looks of [`ObjectiveTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ObjectiveTrackerVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`ObjectiveTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ObjectiveTrackerEvent {
    /// The pin was toggled.
    #[args(pinned)]
    Pin(bool),
}

/// the quest being tracked: its name, its steps on a track with the done ones filled, how many are done, and a key to pin it.
#[component]
pub fn ObjectiveTracker(props: ObjectiveTrackerProps, cx: Scope<ObjectiveTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::OT_TITLE()).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::OT_COUNT().replace("{n}", &props.done.get().to_string()).replace("{total}", &props.steps.with(|s| s.len()).to_string()))))
                .child(
                    heading().text(props.quest).variant(HeadingVariant::Section)
                )
                .child(
                    step_indicator().items(props.steps).value(props.done).step_label(copy::OT_STEP()).complete(copy::OT_DONE()).current(copy::OT_NOW()).upcoming(copy::OT_NEXT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ObjectiveTrackerVariant::Stops => StepIndicatorVariant::Stops, ObjectiveTrackerVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    toggle_button().label(copy::OT_PIN()).pressed(props.pinned).size(Size::Small).on_change(move |v: &bool| cx.emit(ObjectiveTrackerEvent::Pin(*v)))
                )
        })
    })
}
