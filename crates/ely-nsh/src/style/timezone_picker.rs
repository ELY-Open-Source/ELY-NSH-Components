//! TimezonePicker: the IANA time zones in a searchable list under a trigger, each with its current UTC offset, ordered by offset.

use chrono::{Offset, TimeZone};
use chrono_tz::{TZ_VARIANTS, Tz};
use nsh_base::{PopoverEvent, theme};
use nsh_core::{element::is_desktop, prelude::*, time::unix_ms};

use super::{
    select::trigger,
    tokens::{FONT_SANS, SPACE_SMALL, Size, WEIGHT_BODY},
    typography::{body, label},
};
use crate::copy;

/// The props of [`TimezonePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimezonePickerProps {
    /// The name above it, uppercased; empty for the built-in one.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The zone's IANA name (`"Europe/Berlin"`), empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// It does not open; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`TimezonePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimezonePickerEvent {
    /// Another zone was chosen: its IANA name.
    Change(SharedString),
}

/// The regions whose zones are listed; the rest of the database are links and legacy names.
const REGIONS: [&str; 9] = [
    "Africa/",
    "America/",
    "Antarctica/",
    "Asia/",
    "Atlantic/",
    "Australia/",
    "Europe/",
    "Indian/",
    "Pacific/",
];

/// `+05:30` from seconds east of UTC.
pub(crate) fn offset_text(east: i32) -> String {
    let sign = if east < 0 { '-' } else { '+' };
    let m = east.unsigned_abs() / 60;
    format!("UTC{sign}{:02}:{:02}", m / 60, m % 60)
}

/// Each listed zone at the instant `ms`: its text (`UTC+01:00 Europe/Berlin`) and name, ordered by offset then name.
pub(crate) fn zones(ms: f64) -> Vec<(SharedString, SharedString)> {
    let utc = chrono::DateTime::from_timestamp_millis(ms as i64)
        .unwrap_or_default()
        .naive_utc();
    let mut list: Vec<(i32, &str)> = TZ_VARIANTS
        .iter()
        .filter(|tz| tz.name() == "UTC" || REGIONS.iter().any(|r| tz.name().starts_with(r)))
        .map(|tz: &Tz| {
            (
                tz.offset_from_utc_datetime(&utc).fix().local_minus_utc(),
                tz.name(),
            )
        })
        .collect();
    list.sort();
    list.into_iter()
        .map(|(east, name)| (format!("{} {name}", offset_text(east)).into(), name.into()))
        .collect()
}

/// The popup's classes: a 160 ms fade on every platform (NSH's touch sheet takes 280 ms); 4pt padding on touch screens.
fn popup_class(desktop: bool) -> &'static str {
    if desktop {
        "p-4 w-[360px] border border-border bg-popover rounded-lg transition-opacity duration-160"
    } else {
        "p-1 w-[312px] border border-border bg-popover rounded-lg transition-opacity duration-160"
    }
}

/// A trigger with the zone; pressing it opens a search over the zones: typing filters, Up and Down move, Return picks, Escape closes.
#[component]
pub fn TimezonePicker(
    props: TimezonePickerProps,
    cx: Scope<TimezonePickerEvent>,
) -> impl IntoElement {
    let list = computed(move || zones(unix_ms()));
    let text_of =
        move |name: &str| list.with(|l| l.iter().find(|(_, n)| n == name).map(|(t, _)| t.clone()));
    effect(move || {
        let value = props.value.get();
        if !value.is_empty() && text_of(&value).is_none() {
            log::error!(target: "ely_nsh::timezone_picker", "{value:?} is not a listed IANA zone; nothing shows as chosen");
        }
    });
    let name = move || {
        let own = props.label.get();
        if own.is_empty() {
            SharedString::from(copy::TIMEZONE_LABEL)
        } else {
            own
        }
    };
    let chosen = move || text_of(&props.value.get());
    let open = signal(false);
    let face = trigger(
        move || chosen().unwrap_or_else(|| SharedString::from(copy::NONE)),
        move || chosen().is_none(),
        || false,
        || true,
        props.size,
        props.disabled,
    )
    .accessibility_label(move || {
        Some(match chosen() {
            Some(zone) => format!("{}, {zone}", name()).into(),
            None => name(),
        })
    });
    let search = nsh_base::command()
        .items(move || {
            list.with(|l| {
                l.iter()
                    .map(|(t, n)| nsh_base::CommandItem::new(n.clone(), t.clone()))
                    .collect::<Vec<_>>()
            })
        })
        .placeholder(Some(SharedString::from(copy::SEARCH_OPTIONS)))
        .auto_focus(true)
        .accessibility_label(move || Some(name()))
        .search_bar_class(Some(SharedString::from("flex-row items-center border-b border-border pb-3")))
        .search_class(Some(SharedString::from("flex-1 text-foreground")))
        .search_style(|s| s.font_family(FONT_SANS.family).text_size(px(14.0)).min_h(px(44.0)))
        .list_class(Some(SharedString::from("max-h-[320px] pt-3")))
        .item_class(Some(SharedString::from(
            "h-11 px-3 rounded-sm justify-center font-mono text-sm text-foreground focus:bg-muted hover:bg-muted",
        )))
        .separator(false)
        .empty(
            body(SharedString::from(copy::NO_MATCH))
                .px(px(12.0))
                .py(px(12.0))
                .font_weight(WEIGHT_BODY)
                .text_color(move || theme().foreground),
        )
        .on_select(move |zone: &SharedString| {
            cx.emit(TimezonePickerEvent::Change(zone.clone()));
            open.set(false);
        })
        .on_cancel(move || open.set(false));
    let popover = nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &PopoverEvent| {
            if let PopoverEvent::OpenChange(now, _) = event {
                open.set(*now);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_class(move || Some(SharedString::from(popup_class(is_desktop()))))
        .popup_starting_class(Some(SharedString::from("opacity-0")))
        .popup_ending_class(Some(SharedString::from("opacity-0")))
        .trigger(face)
        .child(search);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(label(name))
        .child(popover)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_read_their_offset_and_go_east_from_the_west() {
        assert_eq!(offset_text(19_800), "UTC+05:30");
        assert_eq!(offset_text(-12_600), "UTC-03:30");
        assert_eq!(offset_text(0), "UTC+00:00");
        let winter = 1_765_000_000_000.0;
        let list = zones(winter);
        assert!(list.len() > 300);
        assert!(
            list.iter()
                .any(|(t, n)| n == "Asia/Kolkata" && t == "UTC+05:30 Asia/Kolkata")
        );
        assert!(list.iter().any(|(_, n)| n == "UTC"));
        assert!(
            list.iter()
                .all(|(_, n)| !n.starts_with("US/") && !n.starts_with("Etc/"))
        );
        let first = list.first().unwrap().0.clone();
        assert!(first.starts_with("UTC-"));
    }
}
