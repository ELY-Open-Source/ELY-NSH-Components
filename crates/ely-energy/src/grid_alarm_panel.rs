//! 2317 GridAlarmPanel: the grid annunciator: a lamp for each alarm, lit while it is active, and keys to acknowledge and silence. (compose df1b3680)

use ely_nsh_base::{ButtonGroupVariant, HeadingVariant, LedIndicatorVariant, StackVariant, button_group, heading, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GridAlarmPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GridAlarmPanelProps {
    /// Each alarm.
    #[prop(default)]
    pub alarms: Prop<Vec<SharedString>>,
    /// The active alarms, by place.
    #[prop(default)]
    pub active: Prop<Vec<u32>>,
    /// Accent or signal lamps.
    #[prop(default)]
    pub variant: Prop<GridAlarmPanelVariant>,
}

/// The looks of [`GridAlarmPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GridAlarmPanelVariant {
    /// Accent lamps.
    #[default]
    Accent,
    /// Signal lamps.
    Signal,
}

/// What a [`GridAlarmPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridAlarmPanelEvent {
    /// Acknowledge was pressed.
    Acknowledge,
    /// Silence was pressed.
    Silence,
}

/// the grid annunciator: a lamp for each alarm, lit while it is active, and keys to acknowledge and silence.
#[component]
pub fn GridAlarmPanel(props: GridAlarmPanelProps, cx: Scope<GridAlarmPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lamps = dynamic(move || stack().variant(StackVariant::Grid).columns(4).children(props.alarms.get().into_iter().enumerate().map(move |(i, a)|
              led_indicator().label(a).lit(props.active.with(|v| v.contains(&(i as u32)))).on(copy::GA_ACTIVE()).off(copy::GA_CLEAR())
                .variant(match props.variant.get() { GridAlarmPanelVariant::Accent => LedIndicatorVariant::Accent, GridAlarmPanelVariant::Signal => LedIndicatorVariant::Signal }).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::GA_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    lamps
                )
                .child(
                    button_group().label(copy::GA_ACTIONS()).items(split(copy::GA_KEYS())).variant(ButtonGroupVariant::Outline)
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { GridAlarmPanelEvent::Acknowledge } else { GridAlarmPanelEvent::Silence }))
                )
        })
    })
}
