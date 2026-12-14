//! 2466 ContingencyPlan: a contingency plan: its name and version, the response level to read, that level's actions with who owns each, and a guarded key to activate it. (compose 13cd6e1b)

use ely_nsh_base::{HeadingVariant, InlineConfirmVariant, ListVariant, StackVariant, heading, inline_confirm, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContingencyPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContingencyPlanProps {
    /// The plan.
    #[prop(default)]
    pub plan: Prop<SharedString>,
    /// Its version.
    #[prop(default)]
    pub version: Prop<SharedString>,
    /// Each level's actions, level IV first.
    #[prop(default)]
    pub actions: Prop<Vec<Vec<SharedString>>>,
    /// Who owns each action, per level.
    #[prop(default)]
    pub owners: Prop<Vec<Vec<SharedString>>>,
    /// A danger or plain confirm.
    #[prop(default)]
    pub variant: Prop<ContingencyPlanVariant>,
}

/// The looks of [`ContingencyPlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContingencyPlanVariant {
    /// A danger confirm.
    #[default]
    Danger,
    /// A plain confirm.
    Plain,
}

/// What a [`ContingencyPlan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContingencyPlanEvent {
    /// The plan was activated at a level.
    #[args(level)]
    Activate(u32),
}

/// a contingency plan: its name and version, the response level to read, that level's actions with who owns each, and a guarded key to activate it.
#[component]
pub fn ContingencyPlan(props: ContingencyPlanProps, cx: Scope<ContingencyPlanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let level = signal(0u32);
            let at = |v: &Vec<Vec<SharedString>>, i: u32| v.get(i as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.plan).index(props.version).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_control().label(copy::CP_LEVEL()).items(split(copy::CP_LEVELS())).value(Prop::bind(move || level.get())).on_change(move |i: &u32| level.set(*i))
                )
                .child(
                    list().label(copy::CP_ACTIONS()).items(Prop::bind(move || props.actions.with(|a| at(a, level.get())))).descriptions(Prop::bind(move || props.owners.with(|o| at(o, level.get())))).empty(copy::CP_NONE()).variant(ListVariant::Index)
                )
                .child(
                    inline_confirm().action(copy::CP_ACTIVATE()).prompt(copy::CP_ASK()).confirm(copy::CP_YES()).cancel(copy::CP_NO()).done(copy::CP_ACTIVE())
                        .variant(Prop::bind(move || match props.variant.get() { ContingencyPlanVariant::Danger => InlineConfirmVariant::Danger, ContingencyPlanVariant::Plain => InlineConfirmVariant::Plain }))
                        .on_confirm(move || cx.emit(ContingencyPlanEvent::Activate(level.get())))
                )
        })
    })
}
