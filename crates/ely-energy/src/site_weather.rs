//! 2335 SiteWeather: weather at the site: temperature, wind, gusts, humidity and irradiance now, a lamp while wind passes the cut-out speed, and wind through the day. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, LedIndicatorVariant, Size, SparklineVariant, StackVariant, description_list, led_indicator, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SiteWeather`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SiteWeatherProps {
    /// Temperature, wind, gusts, humidity and irradiance now.
    #[prop(default)]
    pub now: Prop<Vec<SharedString>>,
    /// The gust speed now, m/s.
    #[prop(default)]
    pub gust: Prop<f64>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Wind speed each hour.
    #[prop(default)]
    pub wind: Prop<Vec<f64>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<SiteWeatherVariant>,
}

/// The looks of [`SiteWeather`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SiteWeatherVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// weather at the site: temperature, wind, gusts, humidity and irradiance now, a lamp while wind passes the cut-out speed, and wind through the day.
#[component]
pub fn SiteWeather(props: SiteWeatherProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::WX_NOW()).terms(split(copy::WX_TERMS())).details(props.now)
                        .variant(Prop::bind(move || match props.variant.get() { SiteWeatherVariant::Rows => DescriptionListVariant::Rows, SiteWeatherVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    led_indicator().label(copy::WX_CUTOUT()).lit(Prop::bind(move || props.gust.get() >= 25.0)).on(copy::WX_ABOVE()).off(copy::WX_BELOW()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    sparkline().label(copy::WX_WIND()).values(props.wind).unit(copy::WX_MS()).variant(SparklineVariant::Line).size(Size::Large)
                )
        })
    })
}
