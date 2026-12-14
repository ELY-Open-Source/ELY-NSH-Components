//! 2082 CooldownRing: one ability recharging: a ring sweeping back to full, the seconds left in its middle, and its name under it. (compose d6285785)

use ely_nsh_base::{ProgressRingVariant, Size, progress_ring};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CooldownRing`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CooldownRingProps {
    /// The ability.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Seconds left.
    #[prop(default)]
    pub left: Prop<f64>,
    /// The full cooldown, in seconds.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<CooldownRingVariant>,
    /// The ring's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CooldownRing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CooldownRingVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// one ability recharging: a ring sweeping back to full, the seconds left in its middle, and its name under it.
#[component]
pub fn CooldownRing(props: CooldownRingProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            progress_ring().label(props.name).size(props.size)
                .value(Prop::bind(move || { let t = props.total.get(); if t <= 0.0 { 100.0 } else { ((1.0 - props.left.get() / t) * 100.0).clamp(0.0, 100.0) } }))
                .format(Prop::bind(move || SharedString::from(if props.left.get() <= 0.0 { copy::CR_READY().to_string() } else { copy::CR_LEFT().replace("{s}", &format!("{:.0}", props.left.get().ceil())) })))
                .variant(Prop::bind(move || match props.variant.get() { CooldownRingVariant::Ticks => ProgressRingVariant::Ticks, CooldownRingVariant::Segments => ProgressRingVariant::Segments }))
        })
    })
}
