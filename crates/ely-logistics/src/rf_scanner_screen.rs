//! 0739 RfScannerScreen: a handheld scanner's screen: signal and battery up top, the prompt on a lit two-line display, a field the code is scanned into and the function keys below. (compose ad5a89da)

use ely_nsh_base::{LcdReadoutVariant, PanelVariant, Size, StackVariant, battery_gauge, button_group, lcd_readout, panel, signal_bars, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RfScannerScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RfScannerScreenProps {
    /// The prompt, two lines to a page.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Signal bars lit, of four.
    #[prop(default)]
    pub signal: Prop<u32>,
    /// The battery, 0 to 1.
    #[prop(default)]
    pub battery: Prop<f32>,
    /// The battery is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// A backlit or reflective display.
    #[prop(default)]
    pub variant: Prop<RfScannerScreenVariant>,
}

/// The looks of [`RfScannerScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RfScannerScreenVariant {
    /// A backlit display.
    #[default]
    Backlit,
    /// A reflective display.
    Reflective,
}

/// What a [`RfScannerScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RfScannerScreenEvent {
    /// A code was scanned.
    #[args(code)]
    Scan(String),
    /// A function key was pressed.
    #[args(key)]
    Key(u32),
}

/// a handheld scanner's screen: signal and battery up top, the prompt on a lit two-line display, a field the code is scanned into and the function keys below.
#[component]
pub fn RfScannerScreen(props: RfScannerScreenProps, cx: Scope<RfScannerScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::RF_TITLE()).variant(PanelVariant::Ink)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::RF_SIGNAL()).value(props.signal).total(4).labels(split(copy::RF_SIGNAL_WORDS())).size(Size::Small)
                        )
                        .child(
                            battery_gauge().label(copy::RF_BATTERY()).value(props.battery).charging(props.charging).labels(split(copy::RF_BATTERY_WORDS())).size(Size::Small)
                        )
                )
                .child(
                    lcd_readout().label(copy::RF_SCREEN()).lines(props.lines).labels(split(copy::RF_LIGHT()))
                        .variant(Prop::bind(move || match props.variant.get() { RfScannerScreenVariant::Backlit => LcdReadoutVariant::Backlit, RfScannerScreenVariant::Reflective => LcdReadoutVariant::Reflective }))
                )
                .child(
                    text_field().label(copy::RF_SCAN()).placeholder(copy::RF_SCAN_HINT()).on_submit(move |v: &String| cx.emit(RfScannerScreenEvent::Scan(v.clone())))
                )
                .child(
                    button_group().label(copy::RF_KEYS()).items(split(copy::RF_KEY_NAMES())).size(Size::Small).on_press(move |i: &u32| cx.emit(RfScannerScreenEvent::Key(*i)))
                )
        })
    })
}
