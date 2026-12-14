//! 1571 WeatherOutdoor: the weather outside: the temperature on a segment display, the sky, and the humidity, wind and rain. (compose 7fde77d6)

use ely_nsh_base::{DescriptionListVariant, SegmentDisplayVariant, StackVariant, TextVariant, description_list, segment_display, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WeatherOutdoor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WeatherOutdoorProps {
    /// The temperature, as shown.
    #[prop(default)]
    pub temperature: Prop<SharedString>,
    /// The sky.
    #[prop(default)]
    pub sky: Prop<SharedString>,
    /// The humidity, wind and rain, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<WeatherOutdoorVariant>,
}

/// The looks of [`WeatherOutdoor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WeatherOutdoorVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// the weather outside: the temperature on a segment display, the sky, and the humidity, wind and rain.
#[component]
pub fn WeatherOutdoor(props: WeatherOutdoorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::WO_TEMP()).value(props.temperature).unit(copy::WO_UNIT()).places(4)
                                .variant(Prop::bind(move || match props.variant.get() { WeatherOutdoorVariant::Led => SegmentDisplayVariant::Led, WeatherOutdoorVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            text().text(props.sky).variant(TextVariant::Body)
                        )
                )
                .child(
                    description_list().title(copy::WO_TITLE()).terms(split(copy::WO_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
