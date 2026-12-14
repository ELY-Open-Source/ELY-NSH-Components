//! 1989 EpisodeList: a season's episodes: each with its still, number and title, length, and a synopsis that folds open, the watched ones ticked. (compose 91068e5b)

use ely_nsh_base::{CardVariant, Size, StackVariant, card, stack, thumbnail, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EpisodeList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EpisodeListProps {
    /// Each episode's still.
    #[prop(default)]
    pub stills: Prop<Vec<SharedString>>,
    /// The episode titles.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each one's length.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// What happens in each.
    #[prop(default)]
    pub synopses: Prop<Vec<SharedString>>,
    /// How many from the first are watched.
    #[prop(default)]
    pub watched: Prop<u32>,
    /// Outline or rail cards.
    #[prop(default)]
    pub variant: Prop<EpisodeListVariant>,
}

/// The looks of [`EpisodeList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EpisodeListVariant {
    /// Outline cards.
    #[default]
    Outline,
    /// Rail cards.
    Rail,
}

/// What a [`EpisodeList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EpisodeListEvent {
    /// An episode was played.
    #[args(episode)]
    Play(u32),
}

/// a season's episodes: each with its still, number and title, length, and a synopsis that folds open, the watched ones ticked.
#[component]
pub fn EpisodeList(props: EpisodeListProps, cx: Scope<EpisodeListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || { let look = match props.variant.get() { EpisodeListVariant::Outline => CardVariant::Outline, EpisodeListVariant::Rail => CardVariant::Rail }; let seen = props.watched.get();
              stack().variant(StackVariant::Column).children(props.titles.get().into_iter().enumerate().map(move |(i, t)|
                card().title(SharedString::from(copy::EL_NUMBER().replace("{n}", &(i + 1).to_string()).replace("{title}", &t))).meta(props.lengths.with(|l| l.get(i).cloned().unwrap_or_default()))
                  .action(if (i as u32) < seen { copy::EL_AGAIN() } else { copy::EL_PLAY() }).variant(look).on_action(move || cx.emit(EpisodeListEvent::Play(i as u32)))
                  .child(stack().variant(StackVariant::Row)
                    .child(thumbnail().src(props.stills.with(|s| s.get(i).cloned().unwrap_or_default())).label(t.clone()).announce(copy::EL_ANNOUNCE()).size(Size::Small))
                    .child(truncate().text(props.synopses.with(|s| s.get(i).cloned().unwrap_or_default())).lines(2u32).more(copy::EL_MORE()).less(copy::EL_LESS()))))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    rows
                )
        })
    })
}
