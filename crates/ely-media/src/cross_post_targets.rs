//! 2031 CrossPostTargets: posting to more places at once: each network as a card with its account and limits, the chosen ones ticked, and the count to post to. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, Size, StackVariant, button, checkbox_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CrossPostTargets`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrossPostTargetsProps {
    /// The networks.
    #[prop(default)]
    pub networks: Prop<Vec<SharedString>>,
    /// The account on each.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// Each one's length or size limit.
    #[prop(default)]
    pub limits: Prop<Vec<SharedString>>,
    /// The networks chosen.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<CrossPostTargetsVariant>,
}

/// The looks of [`CrossPostTargets`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrossPostTargetsVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`CrossPostTargets`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrossPostTargetsEvent {
    /// The networks chosen changed.
    #[args(networks)]
    Change(Vec<String>),
    /// The post key was pressed.
    Post,
}

/// posting to more places at once: each network as a card with its account and limits, the chosen ones ticked, and the count to post to.
#[component]
pub fn CrossPostTargets(props: CrossPostTargetsProps, cx: Scope<CrossPostTargetsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.chosen.get_untracked().into_iter().map(|s| s.to_string()).collect::<Vec<String>>());
            effect(move || on.set(props.chosen.get().into_iter().map(|s| s.to_string()).collect::<Vec<String>>()));
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::XP_LABEL()).items(props.networks).hints(props.accounts).meta(props.limits).size(Size::Small)
                        .value(Prop::bind(move || on.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { CrossPostTargetsVariant::Card => CheckboxGroupVariant::Card, CrossPostTargetsVariant::List => CheckboxGroupVariant::List }))
                        .on_change(move |v: &Vec<String>| { on.set(v.clone()); cx.emit(CrossPostTargetsEvent::Change(v.clone())) })
                )
                .child(
                    button().variant(ButtonVariant::Primary).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(copy::XP_POST().replace("{n}", &on.with(|o| o.len()).to_string()))))
                        .on_press(move || cx.emit(CrossPostTargetsEvent::Post))
                )
        })
    })
}
