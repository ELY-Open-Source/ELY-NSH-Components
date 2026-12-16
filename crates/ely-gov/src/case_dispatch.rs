//! 2437 CaseDispatch: dispatching a city case: the waiting cases, the chosen case's details, the team to send, and a dispatch key. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, ListVariant, SelectItem, StackVariant, button, description_list, list, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CaseDispatch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CaseDispatchProps {
    /// The waiting cases.
    #[prop(default)]
    pub cases: Prop<Vec<SharedString>>,
    /// Where each case is.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each case's kind, reporter and time.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// The teams that can be sent.
    #[prop(default)]
    pub teams: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<CaseDispatchVariant>,
}

/// The looks of [`CaseDispatch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CaseDispatchVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`CaseDispatch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CaseDispatchEvent {
    /// A team was sent.
    #[args(case_index, team)]
    Dispatch(u32, u32),
}

/// dispatching a city case: the waiting cases, the chosen case's details, the team to send, and a dispatch key.
#[component]
pub fn CaseDispatch(props: CaseDispatchProps, cx: Scope<CaseDispatchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let team = signal(Option::<SharedString>::None);
            let items = move || props.teams.with(|t| t.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let picked = move || team.with(|t| t.as_ref().and_then(|v| v.parse::<u32>().ok()));
            stack().variant(StackVariant::Row)
                .child(
                    list().label(copy::CD_WAITING()).items(props.cases).descriptions(props.places).empty(copy::CD_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { CaseDispatchVariant::Rows => ListVariant::Rows, CaseDispatchVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            description_list().title(Prop::bind(move || props.cases.with(|c| c.get(at.get() as usize).cloned().unwrap_or_default()))).terms(split(copy::CD_TERMS()))
                                .details(Prop::bind(move || props.details.with(|d| d.get(at.get() as usize).cloned().unwrap_or_default()))).variant(DescriptionListVariant::Rows)
                        )
                        .child(
                            select().label(copy::CD_TEAM()).items(Prop::bind(items)).value(Prop::bind(move || team.get())).placeholder(copy::CD_PICK()).on_change(move |v: &String| team.set(Some(SharedString::from(v.clone()))))
                        )
                        .child(
                            button().label(copy::CD_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked().is_none()))
                                .on_press(move || if let Some(t) = picked() { cx.emit(CaseDispatchEvent::Dispatch(at.get(), t)) })
                        )
                )
        })
    })
}
