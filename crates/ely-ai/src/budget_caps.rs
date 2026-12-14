//! 2623 BudgetCaps: spend caps by team: each team's spend against its cap with a lamp once it passes it, the cap to change, and a key to save the caps. (compose 56501100)

use ely_nsh_base::{ButtonVariant, HeadingVariant, LedIndicatorVariant, NumberFieldVariant, NumberRange, ProgressBarVariant, Size, StackVariant, button, heading, led_indicator, number_field, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BudgetCaps`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BudgetCapsProps {
    /// Each team.
    #[prop(default)]
    pub teams: Prop<Vec<SharedString>>,
    /// Each team's spend this month.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// Each team's cap.
    #[prop(default)]
    pub caps: Prop<Vec<f64>>,
    /// A fill, cells or a scan.
    #[prop(default)]
    pub variant: Prop<BudgetCapsVariant>,
}

/// The looks of [`BudgetCaps`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BudgetCapsVariant {
    /// A fill.
    #[default]
    Fill,
    /// Cells.
    Cells,
    /// A scan.
    Scan,
}

/// What a [`BudgetCaps`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BudgetCapsEvent {
    /// A cap changed.
    #[args(team, cap)]
    Cap(u32, f64),
    /// Save was pressed.
    Save,
}

/// spend caps by team: each team's spend against its cap with a lamp once it passes it, the cap to change, and a key to save the caps.
#[component]
pub fn BudgetCaps(props: BudgetCapsProps, cx: Scope<BudgetCapsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.teams.get().into_iter().enumerate().map(move |(i, t)| {
              let used = props.used.with(|u| u.get(i).copied().unwrap_or(0.0)); let cap = props.caps.with(|c| c.get(i).copied().unwrap_or(0.0));
              stack().variant(StackVariant::Row)
                .child(progress_bar().label(t.clone()).value(if cap <= 0.0 { 0.0 } else { (used / cap * 100.0).clamp(0.0, 100.0) }).format(copy::BU_PERCENT()).size(Size::Small)
                  .variant(match props.variant.get() { BudgetCapsVariant::Fill => ProgressBarVariant::Fill, BudgetCapsVariant::Cells => ProgressBarVariant::Cells, BudgetCapsVariant::Scan => ProgressBarVariant::Scan }))
                .child(led_indicator().label(copy::BU_OVER()).lit(used > cap).on(copy::BU_YES()).off(copy::BU_NO()).variant(LedIndicatorVariant::Accent).size(Size::Small))
                .child(number_field().label(t).value(cap).range(NumberRange::new(0.0, 100000.0, 100.0)).units(vec![SharedString::from(copy::BU_CURRENCY())]).variant(NumberFieldVariant::Currency).size(Size::Small)
                  .on_change(move |v: &f64| cx.emit(BudgetCapsEvent::Cap(i as u32, *v)))).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::BU_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
                .child(
                    button().label(copy::BU_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(BudgetCapsEvent::Save))
                )
        })
    })
}
