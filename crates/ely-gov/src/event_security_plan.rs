//! 2497 EventSecurityPlan: an event's security plan: the event facts, the posts and how many officers each needs, and the pre-event checks with how many are done. (compose 13cd6e1b)

use ely_nsh_base::{CheckboxGroupVariant, DescriptionListVariant, PanelVariant, Size, checkbox_group, data_table, description_list, panel, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventSecurityPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventSecurityPlanProps {
    /// The event.
    #[prop(default)]
    pub event: Prop<SharedString>,
    /// Date, venue, crowd expected and lead officer.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Each post: name, officers.
    #[prop(default)]
    pub posts: Prop<Vec<Vec<SharedString>>>,
    /// The pre-event checks.
    #[prop(default)]
    pub checks: Prop<Vec<SharedString>>,
    /// The checks done.
    #[prop(default)]
    pub done: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<EventSecurityPlanVariant>,
}

/// The looks of [`EventSecurityPlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventSecurityPlanVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`EventSecurityPlan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventSecurityPlanEvent {
    /// The checks done changed.
    #[args(done)]
    Check(Vec<String>),
}

/// an event's security plan: the event facts, the posts and how many officers each needs, and the pre-event checks with how many are done.
#[component]
pub fn EventSecurityPlan(props: EventSecurityPlanProps, cx: Scope<EventSecurityPlanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.event).meta(copy::EP_META()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::EP_FACTS()).terms(split(copy::EP_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::EP_POSTS()).columns(split(copy::EP_COLUMNS())).rows(props.posts).empty(copy::EP_NO_POSTS()).sort(copy::EP_SORT()).size(Size::Small)
                )
                .child(
                    progress_bar().label(copy::EP_READY()).value(Prop::bind(move || props.done.with(|d| d.len()) as f64 / props.checks.with(|c| c.len()).max(1) as f64 * 100.0)).format(copy::EP_FORMAT())
                )
                .child(
                    checkbox_group().label(copy::EP_CHECKS()).items(props.checks).value(props.done)
                        .variant(Prop::bind(move || match props.variant.get() { EventSecurityPlanVariant::List => CheckboxGroupVariant::List, EventSecurityPlanVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(EventSecurityPlanEvent::Check(v.clone())))
                )
        })
    })
}
