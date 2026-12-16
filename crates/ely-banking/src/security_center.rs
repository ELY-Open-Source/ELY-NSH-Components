//! 0579 SecurityCenter: an account's security at a glance: a score ring, then each check with its lamp and a key to fix what is off. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, PanelVariant, ProgressRingVariant, Size, StackVariant, button, led_indicator, panel, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SecurityCenter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SecurityCenterProps {
    /// The checks that pass, by index.
    #[prop(default)]
    pub passed: Prop<Vec<u32>>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<SecurityCenterVariant>,
}

/// The looks of [`SecurityCenter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SecurityCenterVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`SecurityCenter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SecurityCenterEvent {
    /// Fixing a check was asked for.
    #[args(index)]
    Fix(u32),
}

/// an account's security at a glance: a score ring, then each check with its lamp and a key to fix what is off.
#[component]
pub fn SecurityCenter(props: SecurityCenterProps, cx: Scope<SecurityCenterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::SE_CHECKS()).into_iter().collect::<Vec<_>>();
            let total = names.len().max(1) as f64;
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::SE_CHECKS()).into_iter().enumerate().map(|(i, name)| {
                let ok = props.passed.with(|p| p.contains(&(i as u32)));
                stack().variant(StackVariant::Row)
                    .child(led_indicator().label(name).lit(ok).on(copy::SE_OK()).off(copy::SE_OFF()).variant(LedIndicatorVariant::Signal))
                    .child(button().label(copy::SE_FIX()).variant(ButtonVariant::Link).size(Size::Small).disabled(ok).on_press(move || cx.emit(SecurityCenterEvent::Fix(i as u32))))
            })).into_element());
            panel().title(copy::SE_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { SecurityCenterVariant::Ruled => PanelVariant::Ruled, SecurityCenterVariant::Inset => PanelVariant::Inset }))
                .child(
                    progress_ring().label(copy::SE_SCORE()).format(copy::SE_PERCENT()).variant(ProgressRingVariant::Ticks)
                        .value(Prop::bind(move || props.passed.with(Vec::len) as f64 / total * 100.0))
                )
                .child(
                    rows
                )
        })
    })
}
