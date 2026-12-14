//! 0814 KpiWallboard: the operation's numbers for a wall screen: a running clock, a grid of figures each with change and trend, and a status bar along the foot. (compose ad5a89da)

use ely_nsh_base::{ClockDisplayVariant, StackVariant, StatCardVariant, StatusBarVariant, clock_display, stack, stat_card, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KpiWallboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KpiWallboardProps {
    /// The figures.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each figure's value.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Each figure's change, signed.
    #[prop(default)]
    pub deltas: Prop<Vec<SharedString>>,
    /// Each figure's recent values.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f32>>>,
    /// The status bar's readings.
    #[prop(default)]
    pub status: Prop<Vec<SharedString>>,
    /// The time now in seconds after midnight.
    #[prop(default)]
    pub time: Prop<u32>,
    /// Plate or ink figures.
    #[prop(default)]
    pub variant: Prop<KpiWallboardVariant>,
}

/// The looks of [`KpiWallboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KpiWallboardVariant {
    /// Plate figures.
    #[default]
    Plate,
    /// Ink figures.
    Ink,
}

/// the operation's numbers for a wall screen: a running clock, a grid of figures each with change and trend, and a status bar along the foot.
#[component]
pub fn KpiWallboard(props: KpiWallboardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let tiles = dynamic(move || stack().variant(StackVariant::Grid).columns(2).children(props.names.get().into_iter().enumerate().map(|(i, name)|
                stat_card().label(name).value(props.values.with(|v| at(v, i))).delta(props.deltas.with(|d| at(d, i))).up(copy::KW_UP()).down(copy::KW_DOWN()).period(copy::KW_PERIOD())
                    .trend(props.trends.with(|t| t.get(i).cloned().unwrap_or_default()))
                    .variant(match props.variant.get() { KpiWallboardVariant::Plate => StatCardVariant::Plate, KpiWallboardVariant::Ink => StatCardVariant::Ink })
            )).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    clock_display().label(copy::KW_CLOCK()).value(props.time).modes(split(copy::KW_MODES())).mode(0).labels(split(copy::KW_LAMPS())).connected(true).variant(ClockDisplayVariant::Led)
                )
                .child(
                    tiles
                )
                .child(
                    status_bar().label(copy::KW_STATUS()).items(split(copy::KW_STATUS_NAMES())).values(props.status).variant(StatusBarVariant::Ink)
                )
        })
    })
}
