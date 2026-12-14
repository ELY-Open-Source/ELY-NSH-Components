//! 1263 BreakpointList: the breakpoints set: each as a box to tick on or off with its file, line and condition, a switch to stop on thrown errors, and a confirm to remove them all. (compose 849b3d11)

use ely_nsh_base::{CheckboxGroupVariant, InlineConfirmVariant, Size, StackVariant, checkbox_group, inline_confirm, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BreakpointList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BreakpointListProps {
    /// Each breakpoint, as file:line.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each one's condition; empty for none.
    #[prop(default)]
    pub conditions: Prop<Vec<SharedString>>,
    /// The places of the breakpoints that are on.
    #[prop(default)]
    pub enabled: Prop<Vec<SharedString>>,
    /// The debugger stops on thrown errors.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<BreakpointListVariant>,
}

/// The looks of [`BreakpointList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BreakpointListVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Cards,
}

/// What a [`BreakpointList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreakpointListEvent {
    /// The breakpoints that are on changed.
    #[args(places)]
    Change(Vec<String>),
    /// Stopping on thrown errors was switched.
    #[args(on)]
    Exceptions(bool),
    /// Every breakpoint was removed.
    Clear,
}

/// the breakpoints set: each as a box to tick on or off with its file, line and condition, a switch to stop on thrown errors, and a confirm to remove them all.
#[component]
pub fn BreakpointList(props: BreakpointListProps, cx: Scope<BreakpointListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = move || props.places.with(|p| props.conditions.with(|c| (0..p.len()).map(|i| { let w = c.get(i).cloned().unwrap_or_default(); SharedString::from(if w.is_empty() { p[i].to_string() } else { copy::BP_WHEN().replace("{place}", &p[i]).replace("{condition}", &w) }) }).collect::<Vec<_>>()));
            let place = move |l: &str| props.places.with(|p| shown().iter().position(|x| x.as_ref() == l).and_then(|i| p.get(i).map(|x| x.to_string())).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::BP_LABEL()).size(Size::Small).items(Prop::bind(shown))
                        .value(Prop::bind(move || props.places.with(|p| props.enabled.with(|e| shown().into_iter().enumerate().filter(|(i, _)| e.contains(&p[*i])).map(|(_, x)| x).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { BreakpointListVariant::List => CheckboxGroupVariant::List, BreakpointListVariant::Cards => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(BreakpointListEvent::Change(v.iter().map(|x| place(x)).collect())))
                )
                .child(
                    switch().label(copy::BP_THROWN()).hint(copy::BP_THROWN_HINT()).on(copy::BP_ON()).off(copy::BP_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(BreakpointListEvent::Exceptions(*v)))
                )
                .child(
                    inline_confirm().action(copy::BP_CLEAR()).prompt(copy::BP_ASK()).confirm(copy::BP_YES()).cancel(copy::BP_NO()).done(copy::BP_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || cx.emit(BreakpointListEvent::Clear))
                )
        })
    })
}
