//! Combobox: a field that filters a list as it is typed into; MultiSelect is its several-values alias.

use nsh_base::{SelectItem, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::{touch_height, touch_target},
    form_field::named,
    glyph::{Glyph, paint},
    icon_button::icon_button,
    resolve,
    select::list_classes,
    text_field::metrics,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size},
    typography::label,
};
use crate::{alias, copy, headless::motion::QUICK_MS};

/// The look of a [`Combobox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ComboboxVariant {
    /// One value; a choice replaces it and closes the list.
    #[default]
    Default,
    /// Several values as tags before the field; a choice toggles one and the list stays open (MultiSelect).
    Multi,
}

/// The props of [`Combobox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The choices, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The chosen options; the app owns them and hears `onChange`.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Shown while the field is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The look and how many values it takes.
    #[prop(default)]
    pub variant: Prop<ComboboxVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No typing and no list; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Combobox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvent {
    /// The chosen options now.
    Change(Vec<SharedString>),
}

/// More chosen values than this read as a count instead of tags.
const TAGS_UP_TO: usize = 3;

/// `values` without `item`.
pub(crate) fn without(values: &[SharedString], item: &SharedString) -> Vec<SharedString> {
    values.iter().filter(|v| *v != item).cloned().collect()
}

/// A field in a hairline frame; the list opens under it on desktops and as a sheet on phones.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let multi = move || props.variant.get() == ComboboxVariant::Multi;
    let metric = move || metrics(props.size.get());
    let (popup, row) = list_classes(is_desktop());
    let tag = move |item: SharedString| {
        let name = item.clone();
        view()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .pl(px(8.0))
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .child(
                text(item.clone())
                    .font_family(FONT_MONO.family)
                    .text_size(px(12.0))
                    .text_color(move || theme().foreground),
            )
            .child(
                icon_button()
                    .glyph(Glyph::Close)
                    .label(SharedString::from(
                        copy::REMOVE_ITEM.replace("{item}", &name),
                    ))
                    .size(Size::Small)
                    .disabled(props.disabled)
                    .on_press(move || {
                        cx.emit(ComboboxEvent::Change(without(
                            &props.value.get_untracked(),
                            &item,
                        )))
                    }),
            )
    };
    let tags = move || {
        let values = props.value.get();
        let row = view().flex_row().flex_wrap().items_center().gap(px(4.0));
        if values.len() > TAGS_UP_TO {
            return row.child(
                text(copy::SELECTED_COUNT.replace("{n}", &values.len().to_string()))
                    .font_family(FONT_MONO.family)
                    .text_size(px(12.0))
                    .text_color(move || theme().foreground),
            );
        }
        values
            .into_iter()
            .fold(row, |row, item| row.child(tag(item)))
    };
    let chevron = touch_target(
        view().px(px(8.0)).items_center().child(
            canvas(move || {
                paint(
                    Glyph::ChevronDown,
                    metric().2,
                    resolve(theme().muted_foreground),
                )
            })
            .size(move || px(metric().2)),
        ),
    );
    let combobox = nsh_base::combobox()
        .items(move || {
            props
                .options
                .get()
                .iter()
                .map(|o| SelectItem::new(o.clone(), o.clone()))
                .collect::<Vec<_>>()
        })
        .multiple(multi)
        .value(move || Some(props.value.get()))
        .placeholder(move || Some(props.placeholder.get()))
        .disabled(props.disabled)
        .accessibility_label(move || Some(spoken()))
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(popup)))
        .item_class(Some(SharedString::from(row)))
        .input_class(Some(SharedString::from(if is_desktop() {
            "flex-1 min-w-0 font-light text-foreground placeholder:text-muted-foreground"
        } else {
            "flex-1 min-w-0 min-h-11 font-light text-foreground placeholder:text-muted-foreground"
        })))
        .prefix(when(move || multi() && !props.value.get().is_empty(), tags))
        .trigger_button(chevron)
        .empty(
            view().h(px(36.0)).px(px(12.0)).justify_center().child(
                text(copy::NO_MATCH)
                    .text_size(px(12.0))
                    .text_color(move || theme().muted_foreground),
            ),
        )
        .on_change(move |value: &Vec<SharedString>| cx.emit(ComboboxEvent::Change(value.clone())))
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .min_h(move || px(touch_height(metric().0)))
        .pl(move || px(metric().1))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus_within(|s| s.border_color(move || theme().ring));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(label(props.label))
        .child(combobox)
}

alias!(
    Combobox,
    ComboboxVariant::Multi,
    #[doc = "Several choices from a list: chosen ones show as tags, each with a remove button."]
    MultiSelect
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_a_tag_keeps_the_others_in_order() {
        let v: Vec<SharedString> = ["Reverb", "Delay", "Chorus"].map(SharedString::from).into();
        let left = without(&v, &SharedString::from("Delay"));
        assert_eq!(left, ["Reverb", "Chorus"].map(SharedString::from));
    }
}
