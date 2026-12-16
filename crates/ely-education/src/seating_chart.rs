//! 0957 SeatingChart: the room from above: the front marked, every desk in rows with the student sitting there or empty, the chosen desk lit, and a key to clear it. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, DividerVariant, Size, StackVariant, button, divider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatingChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatingChartProps {
    /// Who sits at each desk, row by row; empty for a free desk.
    #[prop(default)]
    pub seats: Prop<Vec<SharedString>>,
    /// Desks per row.
    #[prop(default)]
    pub columns: Prop<u16>,
    /// Outline or ink desks.
    #[prop(default)]
    pub variant: Prop<SeatingChartVariant>,
}

/// The looks of [`SeatingChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatingChartVariant {
    /// Outlined desks.
    #[default]
    Outline,
    /// Ink desks.
    Ink,
}

/// What a [`SeatingChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatingChartEvent {
    /// A desk was chosen.
    #[args(desk)]
    Select(u32),
    /// A desk was cleared.
    #[args(desk)]
    Clear(u32),
}

/// the room from above: the front marked, every desk in rows with the student sitting there or empty, the chosen desk lit, and a key to clear it.
#[component]
pub fn SeatingChart(props: SeatingChartProps, cx: Scope<SeatingChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(None::<u32>);
            let desks = dynamic(move || {
                let at = picked.get();
                let ink = props.variant.get() == SeatingChartVariant::Ink;
                stack().variant(StackVariant::Grid).columns(props.columns)
                    .children(props.seats.get().into_iter().enumerate().map(move |(i, s)| {
                        let name = if s.is_empty() { SharedString::from(copy::SE_FREE()) } else { s };
                        button().label(name).size(Size::Small)
                            .variant(if at == Some(i as u32) { ButtonVariant::Primary } else if ink { ButtonVariant::Accent } else { ButtonVariant::Outline })
                            .on_press(move || { picked.set(Some(i as u32)); cx.emit(SeatingChartEvent::Select(i as u32)) })
                    }))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    divider().label(copy::SE_FRONT()).variant(DividerVariant::Heavy)
                )
                .child(
                    desks
                )
                .child(
                    button().label(copy::SE_CLEAR()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || picked.get().is_none()))
                        .on_press(move || { if let Some(i) = picked.get() { cx.emit(SeatingChartEvent::Clear(i)) } })
                )
        })
    })
}
