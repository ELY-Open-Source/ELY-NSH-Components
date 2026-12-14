//! 1152 MaintenanceNotice: planned downtime ahead: what will happen and when, the time left before it starts, the parts affected as tags, and a key to be told when it is over. (compose 3f0af7ff)

use ely_nsh_base::{CardVariant, CountdownVariant, Size, StackVariant, TagVariant, card, countdown, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MaintenanceNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MaintenanceNoticeProps {
    /// What will happen.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it starts, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub starts: Prop<f64>,
    /// The window, as written for people.
    #[prop(default)]
    pub window: Prop<SharedString>,
    /// The parts affected.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// The time left in keycaps or on one line.
    #[prop(default)]
    pub variant: Prop<MaintenanceNoticeVariant>,
}

/// The looks of [`MaintenanceNotice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MaintenanceNoticeVariant {
    /// Keycaps.
    #[default]
    Segments,
    /// One line.
    Inline,
}

/// What a [`MaintenanceNotice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaintenanceNoticeEvent {
    /// Being told when it is over was asked for.
    Subscribe,
}

/// planned downtime ahead: what will happen and when, the time left before it starts, the parts affected as tags, and a key to be told when it is over.
#[component]
pub fn MaintenanceNotice(props: MaintenanceNoticeProps, cx: Scope<MaintenanceNoticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.title).body(props.window).meta(copy::MN_META()).action(copy::MN_SUBSCRIBE()).variant(CardVariant::Rail).on_action(move || cx.emit(MaintenanceNoticeEvent::Subscribe))
                .child(
                    countdown().label(copy::MN_LEFT()).target(props.starts).units(split(copy::MN_UNITS())).done(copy::MN_UNDERWAY())
                        .variant(Prop::bind(move || match props.variant.get() { MaintenanceNoticeVariant::Segments => CountdownVariant::Segments, MaintenanceNoticeVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .children(props.parts.get().into_iter().map(|p| tag().label(p).variant(TagVariant::Outline).size(Size::Small)))
                )
        })
    })
}
