//! 1966 LiveBlog: a story told as it happens: a live badge and update count, the updates on a rail newest first with the latest pulsing, and a key for new ones waiting. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, Size, StackVariant, TimelineVariant, badge, button, caption, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveBlog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveBlogProps {
    /// The updates, newest first.
    #[prop(default)]
    pub updates: Prop<Vec<SharedString>>,
    /// When each was posted.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each update's full text.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// New updates not yet shown.
    #[prop(default)]
    pub waiting: Prop<u32>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<LiveBlogVariant>,
}

/// The looks of [`LiveBlog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveBlogVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`LiveBlog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveBlogEvent {
    /// The waiting updates were shown.
    Reveal,
    /// An update was opened.
    #[args(update)]
    Select(u32),
}

/// a story told as it happens: a live badge and update count, the updates on a rail newest first with the latest pulsing, and a key for new ones waiting.
#[component]
pub fn LiveBlog(props: LiveBlogProps, cx: Scope<LiveBlogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let fresh = dynamic(move || if props.waiting.get() > 0 {
              button().label(SharedString::from(copy::LB_NEW().replace("{n}", &props.waiting.get().to_string()))).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(LiveBlogEvent::Reveal)).into_element()
            } else { stack().variant(StackVariant::Row).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::LB_LIVE()).announce(copy::LB_LIVE()).variant(BadgeVariant::Live).size(Size::Small)
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::LB_COUNT().replace("{n}", &props.updates.with(|u| u.len()).to_string())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    fresh
                )
                .child(
                    timeline().label(copy::LB_LABEL()).events(props.updates).times(props.times).details(props.details).now(copy::LB_LATEST()).current(0u32)
                        .variant(Prop::bind(move || match props.variant.get() { LiveBlogVariant::Rail => TimelineVariant::Rail, LiveBlogVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(LiveBlogEvent::Select(*i)))
                )
        })
    })
}
