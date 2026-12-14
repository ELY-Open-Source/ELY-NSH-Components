//! 1200 LogStream: logs as they arrive: a live lamp, a switch between services, a count of lines, and the stream filtered by level and pinned to the newest line. (compose 849b3d11)

use ely_nsh_base::{LedIndicatorVariant, LogViewerVariant, Size, StackVariant, TextVariant, led_indicator, log_viewer, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LogStream`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LogStreamProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each line's service.
    #[prop(default)]
    pub sources: Prop<Vec<u32>>,
    /// The lines, oldest first, as `LEVEL: message`.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The stream is connected.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Console or bare.
    #[prop(default)]
    pub variant: Prop<LogStreamVariant>,
}

/// The looks of [`LogStream`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LogStreamVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// logs as they arrive: a live lamp, a switch between services, a count of lines, and the stream filtered by level and pinned to the newest line.
#[component]
pub fn LogStream(props: LogStreamProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let show = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.lines.with(|l| props.sources.with(|s| l.iter().enumerate().filter(|(i, _)| show.get() == 0 || s.get(*i).copied().unwrap_or(0) + 1 == show.get()).map(|(_, x)| x.clone()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::LT_LIVE()).lit(props.live).on(copy::LT_ON()).off(copy::LT_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                        .child(
                            segmented_control().label(copy::LT_SOURCE()).value(Prop::bind(move || show.get())).size(Size::Small).on_change(move |i: &u32| show.set(*i))
                                .items(Prop::bind(move || std::iter::once(SharedString::from(copy::LT_ALL())).chain(props.services.get()).collect::<Vec<_>>()))
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::LT_COUNT().replace("{n}", &keep().len().to_string()))))
                        )
                )
                .child(
                    log_viewer().label(copy::LT_LABEL()).lines(Prop::bind(keep)).placeholder(copy::LT_FILTER_HINT()).levels(split(copy::LT_LEVELS())).follow(copy::LT_FOLLOW()).paused(copy::LT_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { LogStreamVariant::Console => LogViewerVariant::Console, LogStreamVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
