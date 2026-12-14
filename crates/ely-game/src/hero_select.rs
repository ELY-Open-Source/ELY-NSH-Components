//! 2134 HeroSelect: choosing a hero: the heroes as cards with their role, the ones teammates took held back, the seconds left, and a key to lock the choice in. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CardGridVariant, HeadingVariant, SegmentDisplayVariant, Size, StackVariant, button, card_grid, heading, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HeroSelect`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeroSelectProps {
    /// The heroes.
    #[prop(default)]
    pub heroes: Prop<Vec<SharedString>>,
    /// Each hero's role.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// Heroes teammates took.
    #[prop(default)]
    pub taken: Prop<Vec<u32>>,
    /// Seconds left to choose.
    #[prop(default)]
    pub left: Prop<u32>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<HeroSelectVariant>,
}

/// The looks of [`HeroSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HeroSelectVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`HeroSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeroSelectEvent {
    /// A hero was picked.
    #[args(hero)]
    Pick(u32),
    /// The pick was locked in.
    #[args(hero)]
    Lock(u32),
}

/// choosing a hero: the heroes as cards with their role, the ones teammates took held back, the seconds left, and a key to lock the choice in.
#[component]
pub fn HeroSelect(props: HeroSelectProps, cx: Scope<HeroSelectEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(u32::MAX);
            let name = move |i: u32| props.heroes.with(|h| h.get(i as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::HS_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            segment_display().label(copy::HS_LEFT()).value(Prop::bind(move || SharedString::from(props.left.get().to_string()))).places(2u32).variant(SegmentDisplayVariant::Led)
                        )
                )
                .child(
                    card_grid().label(copy::HS_TITLE()).titles(props.heroes)
                        .meta(Prop::bind(move || props.roles.with(|r| r.iter().enumerate().map(|(i, x)| if props.taken.with(|t| t.contains(&(i as u32))) { SharedString::from(copy::HS_TAKEN()) } else { x.clone() }).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { HeroSelectVariant::Grid => CardGridVariant::Grid, HeroSelectVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| if !props.taken.with(|t| t.contains(i)) { at.set(*i); cx.emit(HeroSelectEvent::Pick(*i)) })
                )
                .child(
                    button().variant(ButtonVariant::Primary).size(Size::Large).disabled(Prop::bind(move || at.get() == u32::MAX))
                        .label(Prop::bind(move || SharedString::from(if at.get() == u32::MAX { copy::HS_CHOOSE().to_string() } else { copy::HS_LOCK().replace("{hero}", &name(at.get())) })))
                        .on_press(move || cx.emit(HeroSelectEvent::Lock(at.get_untracked())))
                )
        })
    })
}
