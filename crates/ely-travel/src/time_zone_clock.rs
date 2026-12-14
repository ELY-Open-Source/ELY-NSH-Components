//! 1833 TimeZoneClock: home and away: two running clocks, the zone where the trip goes picked from a list, and the hours between them. (compose f117ead0)

use ely_nsh_base::{ClockDisplayVariant, StackVariant, TextVariant, TimezonePickerVariant, clock_display, stack, text, timezone_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimeZoneClock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimeZoneClockProps {
    /// The time at home and there, as seconds after midnight.
    #[prop(default)]
    pub times: Prop<Vec<u32>>,
    /// Each zone: its name and its offset from UTC.
    #[prop(default)]
    pub zones: Prop<Vec<Vec<SharedString>>>,
    /// The zone there.
    #[prop(default)]
    pub zone: Prop<SharedString>,
    /// Lit or LCD clocks.
    #[prop(default)]
    pub variant: Prop<TimeZoneClockVariant>,
}

/// The looks of [`TimeZoneClock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimeZoneClockVariant {
    /// Lit clocks.
    #[default]
    Led,
    /// LCD clocks.
    Lcd,
}

/// What a [`TimeZoneClock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeZoneClockEvent {
    /// Another zone was picked.
    #[args(zone)]
    Zone(String),
}

/// home and away: two running clocks, the zone where the trip goes picked from a list, and the hours between them.
#[component]
pub fn TimeZoneClock(props: TimeZoneClockProps, cx: Scope<TimeZoneClockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |i: usize| props.times.with(|t| t.get(i).copied().unwrap_or(0));
            let look = move || match props.variant.get() { TimeZoneClockVariant::Led => ClockDisplayVariant::Led, TimeZoneClockVariant::Lcd => ClockDisplayVariant::Lcd };
            let gap = move || { let d = (at(1) as i64 - at(0) as i64) / 3600; SharedString::from(copy::TZ_GAP().replace("{hours}", &format!("{d:+}"))) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            clock_display().label(copy::TZ_HOME()).value(Prop::bind(move || at(0))).modes(split(copy::TZ_MODES())).labels(split(copy::TZ_WORDS())).variant(Prop::bind(look))
                        )
                        .child(
                            clock_display().label(copy::TZ_THERE()).value(Prop::bind(move || at(1))).modes(split(copy::TZ_MODES())).labels(split(copy::TZ_WORDS())).variant(Prop::bind(look))
                        )
                )
                .child(
                    timezone_picker().label(copy::TZ_ZONE()).zones(props.zones).value(Prop::bind(move || Some(props.zone.get()))).placeholder(copy::TZ_PICK()).clear(copy::TZ_CLEAR()).variant(TimezonePickerVariant::Outline)
                        .on_change(move |z: &String| cx.emit(TimeZoneClockEvent::Zone(z.clone())))
                )
                .child(
                    text().text(Prop::bind(gap)).variant(TextVariant::Muted)
                )
        })
    })
}
