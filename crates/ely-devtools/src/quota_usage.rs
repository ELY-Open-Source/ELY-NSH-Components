//! 1253 QuotaUsage: an account's quotas: each quota's name, a bar of how much is used with used and limit, and a key to ask for more on those past 80 percent. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ProgressBarVariant, Size, StackVariant, TextVariant, button, heading, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuotaUsage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuotaUsageProps {
    /// The quotas.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How much of each is used.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// Each quota's limit.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// A filled or a cell bar.
    #[prop(default)]
    pub variant: Prop<QuotaUsageVariant>,
}

/// The looks of [`QuotaUsage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuotaUsageVariant {
    /// Filled.
    #[default]
    Fill,
    /// Cells.
    Cells,
}

/// What a [`QuotaUsage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuotaUsageEvent {
    /// More of a quota was asked for.
    #[args(quota)]
    Request(u32),
}

/// an account's quotas: each quota's name, a bar of how much is used with used and limit, and a key to ask for more on those past 80 percent.
#[component]
pub fn QuotaUsage(props: QuotaUsageProps, cx: Scope<QuotaUsageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let u = props.used.with(|x| x.get(i).copied().unwrap_or(0.0)); let l = props.limits.with(|x| x.get(i).copied().unwrap_or(0.0)); let pct = if l > 0.0 { u / l * 100.0 } else { 0.0 };
                stack().variant(StackVariant::Row)
                    .child(progress_bar().label(n).value(pct).format(SharedString::from(copy::QU_FORMAT().replace("{used}", &format!("{u:.0}")).replace("{limit}", &format!("{l:.0}")))).size(Size::Small)
                        .variant(match props.variant.get() { QuotaUsageVariant::Fill => ProgressBarVariant::Fill, QuotaUsageVariant::Cells => ProgressBarVariant::Cells }))
                    .child(if pct >= 80.0 { button().label(copy::QU_REQUEST()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(QuotaUsageEvent::Request(i as u32))).into_element() } else { text().variant(TextVariant::Muted).text(copy::QU_OK()).into_element() }) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::QU_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
