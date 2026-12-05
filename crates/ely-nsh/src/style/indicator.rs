//! Indicator: an icon button with a count or a dot on its corner.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    glyph::Glyph,
    icon_button::icon_button,
    tokens::{FONT_MONO, Size},
};
use crate::{copy, headless::motion::QUICK_MS};

/// The look of an [`Indicator`]'s mark.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IndicatorVariant {
    /// The count in a small accent chip.
    #[default]
    Count,
    /// An accent dot, the count only for screen readers.
    Dot,
}

/// The props of [`Indicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IndicatorProps {
    /// The button's glyph.
    #[prop(default)]
    pub glyph: Prop<Glyph>,
    /// The button's name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// New items; none shows no mark.
    #[prop(default)]
    pub count: Prop<u32>,
    /// The largest count shown; above it reads `max+`.
    #[prop(default = 99)]
    pub max: Prop<u32>,
    /// The look of the mark.
    #[prop(default)]
    pub variant: Prop<IndicatorVariant>,
    /// Small, default or large button.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of an [`Indicator`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IndicatorEvent {
    /// The button was pressed.
    Press,
}

/// The count as the chip shows it.
fn shown(count: u32, max: u32) -> String {
    if count > max {
        format!("{max}+")
    } else {
        count.to_string()
    }
}

/// The button's name with the count, as screen readers hear it.
fn spoken(label: &str, count: u32) -> SharedString {
    if count == 0 {
        return SharedString::from(label.to_owned());
    }
    SharedString::from(format!(
        "{label}, {}",
        copy::INDICATOR_COUNT.replace("{n}", &count.to_string())
    ))
}

/// The mark sits on the button's top-right corner and fades in or out over 120 ms.
#[component]
pub fn Indicator(props: IndicatorProps, cx: Scope<IndicatorEvent>) -> impl IntoElement {
    let count = move || props.count.get();
    let dot = props.variant.get_untracked() == IndicatorVariant::Dot;
    let mark = view()
        .absolute()
        .top(px(-2.0))
        .right(px(-2.0))
        .items_center()
        .justify_center()
        .rounded(px(if dot { 4.0 } else { 8.0 }))
        .bg(move || theme().primary)
        .pointer_events(PointerEvents::None)
        .opacity(move || if count() == 0 { 0.0_f32 } else { 1.0 })
        .transition_opacity()
        .duration(QUICK_MS);
    let mark = if dot {
        mark.w(px(8.0)).h(px(8.0))
    } else {
        mark.min_w(px(16.0)).h(px(16.0)).px(px(4.0)).child(
            text(move || SharedString::from(shown(count(), props.max.get())))
                .font_family(FONT_MONO.family)
                .tabular_nums()
                .text_size(px(10.0))
                .text_color(move || theme().primary_foreground),
        )
    };
    view()
        .relative()
        .self_start()
        .child(
            icon_button()
                .glyph(props.glyph)
                .label(move || {
                    let name = match props.label.get() {
                        l if l.is_empty() => SharedString::from(props.glyph.get().name()),
                        l => l,
                    };
                    spoken(&name, count())
                })
                .size(props.size)
                .on_press(move || cx.emit(IndicatorEvent::Press)),
        )
        .child(mark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_above_the_largest_read_plus() {
        assert_eq!(shown(7, 99), "7");
        assert_eq!(shown(120, 99), "99+");
    }

    #[test]
    fn the_name_carries_the_count_only_when_there_is_one() {
        assert_eq!(spoken("Takes", 0), "Takes");
        assert!(spoken("Takes", 3).starts_with("Takes, "));
        assert!(spoken("Takes", 3).contains('3'));
    }
}
