//! 2154 GachaResults: what a summon brought: each result in a frame tagged with its rarity, the new ones marked, and keys to skip the reveal or summon again. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, FrameVariant, HeadingVariant, ImageVariant, StackVariant, button, caption, frame, heading, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GachaResults`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GachaResultsProps {
    /// The results.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each result's picture.
    #[prop(default)]
    pub pictures: Prop<Vec<SharedString>>,
    /// Each result's rarity: 0 common to 4 legendary.
    #[prop(default)]
    pub rarities: Prop<Vec<u32>>,
    /// Which results are new.
    #[prop(default)]
    pub fresh: Prop<Vec<u32>>,
    /// Bracket or ruler frames.
    #[prop(default)]
    pub variant: Prop<GachaResultsVariant>,
}

/// The looks of [`GachaResults`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GachaResultsVariant {
    /// Bracket frames.
    #[default]
    Bracket,
    /// Ruler frames.
    Ruler,
}

/// What a [`GachaResults`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GachaResultsEvent {
    /// Summon again was pressed.
    Again,
    /// Done was pressed.
    Done,
}

/// what a summon brought: each result in a frame tagged with its rarity, the new ones marked, and keys to skip the reveal or summon again.
#[component]
pub fn GachaResults(props: GachaResultsProps, cx: Scope<GachaResultsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(5).children(props.names.get().into_iter().enumerate().map(move |(i, n)| {
              let r = props.rarities.with(|r| r.get(i).copied().unwrap_or(0));
              frame().tag(SharedString::from(ely_nsh_base::copy::parts(copy::GR_TIERS()).into_iter().nth(r as usize).unwrap_or_default()))
                .variant(match props.variant.get() { GachaResultsVariant::Bracket => FrameVariant::Bracket, GachaResultsVariant::Ruler => FrameVariant::Ruler })
                .child(image().src(props.pictures.with(|p| p.get(i).cloned().unwrap_or_default())).alt(n.clone()).fallback(copy::GR_NO_PICTURE()).ratio(0.75).variant(ImageVariant::Bleed))
                .child(caption().text(n).index(if props.fresh.with(|f| f.contains(&(i as u32))) { SharedString::from(copy::GR_NEW()) } else { SharedString::default() }).variant(CaptionVariant::Figure))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::GR_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::GR_COUNT().replace("{n}", &props.fresh.with(|f| f.len()).to_string()))))
                )
                .child(
                    grid
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::GR_DONE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(GachaResultsEvent::Done))
                        )
                        .child(
                            button().label(copy::GR_AGAIN()).variant(ButtonVariant::Primary).on_press(move || cx.emit(GachaResultsEvent::Again))
                        )
                )
        })
    })
}
