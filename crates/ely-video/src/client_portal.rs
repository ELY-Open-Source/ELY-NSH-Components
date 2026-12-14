//! 1481 ClientPortal: the client's own page: their projects as cards with the latest state, and the news from the team. (compose dd463052)

use ely_nsh_base::{CardGridVariant, FeedVariant, LargeTitleHeaderVariant, card_grid, feed, large_title_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClientPortal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClientPortalProps {
    /// The client's name.
    #[prop(default)]
    pub client: Prop<SharedString>,
    /// Their projects.
    #[prop(default)]
    pub projects: Prop<Vec<SharedString>>,
    /// A line under each project, its state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Who posted each update.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The updates, newest first.
    #[prop(default)]
    pub updates: Prop<Vec<SharedString>>,
    /// When each was posted.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A stream or cards of updates.
    #[prop(default)]
    pub variant: Prop<ClientPortalVariant>,
}

/// The looks of [`ClientPortal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClientPortalVariant {
    /// A stream.
    #[default]
    Stream,
    /// Cards.
    Cards,
}

/// What a [`ClientPortal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClientPortalEvent {
    /// A project was opened.
    #[args(project)]
    Open(u32),
    /// Older updates were asked for.
    More,
}

/// the client's own page: their projects as cards with the latest state, and the news from the team.
#[component]
pub fn ClientPortal(props: ClientPortalProps, cx: Scope<ClientPortalEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            large_title_header().title(props.client).subtitle(copy::CP_SUBTITLE()).variant(LargeTitleHeaderVariant::Plain)
                .child(
                    card_grid().label(copy::CP_PROJECTS()).titles(props.projects).meta(props.states).variant(CardGridVariant::Grid).on_select(move |i: &u32| cx.emit(ClientPortalEvent::Open(*i)))
                )
                .child(
                    feed().label(copy::CP_UPDATES()).authors(props.authors).posts(props.updates).times(props.times).more(copy::CP_MORE()).fresh(copy::CP_FRESH())
                        .variant(Prop::bind(move || match props.variant.get() { ClientPortalVariant::Stream => FeedVariant::Stream, ClientPortalVariant::Cards => FeedVariant::Cards }))
                        .on_more(move || cx.emit(ClientPortalEvent::More))
                )
        })
    })
}
