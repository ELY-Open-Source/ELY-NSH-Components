//! 2394 WellheadStatus: a wellhead: tubing and casing pressure, a lamp for each valve while it is open, the choke to set, and a held key to shut the well in. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, HoldButtonVariant, LedIndicatorVariant, PanelVariant, StackVariant, SteppedKnobVariant, description_list, hold_button, led_indicator, panel, stack, stepped_knob};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WellheadStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WellheadStatusProps {
    /// The well.
    #[prop(default)]
    pub well: Prop<SharedString>,
    /// Tubing and casing pressure.
    #[prop(default)]
    pub pressures: Prop<Vec<SharedString>>,
    /// The valves open, by place.
    #[prop(default)]
    pub flowing: Prop<Vec<u32>>,
    /// The choke setting.
    #[prop(default)]
    pub choke: Prop<u32>,
    /// Outline or inverse.
    #[prop(default)]
    pub variant: Prop<WellheadStatusVariant>,
}

/// The looks of [`WellheadStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WellheadStatusVariant {
    /// Outline.
    #[default]
    Outline,
    /// Inverse.
    Inverse,
}

/// What a [`WellheadStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WellheadStatusEvent {
    /// The choke changed.
    #[args(setting)]
    Choke(u32),
    /// Shut in was held.
    ShutIn,
}

/// a wellhead: tubing and casing pressure, a lamp for each valve while it is open, the choke to set, and a held key to shut the well in.
#[component]
pub fn WellheadStatus(props: WellheadStatusProps, cx: Scope<WellheadStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let valves = dynamic(move || stack().variant(StackVariant::Row).children(split(copy::WH_VALVES()).into_iter().enumerate().map(move |(i, v)|
              led_indicator().label(v).lit(props.flowing.with(|o| o.contains(&(i as u32)))).on(copy::WH_OPEN()).off(copy::WH_SHUT()).variant(LedIndicatorVariant::Signal).into_element()).collect::<Vec<_>>()));
            panel().title(props.well).meta(copy::WH_META()).variant(PanelVariant::Ruled)
                .child(
                    description_list().terms(split(copy::WH_TERMS())).details(props.pressures).variant(DescriptionListVariant::Cells)
                )
                .child(
                    valves
                )
                .child(
                    stepped_knob().label(copy::WH_CHOKE()).positions(split(copy::WH_CHOKES())).value(props.choke)
                        .variant(Prop::bind(move || match props.variant.get() { WellheadStatusVariant::Outline => SteppedKnobVariant::Outline, WellheadStatusVariant::Inverse => SteppedKnobVariant::Inverse }))
                        .on_change(move |i: &u32| cx.emit(WellheadStatusEvent::Choke(*i)))
                )
                .child(
                    hold_button().label(copy::WH_SHUT_IN()).variant(HoldButtonVariant::Emergency).on_confirm(move || cx.emit(WellheadStatusEvent::ShutIn))
                )
        })
    })
}
