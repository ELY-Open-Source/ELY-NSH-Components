//! 1187 DeploymentTimeline: what went where and when: a switch between environments, that environment's deploys on a rail with the live one tagged, and the chosen deploy's version, author and duration. (compose 849b3d11)

use ely_nsh_base::{DescriptionListVariant, Size, StackVariant, TimelineVariant, description_list, segmented_control, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeploymentTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeploymentTimelineProps {
    /// The environments.
    #[prop(default)]
    pub environments: Prop<Vec<SharedString>>,
    /// Each deploy's version, oldest first.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// Each deploy's environment.
    #[prop(default)]
    pub targets: Prop<Vec<u32>>,
    /// When each went out.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Who shipped each.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// How long each took.
    #[prop(default)]
    pub minutes: Prop<Vec<f64>>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<DeploymentTimelineVariant>,
}

/// The looks of [`DeploymentTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeploymentTimelineVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`DeploymentTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeploymentTimelineEvent {
    /// A deploy was opened: its index.
    #[args(deploy)]
    Select(u32),
}

/// what went where and when: a switch between environments, that environment's deploys on a rail with the live one tagged, and the chosen deploy's version, author and duration.
#[component]
pub fn DeploymentTimeline(props: DeploymentTimelineProps, cx: Scope<DeploymentTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let env = signal(0u32);
            let at = signal(None::<usize>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.targets.with(|t| t.iter().enumerate().filter(|(_, x)| **x == env.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let chosen = move || at.get().or_else(|| keep().last().copied());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::DT_ENV()).items(props.environments).value(Prop::bind(move || env.get())).size(Size::Small).on_change(move |i: &u32| { at.set(None); env.set(*i) })
                )
                .child(
                    timeline().label(copy::DT_LABEL()).now(copy::DT_LIVE()).details(Vec::<SharedString>::new())
                        .events(Prop::bind(move || props.versions.with(|v| keep().into_iter().map(|i| pick(v, i)).collect::<Vec<_>>())))
                        .times(Prop::bind(move || props.times.with(|t| keep().into_iter().map(|i| pick(t, i)).collect::<Vec<_>>())))
                        .current(Prop::bind(move || keep().len().saturating_sub(1) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { DeploymentTimelineVariant::Rail => TimelineVariant::Rail, DeploymentTimelineVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { at.set(Some(*x)); cx.emit(DeploymentTimelineEvent::Select(*x as u32)) } })
                )
                .child(
                    description_list().title(copy::DT_CHOSEN()).terms(split(copy::DT_TERMS())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || chosen().map(|i| vec![props.versions.with(|v| pick(v, i)), props.authors.with(|a| pick(a, i)), SharedString::from(copy::DT_MINUTES().replace("{n}", &format!("{:.1}", props.minutes.with(|m| m.get(i).copied().unwrap_or(0.0)))))]).unwrap_or_default()))
                )
        })
    })
}
