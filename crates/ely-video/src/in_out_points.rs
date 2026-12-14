//! 1392 InOutPoints: the in and out points of a clip: a range rail, the in, out and length as a list, and keys to mark or clear them. (compose dd463052)

use ely_nsh_base::{DescriptionListVariant, NumberRange, Size, SliderVariant, StackVariant, button_group, description_list, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InOutPoints`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InOutPointsProps {
    /// The clip length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// The in and out points in seconds.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<InOutPointsVariant>,
}

/// The looks of [`InOutPoints`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InOutPointsVariant {
    /// The figures in rows.
    #[default]
    Rows,
    /// The figures in cells.
    Cells,
}

/// What a [`InOutPoints`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InOutPointsEvent {
    /// The points moved.
    #[args(start, end)]
    Change(f64, f64),
    /// The points were cleared.
    Clear,
}

/// the in and out points of a clip: a range rail, the in, out and length as a list, and keys to mark or clear them.
#[component]
pub fn InOutPoints(props: InOutPointsProps, cx: Scope<InOutPointsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(props.points.with_untracked(|p| (p.first().copied().unwrap_or(0.0), p.get(1).copied().unwrap_or(props.duration.get_untracked()))));
            let facts = move || { let (a, b) = span.get(); vec![SharedString::from(format!("{a:.2} s")), SharedString::from(format!("{b:.2} s")), SharedString::from(format!("{:.2} s", b - a))] };
            let act = move |k: u32| { let (a, b) = span.get(); if k == 0 { cx.emit(InOutPointsEvent::Change(a, b)) } else { span.set((0.0, props.duration.get())); cx.emit(InOutPointsEvent::Clear) } };
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::IO_RANGE()).format(copy::IO_SECONDS()).thumbs(split(copy::IO_THUMBS())).value(Prop::bind(move || { let (a, b) = span.get(); vec![a, b] })).range(Prop::bind(move || NumberRange::new(0.0, props.duration.get().max(0.1), 0.04))).variant(SliderVariant::Range).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| { let (a, b) = (v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0)); span.set((a, b)); cx.emit(InOutPointsEvent::Change(a, b)) })
                )
                .child(
                    description_list().title(copy::IO_FACTS()).terms(split(copy::IO_TERMS())).details(Prop::bind(facts))
                        .variant(Prop::bind(move || match props.variant.get() { InOutPointsVariant::Rows => DescriptionListVariant::Rows, InOutPointsVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button_group().label(copy::IO_ACTIONS()).items(split(copy::IO_KEYS())).size(Size::Small).on_press(move |k: &u32| act(*k))
                )
        })
    })
}
