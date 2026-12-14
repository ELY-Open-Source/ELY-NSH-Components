//! 0405 CostBasisPanel: average cost against the last price on one slider rail, the method picked and the per-share and total basis listed. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, NumberRange, PanelVariant, RadioGroupVariant, Size, SliderVariant, description_list, panel, radio_group, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CostBasisPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CostBasisPanelProps {
    /// Average cost per share.
    #[prop(default)]
    pub cost: Prop<f64>,
    /// The last price.
    #[prop(default)]
    pub last: Prop<f64>,
    /// Shares held.
    #[prop(default)]
    pub qty: Prop<f64>,
    /// The method: average, FIFO or specific lots.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<CostBasisPanelVariant>,
}

/// The looks of [`CostBasisPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CostBasisPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`CostBasisPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CostBasisPanelEvent {
    /// Another method was chosen.
    #[args(index)]
    Method(u32),
}

/// average cost against the last price on one slider rail, the method picked and the per-share and total basis listed.
#[component]
pub fn CostBasisPanel(props: CostBasisPanelProps, cx: Scope<CostBasisPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            effect(move || method.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let low = move || props.cost.get().min(props.last.get()) * 0.9;
            let high = move || props.cost.get().max(props.last.get()) * 1.1;
            panel().title(copy::CB_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { CostBasisPanelVariant::Ruled => PanelVariant::Ruled, CostBasisPanelVariant::Inset => PanelVariant::Inset }))
                .child(
                    radio_group().label(copy::CB_METHOD()).items(split(copy::CB_METHODS())).value(Prop::bind(move || method.get())).variant(RadioGroupVariant::List).size(Size::Small)
                        .on_change(move |i: &u32| { method.set(*i); cx.emit(CostBasisPanelEvent::Method(*i)); })
                )
                .child(
                    slider().label(copy::CB_RAIL()).thumbs(split(copy::CB_THUMBS())).format(copy::CB_FORMAT()).variant(SliderVariant::Range).disabled(true)
                        .value(Prop::bind(move || vec![props.cost.get(), props.last.get()])).range(Prop::bind(move || NumberRange::new(low(), high(), 0.01)))
                )
                .child(
                    description_list().title(copy::CB_BASIS()).terms(split(copy::CB_TERMS())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || vec![format!("{:.2}", props.cost.get()).into(), format!("{:.2}", props.cost.get() * props.qty.get()).into(), format!("{:.2}", (props.last.get() - props.cost.get()) * props.qty.get()).into()]))
                )
        })
    })
}
