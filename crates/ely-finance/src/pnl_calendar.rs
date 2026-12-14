//! 0402 PnlCalendar: daily P&L on a month grid shaded by gain and loss, the month stepped with the arrows and its total on a readout. (compose b5d59089)

use ely_nsh_base::{HeatmapVariant, IconButtonVariant, IconGlyph, PanelVariant, Size, StackVariant, heatmap, icon_button, mono_readout, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PnlCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PnlCalendarProps {
    /// Month names, as the caller writes them.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Per month, P&L per trading day, weeks of five.
    #[prop(default)]
    pub days: Prop<Vec<Vec<f64>>>,
    /// Per month, its total.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// The month shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<PnlCalendarVariant>,
}

/// The looks of [`PnlCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PnlCalendarVariant {
    /// Shaded cells.
    #[default]
    Cells,
    /// Sized dots.
    Dots,
}

/// What a [`PnlCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PnlCalendarEvent {
    /// Another month was shown.
    #[args(index)]
    Month(u32),
}

/// daily P&L on a month grid shaded by gain and loss, the month stepped with the arrows and its total on a readout.
#[component]
pub fn PnlCalendar(props: PnlCalendarProps, cx: Scope<PnlCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let month = signal(0u32);
            effect(move || month.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let weeks = move || props.days.with(|d| d.get(month.get() as usize).map(|m| m.chunks(5).map(<[f64]>::to_vec).collect::<Vec<_>>()).unwrap_or_default());
            let go = move |by: i32| { let n = props.months.with(Vec::len) as i32; if n > 0 { let m = (month.get() as i32 + by).rem_euclid(n) as u32; month.set(m); cx.emit(PnlCalendarEvent::Month(m)); } };
            panel().title(Prop::bind(move || props.months.with(|m| m.get(month.get() as usize).cloned().unwrap_or_default()))).meta(copy::PC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon_button().glyph(IconGlyph::Previous).label(copy::PC_PREVIOUS()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || go(-1))
                        )
                        .child(
                            mono_readout().label(copy::PC_TOTAL()).value(Prop::bind(move || props.totals.with(|t| t.get(month.get() as usize).cloned().unwrap_or_default()))).size(Size::Small)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Next).label(copy::PC_NEXT()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || go(1))
                        )
                )
                .child(
                    heatmap().label(copy::PC_TITLE()).columns(split(copy::PC_WEEKDAYS())).values(Prop::bind(weeks)).legend(split(copy::PC_LEGEND()))
                        .rows(Prop::bind(move || (1..=weeks().len()).map(|w| SharedString::from(copy::PC_WEEK().replace("{n}", &w.to_string()))).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { PnlCalendarVariant::Cells => HeatmapVariant::Cells, PnlCalendarVariant::Dots => HeatmapVariant::Dots }))
                )
        })
    })
}
