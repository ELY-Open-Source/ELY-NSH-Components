//! 2276 SisStatus: the safety instrumented system: each safety function with its state — healthy, bypassed or tripped — when its proof test falls due, and how many stand bypassed. (compose 247baaca)

use ely_nsh_base::{BadgeVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, StatusDotVariant, badge, heading, icon_button, label, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SisStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SisStatusProps {
    /// Each safety function.
    #[prop(default)]
    pub functions: Prop<Vec<SharedString>>,
    /// Each one's state: 0 healthy, 1 bypassed, 2 tripped.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// When each proof test falls due.
    #[prop(default)]
    pub due: Prop<Vec<SharedString>>,
    /// Ink or accent count.
    #[prop(default)]
    pub variant: Prop<SisStatusVariant>,
}

/// The looks of [`SisStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SisStatusVariant {
    /// An ink count.
    #[default]
    Ink,
    /// An accent count.
    Accent,
}

/// What a [`SisStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SisStatusEvent {
    /// A function was opened.
    #[args(function_index)]
    Open(u32),
}

/// the safety instrumented system: each safety function with its state — healthy, bypassed or tripped — when its proof test falls due, and how many stand bypassed.
#[component]
pub fn SisStatus(props: SisStatusProps, cx: Scope<SisStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::SS_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(props.states.with(|s| s.iter().filter(|v| **v == 1).count()).to_string()))).announce(copy::SS_BYPASSED()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { SisStatusVariant::Ink => BadgeVariant::Ink, SisStatusVariant::Accent => BadgeVariant::Accent }))
                        )
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.functions.get().into_iter().enumerate().map(move |(i, f)| { let s = props.states.with(|v| v.get(i).copied().unwrap_or(0));
                        stack().variant(StackVariant::Row)
                        .child(status_dot().label(split(copy::SS_STATES()).get(s as usize).cloned().unwrap_or_default()).variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, _ => StatusDotVariant::Busy }))
                        .child(label().text(f).note(SharedString::from(copy::SS_DUE().replace("{date}", &props.due.with(|d| d.get(i).cloned().unwrap_or_default())))))
                        .child(icon_button().glyph(IconGlyph::ArrowRight).label(copy::SS_OPEN()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(SisStatusEvent::Open(i as u32)))).into_element() }).collect::<Vec<_>>()))
                )
        })
    })
}
