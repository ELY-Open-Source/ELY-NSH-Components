//! ColorSwatchPicker: one color from a grid of square swatches; IconPicker is its glyph alias.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    glyph::{Glyph, paint},
    resolve,
    tokens::{LINE, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{alias, copy, headless::motion::QUICK_MS};

/// The look of a [`ColorSwatchPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ColorSwatchPickerVariant {
    /// Each option a `#rrggbb` color, drawn as a filled square.
    #[default]
    Default,
    /// Each option a glyph's name (`Play`, `Search`), drawn as that glyph (IconPicker).
    Icon,
}

/// The props of [`ColorSwatchPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSwatchPickerProps {
    /// The name above it, uppercased; also what screen readers call the set.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The cells, in order: `#rrggbb` colors, or glyph names with the icon look.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// What screen readers call each color, in the options' order; glyphs name themselves.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chosen option, empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<ColorSwatchPickerVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`ColorSwatchPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorSwatchPickerEvent {
    /// Another cell was chosen; empty for None.
    Change(SharedString),
}

/// The glyph called `name`, as the glyph enum spells it.
pub(crate) fn glyph_named(name: &str) -> Option<Glyph> {
    Glyph::ALL.into_iter().find(|g| format!("{g:?}") == name)
}

/// The cell's side per step.
fn side(size: Size) -> f32 {
    match size {
        Size::Small => 24.0,
        Size::Default => 32.0,
        Size::Large => 40.0,
    }
}

/// One keyboard stop; the arrows move and choose (NSH's radio group). A None cell comes first.
#[component]
pub fn ColorSwatchPicker(
    props: ColorSwatchPickerProps,
    cx: Scope<ColorSwatchPickerEvent>,
) -> impl IntoElement {
    let spoken = named(props.label);
    let icons = props.variant.get_untracked() == ColorSwatchPickerVariant::Icon;
    let cell = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let chosen = move || props.value.get() == item.get();
        let name = move || {
            let option = item.get();
            if option.is_empty() {
                return SharedString::from(copy::NONE);
            }
            if icons {
                return glyph_named(&option).map_or(option.clone(), |g| g.name().into());
            }
            props
                .names
                .get()
                .get(index.get() - 1)
                .cloned()
                .unwrap_or(option)
        };
        let ink = canvas(move || {
            let s = side(props.size.get()) - 8.0;
            let option = item.get();
            let t = theme();
            if option.is_empty() {
                return Painter::new()
                    .line_width(LINE)
                    .stroke_color(resolve(t.muted_foreground))
                    .begin_path()
                    .move_to(2.0, s - 2.0)
                    .line_to(s - 2.0, 2.0)
                    .stroke();
            }
            if icons {
                return match glyph_named(&option) {
                    Some(g) => paint(g, s, resolve(t.foreground)),
                    None => {
                        log::error!(target: "ely_nsh::picker", "no glyph is named {option}");
                        Painter::new()
                    }
                };
            }
            match Hsla::parse_hex(&option) {
                Ok(color) => Painter::new().fill_color(color).fill_rect(0.0, 0.0, s, s),
                Err(e) => {
                    log::error!(target: "ely_nsh::picker", "swatch {option} is no color: {e:?}");
                    Painter::new()
                }
            }
        })
        .size(move || px(side(props.size.get()) - 8.0));
        let face = nsh_base::radio()
            .checked(chosen)
            .disabled(props.disabled)
            .accessibility_label(move || Some(name()))
            .on_change(move |_: &bool| {
                cx.emit(ColorSwatchPickerEvent::Change(item.get_untracked()))
            })
            .size(move || px(side(props.size.get())))
            .items_center()
            .justify_center()
            .rounded(px(4.0))
            .border(LINE)
            .border_color(move || {
                if chosen() {
                    theme().foreground
                } else {
                    theme().border
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.border_color(move || theme().muted_foreground))
            .focus(focus_ring)
            .child(ink);
        touch_target(face)
    };
    let cells = move || {
        let mut all = vec![SharedString::default()];
        all.extend(props.options.get());
        all
    };
    let grid = nsh_base::radio_group()
        .flex_row()
        .flex_wrap()
        .gap(px(4.0))
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(each(cells, |o| o.clone(), cell));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(label(props.label))
        .child(grid)
}

alias!(
    ColorSwatchPicker,
    ColorSwatchPickerVariant::Icon,
    #[doc = "One glyph from a grid of the library's glyphs, by name."]
    IconPicker
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_are_found_by_their_enum_name() {
        assert_eq!(glyph_named("EyeOff"), Some(Glyph::EyeOff));
        assert_eq!(glyph_named("eye-off"), None);
    }
}
