//! 2446 LandUseLayer: the land use layer: the uses to show as chips, the shown uses as tiles sized by area, and the shown total. (compose 13cd6e1b)

use ely_nsh_base::{ChipSelectVariant, Size, StackVariant, TreemapVariant, chip_select, number_display, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LandUseLayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LandUseLayerProps {
    /// The land uses.
    #[prop(default)]
    pub uses: Prop<Vec<SharedString>>,
    /// Each use's area, in hectares.
    #[prop(default)]
    pub areas: Prop<Vec<f64>>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<LandUseLayerVariant>,
}

/// The looks of [`LandUseLayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LandUseLayerVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`LandUseLayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LandUseLayerEvent {
    /// The uses shown changed.
    #[args(uses)]
    Show(Vec<String>),
}

/// the land use layer: the uses to show as chips, the shown uses as tiles sized by area, and the shown total.
#[component]
pub fn LandUseLayer(props: LandUseLayerProps, cx: Scope<LandUseLayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(props.uses.get_untracked());
            effect(move || shown.set(props.uses.get()));
            let on = move || props.uses.with(|u| u.iter().enumerate().filter(|(_, n)| shown.with(|s| s.contains(n))).map(|(i, _)| i).collect::<Vec<_>>());
            let area = move |i: usize| props.areas.with(|a| a.get(i).copied().unwrap_or(0.0));
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::LU_LAYERS()).items(props.uses).value(Prop::bind(move || shown.get())).variant(ChipSelectVariant::Accent).size(Size::Small)
                        .on_change(move |v: &Vec<String>| { shown.set(v.iter().map(|x| SharedString::from(x.clone())).collect()); cx.emit(LandUseLayerEvent::Show(v.clone())) })
                )
                .child(
                    treemap().label(copy::LU_MAP()).items(Prop::bind(move || on().into_iter().map(|i| props.uses.with(|u| u[i].clone())).collect::<Vec<_>>())).values(Prop::bind(move || on().into_iter().map(area).collect::<Vec<_>>())).unit(copy::LU_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { LandUseLayerVariant::Tiles => TreemapVariant::Tiles, LandUseLayerVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    number_display().value(Prop::bind(move || on().into_iter().map(area).sum::<f64>())).decimals(0).label(copy::LU_TOTAL()).unit(copy::LU_UNIT()).size(Size::Small)
                )
        })
    })
}
