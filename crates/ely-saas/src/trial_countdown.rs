//! 1114 TrialCountdown: a free trial running out: the time left in keycaps, a ring of how much of the trial is used, and a card urging an upgrade before it ends. (compose 3f0af7ff)

use ely_nsh_base::{CardVariant, CountdownVariant, ProgressRingVariant, Size, StackVariant, card, countdown, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrialCountdown`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrialCountdownProps {
    /// When the trial began, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub starts: Prop<f64>,
    /// When it ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// The plan being tried.
    #[prop(default)]
    pub plan: Prop<SharedString>,
    /// Keycaps or one line.
    #[prop(default)]
    pub variant: Prop<TrialCountdownVariant>,
}

/// The looks of [`TrialCountdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrialCountdownVariant {
    /// Keycaps.
    #[default]
    Segments,
    /// One line.
    Inline,
}

/// What a [`TrialCountdown`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrialCountdownEvent {
    /// Upgrading was asked for.
    Upgrade,
}

/// a free trial running out: the time left in keycaps, a ring of how much of the trial is used, and a card urging an upgrade before it ends.
#[component]
pub fn TrialCountdown(props: TrialCountdownProps, cx: Scope<TrialCountdownEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let used = move || { let span = (props.ends.get() - props.starts.get()).max(1.0); ((nsh_core::time::unix_ms() - props.starts.get()) / span * 100.0).clamp(0.0, 100.0) };
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::TC_USED()).value(Prop::bind(used)).format(copy::TC_FORMAT()).variant(ProgressRingVariant::Ticks).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            countdown().label(copy::TC_LEFT()).target(props.ends).units(split(copy::TC_UNITS())).done(copy::TC_OVER())
                                .variant(Prop::bind(move || match props.variant.get() { TrialCountdownVariant::Segments => CountdownVariant::Segments, TrialCountdownVariant::Inline => CountdownVariant::Inline }))
                        )
                        .child(
                            card().title(Prop::bind(move || SharedString::from(copy::TC_TITLE().replace("{plan}", &props.plan.get())))).body(copy::TC_BODY()).action(copy::TC_UPGRADE()).variant(CardVariant::Rail)
                                .on_action(move || cx.emit(TrialCountdownEvent::Upgrade))
                        )
                )
        })
    })
}
