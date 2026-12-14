//! 1765 LastTrainWarning: the last train home: how long until it leaves, a warning to set off, and a link to the night bus. (compose f117ead0)

use ely_nsh_base::{AlertVariant, CountdownVariant, LinkVariant, PanelVariant, alert, countdown, link, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LastTrainWarning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LastTrainWarningProps {
    /// When it leaves, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub departs: Prop<f64>,
    /// The line and where it goes.
    #[prop(default)]
    pub line: Prop<SharedString>,
    /// Keycap or inline countdown.
    #[prop(default)]
    pub variant: Prop<LastTrainWarningVariant>,
}

/// The looks of [`LastTrainWarning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LastTrainWarningVariant {
    /// A keycap countdown.
    #[default]
    Keys,
    /// An inline countdown.
    Inline,
}

/// What a [`LastTrainWarning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LastTrainWarningEvent {
    /// The night bus link was pressed.
    NightBus,
}

/// the last train home: how long until it leaves, a warning to set off, and a link to the night bus.
#[component]
pub fn LastTrainWarning(props: LastTrainWarningProps, cx: Scope<LastTrainWarningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::LT_TITLE()).meta(props.line).variant(PanelVariant::Ink)
                .child(
                    countdown().label(copy::LT_LEAVES()).target(props.departs).units(split(copy::LT_UNITS())).done(copy::LT_GONE())
                        .variant(Prop::bind(move || match props.variant.get() { LastTrainWarningVariant::Keys => CountdownVariant::Segments, LastTrainWarningVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    alert().title(copy::LT_WARN()).body(copy::LT_WARN_BODY()).variant(AlertVariant::Warning)
                )
                .child(
                    link().text(copy::LT_NIGHT_BUS()).variant(LinkVariant::Inline).on_press(move || cx.emit(LastTrainWarningEvent::NightBus))
                )
        })
    })
}
