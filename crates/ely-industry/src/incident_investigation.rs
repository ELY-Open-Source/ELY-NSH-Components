//! 2271 IncidentInvestigation: investigating an incident: what happened, when, where and who was there, the chain of whys to fill in, and the root cause found. (compose 247baaca)

use ely_nsh_base::{DescriptionListVariant, DynamicFieldListVariant, StackVariant, description_list, dynamic_field_list, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentInvestigation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentInvestigationProps {
    /// The incident.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When, where and who.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The whys so far.
    #[prop(default)]
    pub whys: Prop<Vec<SharedString>>,
    /// Slots or rows.
    #[prop(default)]
    pub variant: Prop<IncidentInvestigationVariant>,
}

/// The looks of [`IncidentInvestigation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentInvestigationVariant {
    /// Slots.
    #[default]
    Slots,
    /// Rows.
    Rows,
}

/// What a [`IncidentInvestigation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentInvestigationEvent {
    /// The whys changed.
    #[args(whys)]
    Whys(Vec<String>),
    /// The root cause changed.
    #[args(cause)]
    Cause(String),
}

/// investigating an incident: what happened, when, where and who was there, the chain of whys to fill in, and the root cause found.
#[component]
pub fn IncidentInvestigation(props: IncidentInvestigationProps, cx: Scope<IncidentInvestigationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(props.title).terms(split(copy::II_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                )
                .child(
                    dynamic_field_list().title(copy::II_WHYS()).item_label(copy::II_WHY()).items(props.whys).max(5u32).add(copy::II_ADD()).limit(copy::II_LIMIT()).actions(split(copy::II_ACTIONS()))
                        .variant(Prop::bind(move || match props.variant.get() { IncidentInvestigationVariant::Slots => DynamicFieldListVariant::Slots, IncidentInvestigationVariant::Rows => DynamicFieldListVariant::Rows }))
                        .on_change(move |v: &Vec<String>| cx.emit(IncidentInvestigationEvent::Whys(v.clone())))
                )
                .child(
                    text_area().label(copy::II_CAUSE()).placeholder(copy::II_CAUSE_HINT()).on_change(move |v: &String| cx.emit(IncidentInvestigationEvent::Cause(v.clone())))
                )
        })
    })
}
