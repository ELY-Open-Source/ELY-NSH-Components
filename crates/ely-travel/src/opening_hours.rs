//! 1812 OpeningHours: when a place is open: a lamp for open now, each day's hours on leader rules, and today's hours named under them. (compose cd2e5442)

use ely_nsh_base::{CaptionVariant, DescriptionListVariant, LedIndicatorVariant, StackVariant, caption, description_list, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OpeningHours`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OpeningHoursProps {
    /// Each day's hours, Monday first.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Today, 0 Monday to 6 Sunday.
    #[prop(default)]
    pub today: Prop<u32>,
    /// It is open now.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<OpeningHoursVariant>,
}

/// The looks of [`OpeningHours`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OpeningHoursVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// when a place is open: a lamp for open now, each day's hours on leader rules, and today's hours named under them.
#[component]
pub fn OpeningHours(props: OpeningHoursProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::OH_NOW()).lit(props.open).on(copy::OH_OPEN()).off(copy::OH_CLOSED()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    description_list().title(copy::OH_TITLE()).terms(split(copy::OH_DAYS())).details(props.hours)
                        .variant(Prop::bind(move || match props.variant.get() { OpeningHoursVariant::Rows => DescriptionListVariant::Rows, OpeningHoursVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    caption().text(Prop::bind(move || { let d = props.today.get().min(6) as usize; SharedString::from(copy::OH_TODAY().replace("{day}", &ely_nsh_base::copy::part(copy::OH_DAYS(), d)).replace("{hours}", &props.hours.with(|h| h.get(d).cloned().unwrap_or_default()))) })).variant(CaptionVariant::Note)
                )
        })
    })
}
