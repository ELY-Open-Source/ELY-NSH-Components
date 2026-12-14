//! 2473 CongestionIndex: the city congestion index: the index now with its change and trace, its level as a badge, and today against a usual day by hour. (compose 13cd6e1b)

use ely_nsh_base::{BadgeVariant, StackVariant, StatCardVariant, badge, line_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CongestionIndex`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CongestionIndexProps {
    /// The index now, 1 free to 10 gridlock.
    #[prop(default)]
    pub index: Prop<f64>,
    /// The change against last week, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Today's index by hour.
    #[prop(default)]
    pub today: Prop<Vec<f64>>,
    /// A usual day's index by hour.
    #[prop(default)]
    pub usual: Prop<Vec<f64>>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// A plate or ink card.
    #[prop(default)]
    pub variant: Prop<CongestionIndexVariant>,
}

/// The looks of [`CongestionIndex`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CongestionIndexVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// the city congestion index: the index now with its change and trace, its level as a badge, and today against a usual day by hour.
#[component]
pub fn CongestionIndex(props: CongestionIndexProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let level = move || { let v = props.index.get(); if v < 3.0 { 0 } else if v < 5.0 { 1 } else if v < 7.0 { 2 } else { 3 } };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            stat_card().label(copy::CI_INDEX()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.index.get())))).delta(props.change).up(copy::CI_UP()).down(copy::CI_DOWN()).period(copy::CI_PERIOD())
                                .trend(Prop::bind(move || props.today.with(|t| t.iter().map(|x| *x as f32).collect::<Vec<_>>())))
                                .variant(Prop::bind(move || match props.variant.get() { CongestionIndexVariant::Plate => StatCardVariant::Plate, CongestionIndexVariant::Ink => StatCardVariant::Ink }))
                        )
                        .child(
                            badge().label(Prop::bind(move || nth(copy::CI_LEVELS(), level()))).variant(Prop::bind(move || if level() >= 2 { BadgeVariant::Accent } else { BadgeVariant::Outline }))
                        )
                )
                .child(
                    line_chart().label(copy::CI_DAY()).series(split(copy::CI_SERIES())).values(Prop::bind(move || vec![props.today.get(), props.usual.get()])).ticks(props.hours)
                )
        })
    })
}
