//! 2401 FlowMeterPanel: a flow meter on its panel: the flow rate, the totalizer in a backlit window, a lamp while it is in calibration, and a power key. (compose df1b3680)

use ely_nsh_base::{DevicePanelVariant, LcdReadoutVariant, LedIndicatorVariant, SegmentDisplayVariant, device_panel, lcd_readout, led_indicator, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlowMeterPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlowMeterPanelProps {
    /// The serial number.
    #[prop(default)]
    pub serial: Prop<u32>,
    /// The flow rate.
    #[prop(default)]
    pub rate: Prop<SharedString>,
    /// The totalizer lines, up to 16 characters each.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// In calibration.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// Bone or ink.
    #[prop(default)]
    pub variant: Prop<FlowMeterPanelVariant>,
}

/// The looks of [`FlowMeterPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlowMeterPanelVariant {
    /// Bone.
    #[default]
    Bone,
    /// Ink.
    Ink,
}

/// What a [`FlowMeterPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlowMeterPanelEvent {
    /// The power key was pressed.
    #[args(on)]
    Power(bool),
}

/// a flow meter on its panel: the flow rate, the totalizer in a backlit window, a lamp while it is in calibration, and a power key.
#[component]
pub fn FlowMeterPanel(props: FlowMeterPanelProps, cx: Scope<FlowMeterPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            device_panel().label(copy::FM_LABEL()).value(props.serial).labels(split(copy::FM_LEGENDS()))
                .variant(Prop::bind(move || match props.variant.get() { FlowMeterPanelVariant::Bone => DevicePanelVariant::Bone, FlowMeterPanelVariant::Ink => DevicePanelVariant::Ink }))
                .on_power(move |b: &bool| cx.emit(FlowMeterPanelEvent::Power(*b)))
                .child(
                    segment_display().label(copy::FM_RATE()).value(props.rate).unit(copy::FM_UNIT()).places(7).variant(SegmentDisplayVariant::Led)
                )
                .child(
                    lcd_readout().label(copy::FM_TOTAL()).lines(props.totals).labels(split(copy::FM_BACKLIGHT())).variant(LcdReadoutVariant::Backlit)
                )
                .child(
                    led_indicator().label(copy::FM_CAL()).lit(props.lit).on(copy::FM_CAL_ON()).off(copy::FM_CAL_OFF()).variant(LedIndicatorVariant::Signal)
                )
        })
    })
}
