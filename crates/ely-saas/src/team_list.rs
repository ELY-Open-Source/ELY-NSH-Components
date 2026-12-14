//! 1087 TeamList: the teams in a workspace: a search over teams listed with their member count and lead, and a key to start a new team. (compose 3f0af7ff)

use ely_nsh_base::{IconButtonVariant, IconGlyph, ListVariant, Size, StackVariant, icon_button, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TeamList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TeamListProps {
    /// The teams.
    #[prop(default)]
    pub teams: Prop<Vec<SharedString>>,
    /// How many people each has.
    #[prop(default)]
    pub sizes: Prop<Vec<u32>>,
    /// Who leads each.
    #[prop(default)]
    pub leads: Prop<Vec<SharedString>>,
    /// Plain or numbered rows.
    #[prop(default)]
    pub variant: Prop<TeamListVariant>,
}

/// The looks of [`TeamList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TeamListVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`TeamList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TeamListEvent {
    /// A team was chosen.
    #[args(team)]
    Open(u32),
    /// A new team was asked for.
    Create,
}

/// the teams in a workspace: a search over teams listed with their member count and lead, and a key to start a new team.
#[component]
pub fn TeamList(props: TeamListProps, cx: Scope<TeamListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || { let q = query.get().to_lowercase(); props.teams.with(|t| t.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&q)).map(|(i, _)| i).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::TL_SEARCH()).placeholder(copy::TL_FIND()).clear(copy::TL_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::TL_NEW()).variant(IconButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(TeamListEvent::Create))
                        )
                )
                .child(
                    list().label(copy::TL_LABEL()).empty(copy::TL_EMPTY()).size(Size::Small)
                        .items(Prop::bind(move || props.teams.with(|t| keep().into_iter().filter_map(|i| t.get(i).cloned()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || keep().into_iter().map(|i| SharedString::from(copy::TL_DETAIL().replace("{n}", &props.sizes.with(|s| s.get(i).copied().unwrap_or(0)).to_string()).replace("{lead}", &props.leads.with(|l| l.get(i).cloned().unwrap_or_default())))).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { TeamListVariant::Rows => ListVariant::Rows, TeamListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(TeamListEvent::Open(*at as u32)) } })
                )
        })
    })
}
