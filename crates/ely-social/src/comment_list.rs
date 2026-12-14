//! 1868 CommentList: the comments on a post: the count and a top or newest switch over a recycled list that loads more as its end nears. (compose 514165b9)

use ely_nsh_base::{HeadingVariant, InfiniteScrollVariant, SegmentedControlVariant, Size, StackVariant, heading, infinite_scroll, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommentList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommentListProps {
    /// Each comment's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The comments.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Each comment's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// How many comments there are.
    #[prop(default)]
    pub total: Prop<u32>,
    /// More comments are loading.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A ledger or plain list.
    #[prop(default)]
    pub variant: Prop<CommentListVariant>,
}

/// The looks of [`CommentList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommentListVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// A plain list.
    Plain,
}

/// What a [`CommentList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommentListEvent {
    /// The order changed: 0 top, 1 newest.
    #[args(order)]
    Sort(u32),
    /// More comments were asked for.
    More,
}

/// the comments on a post: the count and a top or newest switch over a recycled list that loads more as its end nears.
#[component]
pub fn CommentList(props: CommentListProps, cx: Scope<CommentListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().variant(HeadingVariant::Section).text(Prop::bind(move || SharedString::from(copy::CM_COUNT().replace("{n}", &props.total.get().to_string()))))
                        )
                        .child(
                            segmented_control().label(copy::CM_ORDER()).items(split(copy::CM_ORDERS())).value(order).size(Size::Small).variant(SegmentedControlVariant::Outline)
                                .on_change(move |i: &u32| { order.set(*i); cx.emit(CommentListEvent::Sort(*i)) })
                        )
                )
                .child(
                    infinite_scroll().label(copy::CM_LABEL()).rows(props.comments).labels(split(copy::CM_WORDS())).loading(props.loading)
                        .done(Prop::bind(move || props.comments.with(|c| c.len() as u32) >= props.total.get()))
                        .details(Prop::bind(move || props.authors.with(|a| a.iter().zip(props.times.get()).map(|(a, t)| SharedString::from(format!("{a} · {t}"))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { CommentListVariant::Ledger => InfiniteScrollVariant::Ledger, CommentListVariant::Plain => InfiniteScrollVariant::Plain }))
                        .on_more(move || cx.emit(CommentListEvent::More))
                )
        })
    })
}
