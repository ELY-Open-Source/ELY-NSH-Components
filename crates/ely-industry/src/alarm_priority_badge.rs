//! 2264 AlarmPriorityBadge: an alarm's priority as a badge: the priority named with how many stand at it, a lamp lit while any are unacknowledged, and what the priority asks of the operator. (compose 247baaca)

use ely_nsh_base::{BadgeVariant, CaptionVariant, LedIndicatorVariant, Size, StackVariant, badge, caption, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmPriorityBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmPriorityBadgeProps {
    /// 0 urgent, 1 high, 2 medium, 3 low.
    #[prop(default)]
    pub priority: Prop<u32>,
    /// Alarms at this priority.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Whether any are unacknowledged.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// Ink, accent, outline or live.
    #[prop(default)]
    pub variant: Prop<AlarmPriorityBadgeVariant>,
}

/// The looks of [`AlarmPriorityBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmPriorityBadgeVariant {
    /// Ink.
    #[default]
    Ink,
    /// Accent.
    Accent,
    /// Outline.
    Outline,
    /// Live.
    Live,
}

/// an alarm's priority as a badge: the priority named with how many stand at it, a lamp lit while any are unacknowledged, and what the priority asks of the operator.
#[component]
pub fn AlarmPriorityBadge(props: AlarmPriorityBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = move |s: SharedString| split(s).get(props.priority.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(Prop::bind(move || pick(copy::AP_NAMES()))).lit(props.lit).on(copy::AP_UNACKED()).off(copy::AP_ACKED()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                )
                .child(
                    badge().label(Prop::bind(move || SharedString::from(format!("{} {}", pick(copy::AP_NAMES()), props.count.get())))).announce(copy::AP_ANNOUNCE())
                        .variant(Prop::bind(move || match props.variant.get() { AlarmPriorityBadgeVariant::Ink => BadgeVariant::Ink, AlarmPriorityBadgeVariant::Accent => BadgeVariant::Accent, AlarmPriorityBadgeVariant::Outline => BadgeVariant::Outline, AlarmPriorityBadgeVariant::Live => BadgeVariant::Live }))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || pick(copy::AP_RESPONSES())))
                )
        })
    })
}
