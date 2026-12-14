//! 2079 DamageNumbers: the hits just dealt as numbers, critical ones marked in vermilion, the run of hits as bars, and the total. (compose d6285785)

use ely_nsh_base::{BadgeVariant, NumberDisplayVariant, Size, SparklineVariant, StackVariant, badge, number_display, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DamageNumbers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DamageNumbersProps {
    /// The damage of each recent hit, oldest first.
    #[prop(default)]
    pub hits: Prop<Vec<f64>>,
    /// Which hits were critical.
    #[prop(default)]
    pub crits: Prop<Vec<u32>>,
    /// Bars or a line.
    #[prop(default)]
    pub variant: Prop<DamageNumbersVariant>,
}

/// The looks of [`DamageNumbers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DamageNumbersVariant {
    /// Bars.
    #[default]
    Bars,
    /// A line.
    Line,
}

/// the hits just dealt as numbers, critical ones marked in vermilion, the run of hits as bars, and the total.
#[component]
pub fn DamageNumbers(props: DamageNumbersProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = dynamic(move || stack().variant(StackVariant::Row).children(props.hits.get().into_iter().enumerate().map(move |(i, v)| {
              let crit = props.crits.with(|c| c.contains(&(i as u32)));
              badge().label(SharedString::from(format!("{v:.0}"))).announce(if crit { copy::DN_CRIT() } else { SharedString::default() }).size(Size::Small)
                .variant(if crit { BadgeVariant::Accent } else { BadgeVariant::Ink }).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    marks
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::DN_TOTAL()).value(Prop::bind(move || props.hits.with(|h| h.iter().sum::<f64>()))).decimals(0u32).variant(NumberDisplayVariant::Plain)
                        )
                        .child(
                            sparkline().label(copy::DN_TREND()).values(props.hits)
                                .variant(Prop::bind(move || match props.variant.get() { DamageNumbersVariant::Bars => SparklineVariant::Bars, DamageNumbersVariant::Line => SparklineVariant::Line }))
                        )
                )
        })
    })
}
