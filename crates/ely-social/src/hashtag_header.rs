//! 1875 HashtagHeader: the top of a hashtag's page: the tag set large, its post figures, a follow key, and related tags to jump to. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, KpiStripVariant, Size, StackVariant, ToggleButtonVariant, button, caption, heading, kpi_strip, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HashtagHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HashtagHeaderProps {
    /// The tag, without the hash.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// Posts in all and posts today.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Related tags.
    #[prop(default)]
    pub related: Prop<Vec<SharedString>>,
    /// A strip or ink figures.
    #[prop(default)]
    pub variant: Prop<HashtagHeaderVariant>,
}

/// The looks of [`HashtagHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HashtagHeaderVariant {
    /// Figures on a strip.
    #[default]
    Strip,
    /// Figures in ink.
    Ink,
}

/// What a [`HashtagHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HashtagHeaderEvent {
    /// The follow changed.
    #[args(following)]
    Follow(bool),
    /// A related tag was opened.
    #[args(tag)]
    Open(u32),
}

/// the top of a hashtag's page: the tag set large, its post figures, a follow key, and related tags to jump to.
#[component]
pub fn HashtagHeader(props: HashtagHeaderProps, cx: Scope<HashtagHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let following = signal(false);
            let tags = dynamic(move || stack().variant(StackVariant::Row).children(props.related.get().into_iter().enumerate().map(move |(i, t)|
              button().label(SharedString::from(format!("#{t}"))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(HashtagHeaderEvent::Open(i as u32))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(Prop::bind(move || SharedString::from(format!("#{}", props.tag.get())))).variant(HeadingVariant::Display)
                        )
                        .child(
                            toggle_button().pressed(following).variant(ToggleButtonVariant::Ink)
                                .label(Prop::bind(move || SharedString::from(if following.get() { copy::HH_FOLLOWING() } else { copy::HH_FOLLOW() })))
                                .on_change(move |v: &bool| { following.set(*v); cx.emit(HashtagHeaderEvent::Follow(*v)) })
                        )
                )
                .child(
                    kpi_strip().label(copy::HH_FIGURES()).items(split(copy::HH_ITEMS())).values(props.figures)
                        .variant(Prop::bind(move || match props.variant.get() { HashtagHeaderVariant::Strip => KpiStripVariant::Strip, HashtagHeaderVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    caption().text(copy::HH_RELATED()).variant(CaptionVariant::Figure)
                )
                .child(
                    tags
                )
        })
    })
}
