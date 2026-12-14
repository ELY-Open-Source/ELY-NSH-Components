//! 1282 LoopRegion: the loop over the song: a switch to loop, the brace to set its bars, its length, and keys to halve or double it. (compose 39f40aa2)

use ely_nsh_base::{LoopBraceEvent, LoopBraceVariant, Size, StackVariant, button_group, loop_brace, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoopRegion`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoopRegionProps {
    /// The first bar from 0.
    #[prop(default)]
    pub start: Prop<u32>,
    /// The bar after the last.
    #[prop(default)]
    pub end: Prop<u32>,
    /// Bars on the ruler, 4 to 64.
    #[prop(default)]
    pub total: Prop<u32>,
    /// Looping is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Paper or ink brace.
    #[prop(default)]
    pub variant: Prop<LoopRegionVariant>,
}

/// The looks of [`LoopRegion`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoopRegionVariant {
    /// A paper brace.
    #[default]
    Paper,
    /// An ink brace.
    Ink,
}

/// What a [`LoopRegion`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoopRegionEvent {
    /// The loop moved or resized.
    #[args(start, end)]
    Change(u32, u32),
    /// Looping was switched.
    #[args(on)]
    Toggle(bool),
}

/// the loop over the song: a switch to loop, the brace to set its bars, its length, and keys to halve or double it.
#[component]
pub fn LoopRegion(props: LoopRegionProps, cx: Scope<LoopRegionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal((props.start.get_untracked(), props.end.get_untracked().max(props.start.get_untracked() + 1)));
            let resize = move |k: u32| { let (a, b) = span.get(); let n = b - a; let n = if k == 0 { (n / 2).max(1) } else { (n * 2).min(props.total.get().clamp(4, 64) - a) }; span.set((a, a + n)); cx.emit(LoopRegionEvent::Change(a, a + n)) };
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::LR_LOOP()).on(copy::LR_ON()).off(copy::LR_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(LoopRegionEvent::Toggle(*v)))
                )
                .child(
                    loop_brace().label(copy::LR_BRACE()).values(Prop::bind(move || { let (a, b) = span.get(); vec![a, b] })).total(Prop::bind(move || props.total.get().clamp(4, 64))).labels(split(copy::LR_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { LoopRegionVariant::Paper => LoopBraceVariant::Paper, LoopRegionVariant::Ink => LoopBraceVariant::Ink }))
                        .on_change(move |e: &LoopBraceEvent| { let LoopBraceEvent::Change(a, b) = e; span.set((*a, *b)); cx.emit(LoopRegionEvent::Change(*a, *b)) })
                )
                .child(
                    button_group().label(copy::LR_RESIZE()).items(split(copy::LR_KEYS())).size(Size::Small).on_press(move |k: &u32| resize(*k))
                )
        })
    })
}
