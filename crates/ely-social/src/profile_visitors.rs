//! 1895 ProfileVisitors: who has looked at a profile: this week's visits with their change and trace, then the recent visitors with when they came. (compose 514165b9)

use ely_nsh_base::{ListVariant, StackVariant, StatCardVariant, list, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProfileVisitors`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfileVisitorsProps {
    /// Visits this week.
    #[prop(default)]
    pub visits: Prop<SharedString>,
    /// The change on last week, signed.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// Visits per day, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The recent visitors.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each came.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A plate or ink figure.
    #[prop(default)]
    pub variant: Prop<ProfileVisitorsVariant>,
}

/// The looks of [`ProfileVisitors`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfileVisitorsVariant {
    /// A plate figure.
    #[default]
    Plate,
    /// An ink figure.
    Ink,
}

/// What a [`ProfileVisitors`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfileVisitorsEvent {
    /// A visitor was opened.
    #[args(visitor)]
    Select(u32),
}

/// who has looked at a profile: this week's visits with their change and trace, then the recent visitors with when they came.
#[component]
pub fn ProfileVisitors(props: ProfileVisitorsProps, cx: Scope<ProfileVisitorsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::PV_VISITS()).value(props.visits).delta(props.delta).up(copy::PV_UP()).down(copy::PV_DOWN()).period(copy::PV_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { ProfileVisitorsVariant::Plate => StatCardVariant::Plate, ProfileVisitorsVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    list().label(copy::PV_RECENT()).items(props.names).descriptions(props.times).empty(copy::PV_EMPTY()).variant(ListVariant::Rows)
                        .on_select(move |i: &u32| cx.emit(ProfileVisitorsEvent::Select(*i)))
                )
        })
    })
}
