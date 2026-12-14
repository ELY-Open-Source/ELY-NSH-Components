//! 2411 LngTerminal: an LNG terminal: each storage tank's level on a dial, the send-out rate, the ship at the berth and how far its unloading has come. (compose df1b3680)

use ely_nsh_base::{GaugeChartVariant, HeadingVariant, MonoReadoutVariant, ProgressBarVariant, Size, StackVariant, gauge_chart, heading, mono_readout, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LngTerminal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LngTerminalProps {
    /// Each storage tank.
    #[prop(default)]
    pub tanks: Prop<Vec<SharedString>>,
    /// Each tank's level, in percent.
    #[prop(default)]
    pub levels: Prop<Vec<f64>>,
    /// The send-out rate.
    #[prop(default)]
    pub sendout: Prop<SharedString>,
    /// The ship at the berth.
    #[prop(default)]
    pub ship: Prop<SharedString>,
    /// How much of its cargo is unloaded, in percent.
    #[prop(default)]
    pub unloaded: Prop<f64>,
    /// Arcs or meters.
    #[prop(default)]
    pub variant: Prop<LngTerminalVariant>,
}

/// The looks of [`LngTerminal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LngTerminalVariant {
    /// Arcs.
    #[default]
    Arc,
    /// Meters.
    Meter,
}

/// an LNG terminal: each storage tank's level on a dial, the send-out rate, the ship at the berth and how far its unloading has come.
#[component]
pub fn LngTerminal(props: LngTerminalProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let dials = dynamic(move || stack().variant(StackVariant::Row).children(props.tanks.get().into_iter().enumerate().map(move |(i, t)|
              gauge_chart().label(t).value(props.levels.with(|l| l.get(i).copied().unwrap_or(0.0))).max(100.0).unit(copy::LN_PERCENT()).marks(split(copy::LN_MARKS())).size(Size::Small)
                .variant(match props.variant.get() { LngTerminalVariant::Arc => GaugeChartVariant::Arc, LngTerminalVariant::Meter => GaugeChartVariant::Meter }).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::LN_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    dials
                )
                .child(
                    mono_readout().label(copy::LN_SENDOUT()).value(props.sendout).unit(copy::LN_UNIT()).places(6).variant(MonoReadoutVariant::Frame)
                )
                .child(
                    progress_bar().label(Prop::bind(move || SharedString::from(copy::LN_UNLOADING().replace("{ship}", &props.ship.get())))).value(props.unloaded).format(copy::LN_FORMAT()).variant(ProgressBarVariant::Scan)
                )
        })
    })
}
