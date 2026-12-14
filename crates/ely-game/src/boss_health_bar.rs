//! 2084 BossHealthBar: a boss fight's bar across the screen: the boss's name and title, its health in cells broken at each phase, and the phase reached. (compose d6285785)

use ely_nsh_base::{BadgeVariant, HeadingVariant, ProgressBarVariant, Size, StackVariant, badge, heading, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BossHealthBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BossHealthBarProps {
    /// The boss's name.
    #[prop(default)]
    pub boss: Prop<SharedString>,
    /// Its title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Health left, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// How many phases the fight has.
    #[prop(default)]
    pub phases: Prop<u32>,
    /// Cells or a fill.
    #[prop(default)]
    pub variant: Prop<BossHealthBarVariant>,
}

/// The looks of [`BossHealthBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BossHealthBarVariant {
    /// Cells.
    #[default]
    Cells,
    /// A fill.
    Fill,
}

/// a boss fight's bar across the screen: the boss's name and title, its health in cells broken at each phase, and the phase reached.
#[component]
pub fn BossHealthBar(props: BossHealthBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let phase = move || { let n = props.phases.get().max(1); (((100.0 - props.value.get().clamp(0.0, 100.0)) / 100.0 * n as f64) as u32).min(n - 1) + 1 };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.boss).index(props.title).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().variant(BadgeVariant::Live).size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(copy::BB_PHASE().replace("{n}", &phase().to_string()).replace("{total}", &props.phases.get().max(1).to_string()))))
                        )
                )
                .child(
                    progress_bar().label(props.boss).value(props.value).format(copy::BB_PERCENT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { BossHealthBarVariant::Cells => ProgressBarVariant::Cells, BossHealthBarVariant::Fill => ProgressBarVariant::Fill }))
                )
        })
    })
}
