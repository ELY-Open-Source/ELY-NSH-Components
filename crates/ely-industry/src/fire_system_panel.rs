//! 2277 FireSystemPanel: the fire alarm panel: the latest events on its display, each zone lit when in fire, and the panel keys to silence, reset or evacuate. (compose 0b56c0d9)

use ely_nsh_base::{LcdReadoutVariant, LedIndicatorVariant, Size, StackVariant, button_group, lcd_readout, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FireSystemPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FireSystemPanelProps {
    /// Each detection zone.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// The zones in fire.
    #[prop(default)]
    pub fire: Prop<Vec<u32>>,
    /// The latest events, two lines.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Backlit or reflective display.
    #[prop(default)]
    pub variant: Prop<FireSystemPanelVariant>,
}

/// The looks of [`FireSystemPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FireSystemPanelVariant {
    /// A backlit display.
    #[default]
    Backlit,
    /// A reflective display.
    Reflective,
}

/// What a [`FireSystemPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FireSystemPanelEvent {
    /// 0 silence, 1 reset, 2 evacuate.
    #[args(key)]
    Key(u32),
}

/// the fire alarm panel: the latest events on its display, each zone lit when in fire, and the panel keys to silence, reset or evacuate.
#[component]
pub fn FireSystemPanel(props: FireSystemPanelProps, cx: Scope<FireSystemPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    lcd_readout().label(copy::FS_DISPLAY()).lines(props.events).labels(split(copy::FS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { FireSystemPanelVariant::Backlit => LcdReadoutVariant::Backlit, FireSystemPanelVariant::Reflective => LcdReadoutVariant::Reflective }))
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Grid).columns(4).children(props.zones.get().into_iter().enumerate().map(move |(i, z)|
                        led_indicator().label(z).lit(props.fire.with(|f| f.contains(&(i as u32)))).on(copy::FS_FIRE()).off(copy::FS_NORMAL()).variant(LedIndicatorVariant::Accent).size(Size::Small).into_element()).collect::<Vec<_>>()))
                )
                .child(
                    button_group().label(copy::FS_KEYS()).items(split(copy::FS_KEY_NAMES())).on_press(move |i: &u32| cx.emit(FireSystemPanelEvent::Key(*i)))
                )
        })
    })
}
