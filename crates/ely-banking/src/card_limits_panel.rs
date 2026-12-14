//! 0516 CardLimitsPanel: a card's spending, cash and online limits on sliders up to each ceiling, saved together. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, NumberRange, PanelVariant, Size, SliderVariant, StackVariant, button, panel, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardLimitsPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardLimitsPanelProps {
    /// The spending, cash and online limits now.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The highest each limit can be set.
    #[prop(default)]
    pub ceilings: Prop<Vec<f64>>,
    /// Bar or stepped sliders.
    #[prop(default)]
    pub variant: Prop<CardLimitsPanelVariant>,
    /// The sliders' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CardLimitsPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardLimitsPanelVariant {
    /// Bar sliders.
    #[default]
    Bar,
    /// Stepped sliders.
    Steps,
}

/// What a [`CardLimitsPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardLimitsPanelEvent {
    /// The limits were saved.
    #[args(limits)]
    Save(Vec<f64>),
}

/// a card's spending, cash and online limits on sliders up to each ceiling, saved together.
#[component]
pub fn CardLimitsPanel(props: CardLimitsPanelProps, cx: Scope<CardLimitsPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let limits = signal(Vec::<f64>::new());
            effect(move || limits.set(props.values.get()));
            let sliders = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::CL_NAMES()).into_iter().enumerate().map(|(i, name)| slider().label(name).format(copy::CL_VALUE()).size(props.size)
                .value(vec![props.values.with(|v| v.get(i).copied().unwrap_or_default())])
                .range(NumberRange::new(0.0, props.ceilings.with(|c| c.get(i).copied().unwrap_or_default()), 10.0))
                .variant(match props.variant.get() { CardLimitsPanelVariant::Bar => SliderVariant::Bar, CardLimitsPanelVariant::Steps => SliderVariant::Steps })
                .on_change(move |v: &Vec<f64>| limits.update(|l| if let (Some(slot), Some(x)) = (l.get_mut(i), v.first()) { *slot = *x; })))).into_element());
            panel().title(copy::CL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    sliders
                )
                .child(
                    button().label(copy::CL_SAVE()).variant(ButtonVariant::Primary).size(props.size).on_press(move || cx.emit(CardLimitsPanelEvent::Save(limits.get())))
                )
        })
    })
}
