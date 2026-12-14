//! 0496 AmountKeypad: an amount typed on a keypad into a segment window, two places at most and never past the limit, then confirmed. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, IconGlyph, KeyCapVariant, SegmentDisplayVariant, Size, StackVariant, button, key_cap, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AmountKeypad`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AmountKeypadProps {
    /// The currency code after the amount.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The largest amount taken.
    #[prop(default)]
    pub max: Prop<f64>,
    /// Outlined or solid keys.
    #[prop(default)]
    pub variant: Prop<AmountKeypadVariant>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`AmountKeypad`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AmountKeypadVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`AmountKeypad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AmountKeypadEvent {
    /// The amount was confirmed.
    #[args(amount)]
    Done(f64),
}

/// an amount typed on a keypad into a segment window, two places at most and never past the limit, then confirmed.
#[component]
pub fn AmountKeypad(props: AmountKeypadProps, cx: Scope<AmountKeypadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(String::new());
            let value = move || typed.with(|t| t.parse::<f64>().unwrap_or(0.0));
            let press = move |key: &'static str| typed.update(|t| {
                let next = if key == "<" { t[..t.len().saturating_sub(1)].to_owned() } else { format!("{t}{key}") };
                let places = next.split_once('.').map_or(0, |(_, p)| p.len());
                let fits = next.matches('.').count() <= 1 && places <= 2 && next.parse::<f64>().map_or(next.is_empty() || next == ".", |v| v <= props.max.get());
                if fits { *t = next; }
            });
            let look = move || match props.variant.get() { AmountKeypadVariant::Outline => KeyCapVariant::Outline, AmountKeypadVariant::Solid => KeyCapVariant::Primary };
            let keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "0"].into_iter()
                .map(move |k| key_cap().label(k).variant(Prop::bind(look)).size(props.size).on_press(move || press(k)).into_element())
                .chain([key_cap().label(copy::AK_DELETE()).glyph(Some(IconGlyph::Undo)).variant(Prop::bind(look)).size(props.size).on_press(move || press("<")).into_element()]);
            stack().variant(StackVariant::Column)
                .child(
                    segment_display().label(copy::AK_AMOUNT()).unit(props.currency).places(10).variant(SegmentDisplayVariant::Lcd).size(props.size)
                        .value(Prop::bind(move || SharedString::from(typed.with(|t| if t.is_empty() { "0".to_owned() } else { t.clone() }))))
                )
                .child(
                    stack().variant(StackVariant::Grid).columns(3)
                        .children(keys)
                )
                .child(
                    button().label(copy::AK_DONE()).variant(ButtonVariant::Primary).size(props.size).disabled(Prop::bind(move || value() <= 0.0))
                        .on_press(move || cx.emit(AmountKeypadEvent::Done(value())))
                )
        })
    })
}
