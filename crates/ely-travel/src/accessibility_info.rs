//! 1760 AccessibilityInfo: getting through a station without steps: a lamp for each access feature, lit while it works, and a note on where to find help. (compose f117ead0)

use ely_nsh_base::{CalloutVariant, HeadingVariant, LedIndicatorVariant, StackVariant, callout, heading, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccessibilityInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccessibilityInfoProps {
    /// The access features.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// The features that work, by index.
    #[prop(default)]
    pub working: Prop<Vec<u32>>,
    /// Where to find help.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// Signal or ink lamps.
    #[prop(default)]
    pub variant: Prop<AccessibilityInfoVariant>,
}

/// The looks of [`AccessibilityInfo`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccessibilityInfoVariant {
    /// Signal lamps.
    #[default]
    Signal,
    /// Ink lamps.
    Ink,
}

/// getting through a station without steps: a lamp for each access feature, lit while it works, and a note on where to find help.
#[component]
pub fn AccessibilityInfo(props: AccessibilityInfoProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamps = dynamic(move || {
              let on = props.working.get();
              let look = match props.variant.get() { AccessibilityInfoVariant::Signal => LedIndicatorVariant::Signal, AccessibilityInfoVariant::Ink => LedIndicatorVariant::Ink };
              stack().variant(StackVariant::Grid).columns(2).children(props.features.get().into_iter().enumerate().map(|(i, f)| led_indicator().label(f).lit(on.contains(&(i as u32))).on(copy::AI_OK()).off(copy::AI_OUT()).variant(look).into_element()).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AI_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    lamps
                )
                .child(
                    callout().title(copy::AI_HELP()).body(props.note).variant(CalloutVariant::Note)
                )
        })
    })
}
