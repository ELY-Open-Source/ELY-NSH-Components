//! 2030 CopyrightCheck: checking an upload for claims: a ring filling while it scans, then a clear stamp or each claim with its owner, the span it covers and a dispute key. (compose 91068e5b)

use ely_nsh_base::{AlertVariant, NotificationVariant, ProgressRingVariant, StackVariant, alert, notification, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CopyrightCheck`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CopyrightCheckProps {
    /// How much is scanned, 0 to 1.
    #[prop(default)]
    pub scanned: Prop<f64>,
    /// The claimed works.
    #[prop(default)]
    pub claims: Prop<Vec<SharedString>>,
    /// Each claim's owner.
    #[prop(default)]
    pub owners: Prop<Vec<SharedString>>,
    /// The part each covers.
    #[prop(default)]
    pub spans: Prop<Vec<SharedString>>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<CopyrightCheckVariant>,
}

/// The looks of [`CopyrightCheck`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CopyrightCheckVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// What a [`CopyrightCheck`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopyrightCheckEvent {
    /// A claim was disputed.
    #[args(claim)]
    Dispute(u32),
}

/// checking an upload for claims: a ring filling while it scans, then a clear stamp or each claim with its owner, the span it covers and a dispute key.
#[component]
pub fn CopyrightCheck(props: CopyrightCheckProps, cx: Scope<CopyrightCheckEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let result = dynamic(move || if props.scanned.get() < 1.0 { stack().variant(StackVariant::Column).into_element() } else if props.claims.with(|c| c.is_empty()) {
              alert().title(copy::CK_CLEAR()).body(copy::CK_CLEAR_BODY()).action("").dismiss("").variant(AlertVariant::Success).into_element()
            } else {
              stack().variant(StackVariant::Column).children(props.claims.get().into_iter().enumerate().map(move |(i, c)|
                notification().title(c).body(SharedString::from(copy::CK_CLAIM().replace("{owner}", &props.owners.with(|o| o.get(i).cloned().unwrap_or_default())).replace("{span}", &props.spans.with(|s| s.get(i).cloned().unwrap_or_default()))))
                  .time("").actions(vec![SharedString::from(copy::CK_DISPUTE())]).dismiss("").unread("").variant(NotificationVariant::Row)
                  .on_action(move |_: &u32| cx.emit(CopyrightCheckEvent::Dispute(i as u32))))).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    progress_ring().label(copy::CK_SCAN()).format(copy::CK_FORMAT()).value(Prop::bind(move || props.scanned.get().clamp(0.0, 1.0) * 100.0))
                        .variant(Prop::bind(move || match props.variant.get() { CopyrightCheckVariant::Ticks => ProgressRingVariant::Ticks, CopyrightCheckVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    result
                )
        })
    })
}
