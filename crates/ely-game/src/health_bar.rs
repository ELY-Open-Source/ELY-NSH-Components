//! 2071 HealthBar: a vital bar: what it measures with the amount left out of the most, the bar filling to it, and a warning once it runs low. (compose d6285785)

use ely_nsh_base::{CaptionVariant, ProgressBarVariant, Size, StackVariant, caption, label, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HealthBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HealthBarProps {
    /// What is left.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The most it holds.
    #[prop(default)]
    pub max: Prop<f64>,
    /// Health, mana or stamina.
    #[prop(default)]
    pub variant: Prop<HealthBarVariant>,
    /// The bar's height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`HealthBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HealthBarVariant {
    /// Health: a solid fill.
    #[default]
    Health,
    /// Mana: lit cells.
    /// Alias 2072 ManaBar: the mana bar: what is left of the most, in lit cells.
    Mana,
    /// Stamina: lit cells.
    /// Alias 2073 StaminaBar: the stamina bar: what is left of the most, in lit cells.
    Stamina,
}

/// a vital bar: what it measures with the amount left out of the most, the bar filling to it, and a warning once it runs low.
#[component]
pub fn HealthBar(props: HealthBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = move || SharedString::from(match props.variant.get() { HealthBarVariant::Health => copy::HB_HEALTH(), HealthBarVariant::Mana => copy::HB_MANA(), HealthBarVariant::Stamina => copy::HB_STAMINA() });
            let share = move || { let m = props.max.get(); if m <= 0.0 { 0.0 } else { (props.value.get() / m * 100.0).clamp(0.0, 100.0) } };
            stack().variant(StackVariant::Column)
                .child(
                    label().text(Prop::bind(name))
                        .note(Prop::bind(move || SharedString::from(copy::HB_READOUT().replace("{value}", &format!("{:.0}", props.value.get())).replace("{max}", &format!("{:.0}", props.max.get())))))
                )
                .child(
                    progress_bar().label(Prop::bind(name)).value(Prop::bind(share)).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { HealthBarVariant::Health => ProgressBarVariant::Fill, HealthBarVariant::Mana | HealthBarVariant::Stamina => ProgressBarVariant::Cells }))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(if share() < 25.0 { copy::HB_LOW() } else { SharedString::default() }))).variant(CaptionVariant::Note)
                )
        })
    })
}
