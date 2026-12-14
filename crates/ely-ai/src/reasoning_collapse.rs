//! 2531 ReasoningCollapse: the agent's reasoning folded away: a header with the seconds it thought and a one-line summary, opening to the steps in order. (compose 56501100)

use ely_nsh_base::{FormSectionVariant, ListVariant, Size, form_section, list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReasoningCollapse`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReasoningCollapseProps {
    /// One line on what it reasoned.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// Each step.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Seconds it thought.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// Open.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// A rule or a card.
    #[prop(default)]
    pub variant: Prop<ReasoningCollapseVariant>,
}

/// The looks of [`ReasoningCollapse`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReasoningCollapseVariant {
    /// A rule.
    #[default]
    Rule,
    /// A card.
    Card,
}

/// What a [`ReasoningCollapse`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReasoningCollapseEvent {
    /// It was opened or closed.
    #[args(open)]
    Toggle(bool),
}

/// the agent's reasoning folded away: a header with the seconds it thought and a one-line summary, opening to the steps in order.
#[component]
pub fn ReasoningCollapse(props: ReasoningCollapseProps, cx: Scope<ReasoningCollapseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            form_section().description(props.summary).expanded(props.expanded).expand(copy::RC_EXPAND()).collapse(copy::RC_COLLAPSE())
                .title(Prop::bind(move || SharedString::from(copy::RC_TITLE().replace("{s}", &format!("{:.0}", props.seconds.get())))))
                .variant(Prop::bind(move || match props.variant.get() { ReasoningCollapseVariant::Rule => FormSectionVariant::Rule, ReasoningCollapseVariant::Card => FormSectionVariant::Card }))
                .on_toggle(move |o: &bool| cx.emit(ReasoningCollapseEvent::Toggle(*o)))
                .child(
                    list().label(copy::RC_STEPS()).items(props.steps).empty(copy::RC_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
