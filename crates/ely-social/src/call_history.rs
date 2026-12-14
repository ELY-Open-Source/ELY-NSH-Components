//! 1934 CallHistory: past calls: all or missed only, each with an in, out or missed mark, the name, when and how long, and a call-back key. (compose 514165b9)

use ely_nsh_base::{IconButtonVariant, IconGlyph, IconVariant, SegmentedControlVariant, Size, StackVariant, icon, icon_button, label, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallHistory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallHistoryProps {
    /// Who each call was with.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each call's kind: 0 in, 1 out, 2 missed.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// When and how long, as shown.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Outline or quiet call-back keys.
    #[prop(default)]
    pub variant: Prop<CallHistoryVariant>,
}

/// The looks of [`CallHistory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallHistoryVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Quiet keys.
    Quiet,
}

/// What a [`CallHistory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallHistoryEvent {
    /// A call back was made.
    #[args(call)]
    Call(u32),
}

/// past calls: all or missed only, each with an in, out or missed mark, the name, when and how long, and a call-back key.
#[component]
pub fn CallHistory(props: CallHistoryProps, cx: Scope<CallHistoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let missed = signal(0u32);
            let rows = dynamic(move || { let only = missed.get() == 1; stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().filter(move |(i, _)| !only || props.kinds.with(|k| k.get(*i).copied() == Some(2))).map(move |(i, n)| { let i = i as u32;
              let kind = props.kinds.with(|k| k.get(i as usize).copied().unwrap_or(0)).min(2);
              stack().variant(StackVariant::Row)
                .child(icon().glyph([IconGlyph::ArrowRight, IconGlyph::ArrowUpRight, IconGlyph::Alert][kind as usize]).label(SharedString::from(ely_nsh_base::copy::parts(copy::CY_KINDS()).into_iter().nth(kind as usize).unwrap_or_default())).variant(if kind == 2 { IconVariant::Accent } else { IconVariant::Muted }).size(Size::Small))
                .child(label().text(n).note(props.times.with(|t| t.get(i as usize).cloned().unwrap_or_default())))
                .child(icon_button().glyph(IconGlyph::Mic).label(copy::CY_CALL()).size(Size::Small).variant(match props.variant.get() { CallHistoryVariant::Outline => IconButtonVariant::Outline, CallHistoryVariant::Quiet => IconButtonVariant::Quiet }).on_press(move || cx.emit(CallHistoryEvent::Call(i)))) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CY_SHOW()).items(split(copy::CY_FILTERS())).value(missed).size(Size::Small).variant(SegmentedControlVariant::Solid)
                        .on_change(move |i: &u32| missed.set(*i))
                )
                .child(
                    rows
                )
        })
    })
}
