//! 0450 RiskDisclosureSheet: a risk disclosure read to the end in a scroll area, its sections headed; acknowledging unlocks only once the box is ticked. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, HeadingVariant, PanelVariant, ScrollAreaVariant, Size, StackVariant, TextVariant, button, checkbox, heading, panel, scroll_area, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RiskDisclosureSheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RiskDisclosureSheetProps {
    /// Section titles.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// Section texts.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// Rail or native scroll.
    #[prop(default)]
    pub variant: Prop<RiskDisclosureSheetVariant>,
}

/// The looks of [`RiskDisclosureSheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RiskDisclosureSheetVariant {
    /// A ruled scroll rail.
    #[default]
    Rail,
    /// The platform's scroll bar.
    Native,
}

/// What a [`RiskDisclosureSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RiskDisclosureSheetEvent {
    /// It was acknowledged.
    Acknowledge,
}

/// a risk disclosure read to the end in a scroll area, its sections headed; acknowledging unlocks only once the box is ticked.
#[component]
pub fn RiskDisclosureSheet(props: RiskDisclosureSheetProps, cx: Scope<RiskDisclosureSheetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let read = signal(false);
            let sections = dynamic(move || props.sections.get().into_iter().enumerate().map(move |(i, title)| stack().variant(StackVariant::Column)
                .child(heading().text(title).index(SharedString::from(format!("{:02}", i + 1))).variant(HeadingVariant::Section))
                .child(text().text(Prop::bind(move || props.bodies.with(|b| b.get(i).cloned().unwrap_or_default()))).variant(TextVariant::Body))).collect::<Vec<_>>());
            panel().title(copy::RS_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    scroll_area().label(copy::RS_TITLE()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { RiskDisclosureSheetVariant::Rail => ScrollAreaVariant::Rail, RiskDisclosureSheetVariant::Native => ScrollAreaVariant::Native }))
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(sections)
                        )
                )
                .child(
                    checkbox().label(copy::RS_READ()).checked(Prop::bind(move || read.get())).on_change(move |on: &bool| read.set(*on))
                )
                .child(
                    button().label(copy::RS_ACKNOWLEDGE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !read.get())).on_press(move || cx.emit(RiskDisclosureSheetEvent::Acknowledge))
                )
        })
    })
}
