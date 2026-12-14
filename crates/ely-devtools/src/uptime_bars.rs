//! 1212 UptimeBars: uptime per service: a switch between the last 30, 60 and 90 days, and each service's daily uptime as bars with its average. (compose 849b3d11)

use ely_nsh_base::{BadgeVariant, Size, SparklineVariant, StackVariant, badge, segmented_control, sparkline, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UptimeBars`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UptimeBarsProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each service's uptime per day in percent, oldest first.
    #[prop(default)]
    pub uptime: Prop<Vec<Vec<f64>>>,
    /// Bars or a line.
    #[prop(default)]
    pub variant: Prop<UptimeBarsVariant>,
}

/// The looks of [`UptimeBars`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UptimeBarsVariant {
    /// Bars.
    #[default]
    Bars,
    /// A line.
    Line,
}

/// uptime per service: a switch between the last 30, 60 and 90 days, and each service's daily uptime as bars with its average.
#[component]
pub fn UptimeBars(props: UptimeBarsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let span = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let days = move || (span.get() as usize + 1) * 30;
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.services.get().into_iter().enumerate().map(move |(i, n)| { let v = props.uptime.with(|u| u.get(i).map(|d| d[d.len().saturating_sub(days())..].to_vec()).unwrap_or_default());
                let mean = if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 };
                stack().variant(StackVariant::Row)
                    .child(text().text(n))
                    .child(sparkline().label(copy::UB_TREND()).unit(copy::UB_UNIT()).values(v).size(Size::Large)
                        .variant(match props.variant.get() { UptimeBarsVariant::Bars => SparklineVariant::Bars, UptimeBarsVariant::Line => SparklineVariant::Line }))
                    .child(badge().label(SharedString::from(copy::UB_AVG().replace("{value}", &format!("{mean:.2}")))).variant(BadgeVariant::Outline).size(Size::Small)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::UB_SPAN()).items(split(copy::UB_SPANS())).value(Prop::bind(move || span.get())).size(Size::Small).on_change(move |i: &u32| span.set(*i))
                )
                .child(
                    rows
                )
        })
    })
}
