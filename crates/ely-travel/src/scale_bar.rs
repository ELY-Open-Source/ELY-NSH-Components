//! 1809 ScaleBar: the map's scale: a rule with the distance it stands for over it, in metric or imperial. (compose cd2e5442)

use ely_nsh_base::{DividerVariant, SegmentedControlVariant, Size, StackVariant, divider, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScaleBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScaleBarProps {
    /// The distance the rule stands for, in metres.
    #[prop(default)]
    pub metres: Prop<f64>,
    /// 0 metric, 1 imperial.
    #[prop(default)]
    pub unit: Prop<u32>,
    /// A thin or heavy rule.
    #[prop(default)]
    pub variant: Prop<ScaleBarVariant>,
}

/// The looks of [`ScaleBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScaleBarVariant {
    /// A thin rule.
    #[default]
    Rule,
    /// A heavy rule.
    Heavy,
}

/// What a [`ScaleBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScaleBarEvent {
    /// The unit changed.
    #[args(unit)]
    Unit(u32),
}

/// the map's scale: a rule with the distance it stands for over it, in metric or imperial.
#[component]
pub fn ScaleBar(props: ScaleBarProps, cx: Scope<ScaleBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let unit = signal(props.unit.get_untracked());
            effect(move || unit.set(props.unit.get()));
            let length = move || {
              let a = ely_nsh_base::copy::parts(copy::SB_ABBR()).into_iter().collect::<Vec<_>>();
              let m = props.metres.get();
              let (v, u) = if unit.get() == 0 { if m >= 1000.0 { (m / 1000.0, 1) } else { (m, 0) } } else { let ft = m * 3.28084; if ft >= 5280.0 { (ft / 5280.0, 3) } else { (ft, 2) } };
              SharedString::from(format!("{} {}", if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.1}") }, a.get(u).cloned().unwrap_or_default()))
            };
            stack().variant(StackVariant::Column)
                .child(
                    divider().label(Prop::bind(length))
                        .variant(Prop::bind(move || match props.variant.get() { ScaleBarVariant::Rule => DividerVariant::Rule, ScaleBarVariant::Heavy => DividerVariant::Heavy }))
                )
                .child(
                    segmented_control().label(copy::SB_UNIT()).items(split(copy::SB_UNITS())).value(Prop::bind(move || unit.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| { unit.set(*i); cx.emit(ScaleBarEvent::Unit(*i)) })
                )
        })
    })
}
