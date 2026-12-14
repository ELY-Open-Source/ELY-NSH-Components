//! 0763 RouteOptimizer: a route before and after optimising: the distance and time saved as figures with their trends, the new stop order with arrival times on a rail, applied with a working key. (compose ad5a89da)

use ely_nsh_base::{LoadingButtonVariant, StackVariant, StatCardVariant, TimelineVariant, loading_button, stack, stat_card, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RouteOptimizer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RouteOptimizerProps {
    /// The stops in the optimised order.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// The arrival at each.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Kilometres and minutes saved, signed.
    #[prop(default)]
    pub saved: Prop<Vec<SharedString>>,
    /// Route length over the last runs.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The route is being applied.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Plate or ink figures.
    #[prop(default)]
    pub variant: Prop<RouteOptimizerVariant>,
}

/// The looks of [`RouteOptimizer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RouteOptimizerVariant {
    /// Plate figures.
    #[default]
    Plate,
    /// Ink figures.
    Ink,
}

/// What a [`RouteOptimizer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RouteOptimizerEvent {
    /// The optimised route was applied.
    Apply,
}

/// a route before and after optimising: the distance and time saved as figures with their trends, the new stop order with arrival times on a rail, applied with a working key.
#[component]
pub fn RouteOptimizer(props: RouteOptimizerProps, cx: Scope<RouteOptimizerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { RouteOptimizerVariant::Plate => StatCardVariant::Plate, RouteOptimizerVariant::Ink => StatCardVariant::Ink };
            let at = move |i: usize| props.saved.with(|s| s.get(i).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            stat_card().label(copy::RO_DISTANCE()).value(Prop::bind(move || at(0))).up(copy::RO_UP()).down(copy::RO_DOWN()).trend(props.trend).variant(Prop::bind(look))
                        )
                        .child(
                            stat_card().label(copy::RO_TIME()).value(Prop::bind(move || at(1))).up(copy::RO_UP()).down(copy::RO_DOWN()).variant(Prop::bind(look))
                        )
                )
                .child(
                    timeline().label(copy::RO_ORDER()).events(props.stops).times(props.times).now(copy::RO_NOW()).current(0).variant(TimelineVariant::Ledger)
                )
                .child(
                    loading_button().label(copy::RO_APPLY()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(RouteOptimizerEvent::Apply))
                )
        })
    })
}
