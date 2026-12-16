//! 2444 NoiseMap: noise at the monitoring sites: the sites as tabs with their level, the chosen site's level on a lamp bar, and its day against the limit. (compose 5fb7f096)

use ely_nsh_base::{LedBarVariant, SegmentedNavVariant, StackVariant, led_bar, line_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NoiseMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NoiseMapProps {
    /// The monitoring sites.
    #[prop(default)]
    pub sites: Prop<Vec<SharedString>>,
    /// Each site's level now, in dB.
    #[prop(default)]
    pub levels: Prop<Vec<f64>>,
    /// Each site's level through the day, in dB.
    #[prop(default)]
    pub history: Prop<Vec<Vec<f64>>>,
    /// The hour of each history point.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// The limit, in dB.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<NoiseMapVariant>,
}

/// The looks of [`NoiseMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NoiseMapVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`NoiseMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NoiseMapEvent {
    /// A site was chosen.
    #[args(site)]
    Site(u32),
}

/// noise at the monitoring sites: the sites as tabs with their level, the chosen site's level on a lamp bar, and its day against the limit.
#[component]
pub fn NoiseMap(props: NoiseMapProps, cx: Scope<NoiseMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let level = move || props.levels.with(|l| l.get(at.get() as usize).copied().unwrap_or(0.0));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::NM_SITES()).items(props.sites).counts(Prop::bind(move || props.levels.with(|l| l.iter().map(|v| SharedString::from(format!("{v:.0}"))).collect::<Vec<_>>()))).current(Prop::bind(move || at.get())).variant(SegmentedNavVariant::Strip)
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(NoiseMapEvent::Site(*i)) })
                )
                .child(
                    led_bar().label(copy::NM_NOW()).value(Prop::bind(move || (level() / 120.0) as f32)).readout(Prop::bind(move || SharedString::from(copy::NM_READOUT().replace("{db}", &format!("{:.0}", level()))))).segments(24)
                        .variant(Prop::bind(move || match props.variant.get() { NoiseMapVariant::Block => LedBarVariant::Block, NoiseMapVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    line_chart().label(copy::NM_DAY()).series(split(copy::NM_SERIES())).ticks(props.hours).unit(copy::NM_UNIT())
                        .values(Prop::bind(move || { let h = props.history.with(|h| h.get(at.get() as usize).cloned().unwrap_or_default()); let n = h.len(); vec![h, vec![props.limit.get(); n]] }))
                )
        })
    })
}
