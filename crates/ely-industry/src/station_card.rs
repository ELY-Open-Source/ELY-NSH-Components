//! 2197 StationCard: one work station: its name and operator, whether it runs, parts made on a counter, and the current cycle as a bar. (compose 0b56c0d9)

use ely_nsh_base::{CardVariant, LedIndicatorVariant, ProgressBarVariant, Size, StackVariant, card, counter, led_indicator, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StationCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StationCardProps {
    /// The station.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Who works it.
    #[prop(default)]
    pub operator: Prop<SharedString>,
    /// Parts made this shift.
    #[prop(default)]
    pub parts: Prop<u32>,
    /// The current cycle done, 0 to 100 percent.
    #[prop(default)]
    pub cycle: Prop<f64>,
    /// Whether it runs.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<StationCardVariant>,
}

/// The looks of [`StationCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StationCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`StationCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StationCardEvent {
    /// The station was opened.
    Open,
}

/// one work station: its name and operator, whether it runs, parts made on a counter, and the current cycle as a bar.
#[component]
pub fn StationCard(props: StationCardProps, cx: Scope<StationCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).meta(props.operator).action(copy::SC_OPEN())
                .variant(Prop::bind(move || match props.variant.get() { StationCardVariant::Outline => CardVariant::Outline, StationCardVariant::Ink => CardVariant::Ink, StationCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(StationCardEvent::Open))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::SC_STATE()).lit(props.running).on(copy::SC_RUNNING()).off(copy::SC_STOPPED()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                        .child(
                            counter().label(copy::SC_PARTS()).value(props.parts).places(4u32).size(Size::Small)
                        )
                )
                .child(
                    progress_bar().label(copy::SC_CYCLE()).value(props.cycle).format(copy::SC_CYCLE_DONE()).variant(ProgressBarVariant::Scan)
                )
        })
    })
}
