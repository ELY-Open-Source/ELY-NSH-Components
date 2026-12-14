//! 2059 HomepageCurator: laying out the front page: the slots from lead down, the story in each, keys to move a story up or down, and a key to publish the layout. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, TextVariant, button, caption, heading, icon_button, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HomepageCurator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HomepageCuratorProps {
    /// The stories in slot order.
    #[prop(default)]
    pub stories: Prop<Vec<SharedString>>,
    /// The slot names.
    #[prop(default)]
    pub slots: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<HomepageCuratorVariant>,
}

/// The looks of [`HomepageCurator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HomepageCuratorVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`HomepageCurator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HomepageCuratorEvent {
    /// The order changed, as story indices.
    #[args(order)]
    Reorder(Vec<u32>),
    /// The layout was published.
    #[args(order)]
    Publish(Vec<u32>),
}

/// laying out the front page: the slots from lead down, the story in each, keys to move a story up or down, and a key to publish the layout.
#[component]
pub fn HomepageCurator(props: HomepageCuratorProps, cx: Scope<HomepageCuratorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let order = signal(Vec::<u32>::new());
            let current = move || { let o = order.get(); if o.is_empty() { (0..props.stories.with(|s| s.len()) as u32).collect::<Vec<_>>() } else { o } };
            let shift = move |at: usize, by: isize| { let mut o = current(); let to = at as isize + by; if to >= 0 && (to as usize) < o.len() { o.swap(at, to as usize); order.set(o.clone()); cx.emit(HomepageCuratorEvent::Reorder(o)) } };
            let rows = dynamic(move || { let o = current();
              stack().variant(StackVariant::Column).children(o.into_iter().enumerate().map(move |(at, s)|
                stack().variant(StackVariant::Row)
                  .child(caption().text(props.slots.with(|n| n.get(at).cloned().unwrap_or_default())).variant(CaptionVariant::Note))
                  .child(text().text(props.stories.with(|n| n.get(s as usize).cloned().unwrap_or_default())).variant(match props.variant.get() { HomepageCuratorVariant::Rows => TextVariant::Body, HomepageCuratorVariant::Index => TextVariant::Card }))
                  .child(icon_button().glyph(IconGlyph::ChevronUp).label(copy::HC_UP()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || shift(at, -1)))
                  .child(icon_button().glyph(IconGlyph::ChevronDown).label(copy::HC_DOWN()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || shift(at, 1))))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::HC_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
                .child(
                    button().label(copy::HC_PUBLISH()).variant(ButtonVariant::Primary).on_press(move || cx.emit(HomepageCuratorEvent::Publish(current())))
                )
        })
    })
}
