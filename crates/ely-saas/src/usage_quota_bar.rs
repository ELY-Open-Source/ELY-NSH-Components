//! 1069 UsageQuotaBar: how much of a plan is used: a bar per resource with its use against the limit, and a banner that warns once any passes four fifths with a key to upgrade. (compose 3f0af7ff)

use ely_nsh_base::{BannerVariant, ProgressBarVariant, Size, StackVariant, TextVariant, banner, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UsageQuotaBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UsageQuotaBarProps {
    /// The metered resources.
    #[prop(default)]
    pub resources: Prop<Vec<SharedString>>,
    /// How much of each is used.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// Each resource's limit.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// Each resource's unit.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Filled, cell or scan bars.
    #[prop(default)]
    pub variant: Prop<UsageQuotaBarVariant>,
}

/// The looks of [`UsageQuotaBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UsageQuotaBarVariant {
    /// Filled bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
    /// Scan bars.
    Scan,
}

/// What a [`UsageQuotaBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UsageQuotaBarEvent {
    /// Upgrading was asked for.
    Upgrade,
}

/// how much of a plan is used: a bar per resource with its use against the limit, and a banner that warns once any passes four fifths with a key to upgrade.
#[component]
pub fn UsageQuotaBar(props: UsageQuotaBarProps, cx: Scope<UsageQuotaBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let share = move |i: usize| { let u = props.used.with(|v| v.get(i).copied().unwrap_or(0.0)); let l = props.limits.with(|v| v.get(i).copied().unwrap_or(0.0)); if l > 0.0 { (u / l * 100.0).min(100.0) } else { 0.0 } };
            let near = move || props.resources.with(|r| (0..r.len()).any(|i| share(i) >= 80.0));
            let bars = dynamic(move || stack().variant(StackVariant::Column).children(props.resources.get().into_iter().enumerate().map(|(i, name)| stack().variant(StackVariant::Column)
                .child(progress_bar().label(name).value(share(i)).format(copy::UQ_FORMAT()).size(Size::Small)
                    .variant(match props.variant.get() { UsageQuotaBarVariant::Fill => ProgressBarVariant::Fill, UsageQuotaBarVariant::Cells => ProgressBarVariant::Cells, UsageQuotaBarVariant::Scan => ProgressBarVariant::Scan }))
                .child(text().variant(TextVariant::Muted).text(SharedString::from(copy::UQ_OF().replace("{used}", &format!("{}", props.used.with(|v| v.get(i).copied().unwrap_or(0.0)))).replace("{limit}", &format!("{}", props.limits.with(|v| v.get(i).copied().unwrap_or(0.0)))).replace("{unit}", &props.units.with(|v| v.get(i).cloned().unwrap_or_default())))))))
                .into_element());
            stack().variant(StackVariant::Column)
                .child(
                    bars
                )
                .child(
                    banner().message(Prop::bind(move || SharedString::from(if near() { copy::UQ_NEAR() } else { copy::UQ_FINE() }))).action(copy::UQ_UPGRADE())
                        .variant(Prop::bind(move || if near() { BannerVariant::Warning } else { BannerVariant::Info }))
                        .on_action(move || cx.emit(UsageQuotaBarEvent::Upgrade))
                )
        })
    })
}
