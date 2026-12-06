//! TimePicker: NSH's segmented time field in a hairline frame; monospace hours, minutes and seconds, arrows and digits set each part.

use nsh_base::{HourCycle, TimeOfDay, TimePrecision, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::field_height,
    form_field::named,
    text_field::metrics,
    tokens::{LINE, RADIUS, SPACE_SMALL, Size},
    typography::label,
};
use crate::headless::motion::QUICK_MS;

/// The props of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The time (`"09:30"`, `"09:30:15"`), or none; the app owns it and hears `onChange`.
    pub value: Prop<Option<TimeOfDay>>,
    /// Minutes, or seconds too.
    #[prop(default)]
    pub precision: Prop<TimePrecision>,
    /// 24 hours, or 12 with AM and PM.
    #[prop(default)]
    pub hour_cycle: Prop<HourCycle>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No focus and no editing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    /// The user changed a part of the time.
    Change(TimeOfDay),
}

/// The classes of a segment: monospace, the one with the keyboard in the accent; off desktop each is a 44pt square to press.
pub(crate) fn segment_class(size: Size, desktop: bool) -> String {
    let text = match size {
        Size::Small => "text-xs",
        Size::Default => "text-sm",
        Size::Large => "text-base",
    };
    let hit = if desktop {
        "px-1"
    } else {
        "h-11 min-w-11 px-1 items-center justify-center"
    };
    format!(
        "{hit} rounded-sm font-mono {text} text-foreground transition-colors duration-120 focus:bg-primary focus:text-primary-foreground disabled:opacity-40"
    )
}

/// The framed field, shared with DateTimePicker; its content box is the touch target off desktop.
pub(crate) fn field(
    value: impl Fn() -> Option<TimeOfDay> + 'static,
    precision: impl Fn() -> TimePrecision + 'static,
    hour_cycle: Prop<HourCycle>,
    size: Prop<Size>,
    disabled: Prop<bool>,
    spoken: impl Fn() -> SharedString + 'static,
) -> nsh_base::TimeFieldElement {
    let metric = move || metrics(size.get());
    nsh_base::time_field()
        .value(value)
        .precision(precision)
        .hour_cycle(hour_cycle)
        .disabled(disabled)
        .accessibility_label(move || Some(spoken()))
        .segment_class(move || Some(SharedString::from(segment_class(size.get(), is_desktop()))))
        .separator_class(Some(SharedString::from("font-mono text-muted-foreground")))
        .flex_row()
        .items_center()
        .self_start()
        .h(move || px(field_height(metric().0)))
        .px(move || px(metric().1))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus_within(|s| s.border_color(move || theme().ring))
}

/// A time in parts: Tab reaches the field, Left and Right move between parts, Up and Down or digits set one.
#[component]
pub fn TimePicker(props: TimePickerProps, cx: Scope<TimePickerEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let field = field(
        move || props.value.get(),
        move || props.precision.get(),
        props.hour_cycle,
        props.size,
        props.disabled,
        spoken,
    )
    .on_change(move |t: &TimeOfDay| cx.emit(TimePickerEvent::Change(*t)));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(field)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_are_monospace_and_take_the_accent_with_the_keyboard() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let class = segment_class(size, true);
            assert!(class.contains("font-mono") && class.contains("focus:bg-primary"));
            assert!(segment_class(size, false).contains("h-11 min-w-11"));
        }
    }
}
