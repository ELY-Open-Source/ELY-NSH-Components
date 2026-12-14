//! 0410 RebalancePanel: targets set per holding on percent sliders, the trades that would get there listed and run on one key. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DataTableVariant, NumberRange, PanelVariant, Size, SliderVariant, StackVariant, TextVariant, button, callout, data_table, mono_readout, panel, slider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RebalancePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RebalancePanelProps {
    /// Holding names.
    #[prop(default)]
    pub holdings: Prop<Vec<SharedString>>,
    /// Current weight per holding, percent.
    #[prop(default)]
    pub weights: Prop<Vec<f64>>,
    /// Portfolio value.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Bar or stepped sliders.
    #[prop(default)]
    pub variant: Prop<RebalancePanelVariant>,
}

/// The looks of [`RebalancePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RebalancePanelVariant {
    /// Bar sliders.
    #[default]
    Bar,
    /// Stepped sliders.
    Steps,
}

/// What a [`RebalancePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RebalancePanelEvent {
    /// The trades were asked for, at these targets.
    #[args(targets)]
    Run(Vec<f64>),
}

/// targets set per holding on percent sliders, the trades that would get there listed and run on one key.
#[component]
pub fn RebalancePanel(props: RebalancePanelProps, cx: Scope<RebalancePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let targets = signal(Vec::<f64>::new());
            effect(move || targets.set(props.weights.get()));
            let target = move |i: usize| targets.with(|t| t.get(i).copied().unwrap_or_default());
            let total = ely_nsh_base::copy::part(copy::RB_FADER_LABELS(), 0);
            let percent = || ely_nsh_base::copy::part(copy::RB_FADER_LABELS(), 1);
            let look = move || match props.variant.get() { RebalancePanelVariant::Bar => SliderVariant::Bar, RebalancePanelVariant::Steps => SliderVariant::Steps };
            let sliders = dynamic(move || props.holdings.get().into_iter().enumerate().map(move |(i, name)| {
                slider().label(name).format(percent()).value(Prop::bind(move || vec![target(i)])).range(NumberRange::new(0.0, 100.0, 1.0)).variant(Prop::bind(look))
                    .on_change(move |v: &Vec<f64>| targets.update(|t| if let (Some(x), Some(n)) = (t.get_mut(i), v.first()) { *x = *n }))
            }).collect::<Vec<_>>());
            let trades = move || props.holdings.with(|h| h.iter().enumerate().map(|(i, name)| {
                let delta = (target(i) - props.weights.with(|w| w.get(i).copied().unwrap_or_default())) * props.value.get() / 100.0;
                vec![name.clone(), SharedString::from(if delta >= 0.0 { copy::RB_BUY() } else { copy::RB_SELL() }), format!("{:.2}", delta.abs()).into(), percent().replace("{value}", &format!("{:.0}", target(i))).into()]
            }).collect::<Vec<_>>());
            let sum = move || targets.with(|t| t.iter().sum::<f64>());
            let off = move || (sum() - 100.0).abs() > 0.5;
            panel().title(copy::RB_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Column).child(text().text(copy::RB_TARGETS()).variant(TextVariant::Muted)).child(sliders)
                )
                .child(
                    mono_readout().label(total).value(Prop::bind(move || SharedString::from(percent().replace("{value}", &format!("{:.0}", sum()))))).size(Size::Small)
                )
                .child(
                    data_table().label(copy::RB_TRADES()).columns(ely_nsh_base::copy::parts(copy::RB_COLUMNS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).rows(Prop::bind(trades)).size(Size::Small).variant(DataTableVariant::Ledger)
                )
                .child(
                    callout().title(copy::RB_SUM()).body(Prop::bind(move || SharedString::from(if off() { copy::RB_SUM_OFF() } else { copy::RB_SUM_OK() }))).variant(Prop::bind(move || if off() { CalloutVariant::Warning } else { CalloutVariant::Note }))
                )
                .child(
                    button().label(copy::RB_RUN()).variant(ButtonVariant::Primary).disabled(Prop::bind(off)).on_press(move || cx.emit(RebalancePanelEvent::Run(targets.get())))
                )
        })
    })
}
