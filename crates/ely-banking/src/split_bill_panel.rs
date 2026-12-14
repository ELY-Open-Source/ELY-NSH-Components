//! 0504 SplitBillPanel: a bill shared out: evenly, or by a slider per person in percent, each share read back in a table before the requests go. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, DataTableVariant, NumberRange, PanelVariant, SegmentedControlVariant, Size, SliderVariant, StackVariant, button, data_table, number_display, panel, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SplitBillPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SplitBillPanelProps {
    /// The bill.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Who shares it.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<SplitBillPanelVariant>,
}

/// The looks of [`SplitBillPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SplitBillPanelVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`SplitBillPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitBillPanelEvent {
    /// The requests were sent, one amount per person.
    #[args(shares)]
    Request(Vec<f64>),
}

/// a bill shared out: evenly, or by a slider per person in percent, each share read back in a table before the requests go.
#[component]
pub fn SplitBillPanel(props: SplitBillPanelProps, cx: Scope<SplitBillPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let mode = signal(0u32);
            let weights = signal(Vec::<f64>::new());
            effect(move || weights.set(props.names.with(|n| vec![100.0 / n.len().max(1) as f64; n.len()])));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shares = move || {
                let n = props.names.with(Vec::len).max(1) as f64;
                weights.with(|w| w.iter().map(|p| if mode.get() == 0 { props.total.get() / n } else { props.total.get() * p / 100.0 }).collect::<Vec<_>>())
            };
            let sliders = dynamic(move || if mode.get() == 0 { stack().variant(StackVariant::Plain).into_element() } else {
                stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(|(i, name)| slider().label(name).format(copy::SB_PERCENT()).variant(SliderVariant::Bar)
                    .value(vec![weights.with(|w| w.get(i).copied().unwrap_or_default())]).range(NumberRange::new(0.0, 100.0, 1.0))
                    .on_change(move |v: &Vec<f64>| weights.update(|w| if let (Some(slot), Some(p)) = (w.get_mut(i), v.first()) { *slot = *p; })))).into_element()
            });
            panel().title(copy::SB_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { SplitBillPanelVariant::Ruled => PanelVariant::Ruled, SplitBillPanelVariant::Inset => PanelVariant::Inset }))
                .child(
                    number_display().value(props.total).decimals(2).label(copy::SB_TOTAL()).unit(props.currency)
                )
                .child(
                    segmented_control().label(copy::SB_HOW()).items(split(copy::SB_HOWS())).value(Prop::bind(move || mode.get())).variant(SegmentedControlVariant::Solid)
                        .on_change(move |i: &u32| mode.set(*i))
                )
                .child(
                    sliders
                )
                .child(
                    data_table().label(copy::SB_SHARES()).columns(split(copy::SB_COLUMNS())).variant(DataTableVariant::Striped).size(Size::Small)
                        .rows(Prop::bind(move || props.names.with(|n| n.iter().zip(shares()).map(|(name, v)| vec![name.clone(), SharedString::from(format!("{v:.2}"))]).collect::<Vec<_>>())))
                )
                .child(
                    button().label(copy::SB_SEND()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SplitBillPanelEvent::Request(shares())))
                )
        })
    })
}
