//! 1986 ShortsFeed: upright short videos one at a time: the player, the author and caption, a rail of like, comment and share keys, and page marks with up and down keys. (compose 91068e5b)

use ely_nsh_base::{IconButtonVariant, IconGlyph, PageDotsVariant, Size, StackVariant, TextVariant, VideoPlayerVariant, icon_button, page_dots, stack, text, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShortsFeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShortsFeedProps {
    /// The videos.
    #[prop(default)]
    pub srcs: Prop<Vec<SharedString>>,
    /// Who posted each.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// Each one's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// Dots or bars.
    #[prop(default)]
    pub variant: Prop<ShortsFeedVariant>,
}

/// The looks of [`ShortsFeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShortsFeedVariant {
    /// Dots.
    #[default]
    Dots,
    /// Bars.
    Bars,
}

/// What a [`ShortsFeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShortsFeedEvent {
    /// The video shown changed.
    #[args(video)]
    Page(u32),
    /// A rail key was pressed: 0 like, 1 comment, 2 share.
    #[args(action)]
    Act(u32),
}

/// upright short videos one at a time: the player, the author and caption, a rail of like, comment and share keys, and page marks with up and down keys.
#[component]
pub fn ShortsFeed(props: ShortsFeedProps, cx: Scope<ShortsFeedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let n = move || props.srcs.with(|s| s.len() as u32).max(1);
            let go = move |i: u32| { let v = i.min(n() - 1); at.set(v); cx.emit(ShortsFeedEvent::Page(v)) };
            let pick = move |v: &Vec<SharedString>, i: u32| v.get(i as usize).cloned().unwrap_or_default();
            let rail = dynamic(move || stack().variant(StackVariant::Column).children(split(copy::SH_ACTIONS()).into_iter().zip([IconGlyph::Smile, IconGlyph::Chat, IconGlyph::ArrowUpRight]).enumerate().map(move |(i, (k, g))|
                icon_button().glyph(g).label(k).variant(IconButtonVariant::Floating).on_press(move || cx.emit(ShortsFeedEvent::Act(i as u32))))).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            video_player().labels(split(copy::SH_PLAYER())).variant(VideoPlayerVariant::Inline)
                                .src(Prop::bind(move || props.srcs.with(|s| pick(s, at.get()))))
                                .title(Prop::bind(move || props.authors.with(|s| pick(s, at.get()))))
                        )
                        .child(
                            text().variant(TextVariant::Body).text(Prop::bind(move || props.captions.with(|s| pick(s, at.get()))))
                        )
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            icon_button().glyph(IconGlyph::ChevronUp).label(copy::SH_PREVIOUS()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || go(at.get_untracked().saturating_sub(1)))
                        )
                        .child(
                            rail
                        )
                        .child(
                            page_dots().total(Prop::bind(n)).value(Prop::bind(move || at.get())).label(copy::SH_PAGES()).item_label(copy::SH_PAGE()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { ShortsFeedVariant::Dots => PageDotsVariant::Dots, ShortsFeedVariant::Bars => PageDotsVariant::Bars }))
                                .on_change(move |i: &u32| go(*i))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::ChevronDown).label(copy::SH_NEXT()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || go(at.get_untracked() + 1))
                        )
                )
        })
    })
}
