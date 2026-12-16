//! 1237 InstanceCard: one virtual machine on a card: its name, type and region, a lamp for its state, CPU, memory and disk readings, a CPU trace, and a split key to connect or act on it. (compose 82517136)

use ely_nsh_base::{CardVariant, KpiStripVariant, Size, SparklineVariant, SplitButtonVariant, StatusDotVariant, card, kpi_strip, sparkline, split_button, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InstanceCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InstanceCardProps {
    /// The instance.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its machine type.
    #[prop(default)]
    pub machine: Prop<SharedString>,
    /// Its region.
    #[prop(default)]
    pub region: Prop<SharedString>,
    /// 0 running, 1 stopped, 2 failing.
    #[prop(default)]
    pub state: Prop<u32>,
    /// CPU use in percent, oldest first.
    #[prop(default)]
    pub cpu: Prop<Vec<f64>>,
    /// Memory and disk use in percent.
    #[prop(default)]
    pub usage: Prop<Vec<f64>>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<InstanceCardVariant>,
}

/// The looks of [`InstanceCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InstanceCardVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Railed.
    Rail,
}

/// What a [`InstanceCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InstanceCardEvent {
    /// Connect was pressed.
    Connect,
    /// A menu action was chosen.
    #[args(action)]
    Act(u32),
}

/// one virtual machine on a card: its name, type and region, a lamp for its state, CPU, memory and disk readings, a CPU trace, and a split key to connect or act on it.
#[component]
pub fn InstanceCard(props: InstanceCardProps, cx: Scope<InstanceCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pct = |x: f64| SharedString::from(format!("{x:.0}%"));
            card().title(props.name).body(props.machine).meta(props.region).action("")
                .variant(Prop::bind(move || match props.variant.get() { InstanceCardVariant::Outline => CardVariant::Outline, InstanceCardVariant::Rail => CardVariant::Rail }))
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::IN_STATES()).into_iter().nth(props.state.get().min(2) as usize).unwrap_or_default()))).size(Size::Small)
                        .variant(Prop::bind(move || match props.state.get() { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Offline, _ => StatusDotVariant::Busy }))
                )
                .child(
                    kpi_strip().label(copy::IN_USE()).items(split(copy::IN_USE_NAMES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || { let u = props.usage.get(); vec![pct(props.cpu.with(|c| c.last().copied().unwrap_or(0.0))), pct(u.first().copied().unwrap_or(0.0)), pct(u.get(1).copied().unwrap_or(0.0))] }))
                )
                .child(
                    sparkline().label(copy::IN_TRACE()).values(props.cpu).unit("%").variant(SparklineVariant::Line).size(Size::Small)
                )
                .child(
                    split_button().label(copy::IN_CONNECT()).items(split(copy::IN_ACTIONS())).more(copy::IN_MORE()).variant(SplitButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(InstanceCardEvent::Connect))
                        .on_select(move |i: &u32| cx.emit(InstanceCardEvent::Act(*i)))
                )
        })
    })
}
