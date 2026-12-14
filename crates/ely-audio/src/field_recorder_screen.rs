//! 1347 FieldRecorderScreen: the screen of a handheld recorder: the file, format and time on a small LCD, the input levels, the battery, and a record lamp. (compose 39f40aa2)

use ely_nsh_base::{BatteryGaugeVariant, LcdReadoutVariant, LedIndicatorVariant, PeakMeterVariant, Size, StackVariant, battery_gauge, lcd_readout, led_indicator, peak_meter, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FieldRecorderScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FieldRecorderScreenProps {
    /// The screen lines, two to a page.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The left and right levels in dBFS, -60 to 0.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// The charge, 0 to 1.
    #[prop(default)]
    pub battery: Prop<f32>,
    /// Recording now.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// Backlit or reflective screen.
    #[prop(default)]
    pub variant: Prop<FieldRecorderScreenVariant>,
}

/// The looks of [`FieldRecorderScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FieldRecorderScreenVariant {
    /// A backlit screen.
    #[default]
    Backlit,
    /// A reflective screen.
    Reflective,
}

/// What a [`FieldRecorderScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FieldRecorderScreenEvent {
    /// Another page was shown.
    #[args(page)]
    Page(u32),
}

/// the screen of a handheld recorder: the file, format and time on a small LCD, the input levels, the battery, and a record lamp.
#[component]
pub fn FieldRecorderScreen(props: FieldRecorderScreenProps, cx: Scope<FieldRecorderScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::FR_REC()).lit(props.playing).on(copy::FR_REC_ON()).off(copy::FR_REC_OFF()).variant(LedIndicatorVariant::Accent).size(Size::Small)
                        )
                        .child(
                            battery_gauge().label(copy::FR_BATTERY()).value(props.battery).labels(split(copy::FR_BATTERY_WORDS())).variant(BatteryGaugeVariant::Cells).size(Size::Small)
                        )
                )
                .child(
                    lcd_readout().label(copy::FR_SCREEN()).lines(props.lines).labels(split(copy::FR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { FieldRecorderScreenVariant::Backlit => LcdReadoutVariant::Backlit, FieldRecorderScreenVariant::Reflective => LcdReadoutVariant::Reflective }))
                        .on_page(move |i: &u32| cx.emit(FieldRecorderScreenEvent::Page(*i)))
                )
                .child(
                    peak_meter().label(copy::FR_LEVELS()).channels(split(copy::FR_SIDES())).values(props.levels).labels(split(copy::FR_LEVEL_WORDS())).variant(PeakMeterVariant::Mono).size(Size::Small)
                )
        })
    })
}
