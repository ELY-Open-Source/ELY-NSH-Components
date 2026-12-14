//! 0616 BrandWall: the brands as a wall of stamped marks narrowed by a search; a brand's key opens its shop. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, EmptyStateVariant, LogoVariant, Size, StackVariant, button, empty_state, logo, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BrandWall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BrandWallProps {
    /// The brand names.
    #[prop(default)]
    pub brands: Prop<Vec<SharedString>>,
    /// Stamped or bare marks.
    #[prop(default)]
    pub variant: Prop<BrandWallVariant>,
    /// The marks' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`BrandWall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BrandWallVariant {
    /// Stamped marks.
    #[default]
    Stamp,
    /// Bare marks.
    Mark,
}

/// What a [`BrandWall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrandWallEvent {
    /// A brand's shop was opened.
    #[args(index)]
    Open(u32),
}

/// the brands as a wall of stamped marks narrowed by a search; a brand's key opens its shop.
#[component]
pub fn BrandWall(props: BrandWallProps, cx: Scope<BrandWallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let wall = dynamic(move || {
                let q = query.get().to_lowercase();
                let hits = props.brands.get().into_iter().enumerate().filter(|(_, b)| b.to_lowercase().contains(&q)).collect::<Vec<_>>();
                if hits.is_empty() { return empty_state().title(copy::BW_NONE()).body(copy::BW_NONE_BODY()).variant(EmptyStateVariant::Inline).into_element(); }
                stack().variant(StackVariant::Fold).children(hits.into_iter().map(|(i, brand)| stack().variant(StackVariant::Column)
                    .child(logo().mark(brand.clone()).label(brand.clone()).size(props.size)
                        .variant(match props.variant.get() { BrandWallVariant::Stamp => LogoVariant::Stamp, BrandWallVariant::Mark => LogoVariant::Mark }))
                    .child(button().label(SharedString::from(copy::BW_SHOP().replace("{brand}", &brand))).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(BrandWallEvent::Open(i as u32))))
                )).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::BW_SEARCH()).placeholder(copy::BW_PLACEHOLDER()).clear(copy::BW_CLEAR()).on_change(move |q: &String| query.set(q.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    wall
                )
        })
    })
}
