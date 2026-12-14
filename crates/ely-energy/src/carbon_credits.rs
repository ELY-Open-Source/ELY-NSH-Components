//! 2365 CarbonCredits: carbon allowances: allowances held and their change, held, surrendered and short each year, and a key to buy the shortfall. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, ButtonVariant, StackVariant, StatCardVariant, bar_chart, button, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarbonCredits`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarbonCreditsProps {
    /// Allowances held.
    #[prop(default)]
    pub held: Prop<SharedString>,
    /// The change this quarter.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// The compliance years.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// Held, surrendered and short, one value per year.
    #[prop(default)]
    pub volumes: Prop<Vec<Vec<f64>>>,
    /// A plate or ink.
    #[prop(default)]
    pub variant: Prop<CarbonCreditsVariant>,
}

/// The looks of [`CarbonCredits`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarbonCreditsVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`CarbonCredits`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarbonCreditsEvent {
    /// Buy the shortfall was pressed.
    Buy,
}

/// carbon allowances: allowances held and their change, held, surrendered and short each year, and a key to buy the shortfall.
#[component]
pub fn CarbonCredits(props: CarbonCreditsProps, cx: Scope<CarbonCreditsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::CA_HELD()).value(props.held).delta(props.delta).up(copy::CA_UP()).down(copy::CA_DOWN()).period(copy::CA_PERIOD())
                        .variant(Prop::bind(move || match props.variant.get() { CarbonCreditsVariant::Plate => StatCardVariant::Plate, CarbonCreditsVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::CA_TITLE()).series(split(copy::CA_SERIES())).values(props.volumes).categories(props.years).unit(copy::CA_UNIT()).variant(BarChartVariant::Stacked)
                )
                .child(
                    button().label(copy::CA_BUY()).variant(ButtonVariant::Accent).on_press(move || cx.emit(CarbonCreditsEvent::Buy))
                )
        })
    })
}
