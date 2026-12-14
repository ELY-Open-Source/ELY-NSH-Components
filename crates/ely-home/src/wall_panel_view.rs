//! 1537 WallPanelView: the wall tablet by the door: the clock, the home's readings, and the scene keys. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, ClockDisplayVariant, KpiStripVariant, StackVariant, button_group, clock_display, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WallPanelView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WallPanelViewProps {
    /// The time as seconds after midnight.
    #[prop(default)]
    pub time: Prop<u32>,
    /// The inside temperature, outside temperature, humidity and alarm, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The scenes.
    #[prop(default)]
    pub scenes: Prop<Vec<SharedString>>,
    /// LED or LCD clock.
    #[prop(default)]
    pub variant: Prop<WallPanelViewVariant>,
}

/// The looks of [`WallPanelView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WallPanelViewVariant {
    /// An LED clock.
    #[default]
    Led,
    /// An LCD clock.
    Lcd,
}

/// What a [`WallPanelView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WallPanelViewEvent {
    /// A scene was run.
    #[args(index)]
    Scene(u32),
}

/// the wall tablet by the door: the clock, the home's readings, and the scene keys.
#[component]
pub fn WallPanelView(props: WallPanelViewProps, cx: Scope<WallPanelViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    clock_display().label(copy::WP_CLOCK()).value(props.time).modes(split(copy::WP_MODES())).labels(split(copy::WP_CLOCK_WORDS())).connected(true)
                        .variant(Prop::bind(move || match props.variant.get() { WallPanelViewVariant::Led => ClockDisplayVariant::Led, WallPanelViewVariant::Lcd => ClockDisplayVariant::Lcd }))
                )
                .child(
                    kpi_strip().label(copy::WP_READINGS()).items(split(copy::WP_ITEMS())).values(props.values).variant(KpiStripVariant::Ink)
                )
                .child(
                    button_group().label(copy::WP_SCENES()).items(props.scenes).variant(ButtonGroupVariant::Primary).on_press(move |i: &u32| cx.emit(WallPanelViewEvent::Scene(*i)))
                )
        })
    })
}
