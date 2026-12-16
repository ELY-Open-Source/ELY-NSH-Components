//! 2201 InterlockStatus: an interlock's permissives: how many conditions are met, and each condition with a lamp lit while it holds. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, HeadingVariant, LedIndicatorVariant, StackVariant, caption, heading, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InterlockStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InterlockStatusProps {
    /// The interlock.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Each condition.
    #[prop(default)]
    pub conditions: Prop<Vec<SharedString>>,
    /// The conditions that hold.
    #[prop(default)]
    pub met: Prop<Vec<u32>>,
    /// Signal or ink lamps.
    #[prop(default)]
    pub variant: Prop<InterlockStatusVariant>,
}

/// The looks of [`InterlockStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InterlockStatusVariant {
    /// Signal lamps.
    #[default]
    Signal,
    /// Ink lamps.
    Ink,
}

/// an interlock's permissives: how many conditions are met, and each condition with a lamp lit while it holds.
#[component]
pub fn InterlockStatus(props: InterlockStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::IL_MET().replace("{n}", &props.met.with(|m| m.len()).to_string()).replace("{total}", &props.conditions.with(|c| c.len()).to_string()))))
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.conditions.get().into_iter().enumerate().map(move |(i, c)|
                        led_indicator().label(c).lit(props.met.with(|m| m.contains(&(i as u32)))).on(copy::IL_OK()).off(copy::IL_NOT())
                        .variant(match props.variant.get() { InterlockStatusVariant::Signal => LedIndicatorVariant::Signal, InterlockStatusVariant::Ink => LedIndicatorVariant::Ink }).into_element()).collect::<Vec<_>>()))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(if props.met.with(|m| m.len()) >= props.conditions.with(|c| c.len()) { copy::IL_READY() } else { copy::IL_BLOCKED() })))
                )
        })
    })
}
