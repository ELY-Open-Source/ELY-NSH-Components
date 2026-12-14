//! 0698 StorefrontThemeEditor: dressing the storefront: the accent colour, the type and the layout picked on one side, a sample card taking them on the other, published with a key. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CardVariant, ColorPickerVariant, StackVariant, button, card, color_picker, dropdown_menu, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StorefrontThemeEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StorefrontThemeEditorProps {
    /// The accent colour, any CSS form.
    #[prop(default)]
    pub color: Prop<SharedString>,
    /// The typefaces on offer.
    #[prop(default)]
    pub fonts: Prop<Vec<SharedString>>,
    /// A panel or compact colour picker.
    #[prop(default)]
    pub variant: Prop<StorefrontThemeEditorVariant>,
}

/// The looks of [`StorefrontThemeEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StorefrontThemeEditorVariant {
    /// A full picker.
    #[default]
    Panel,
    /// A compact picker.
    Compact,
}

/// What a [`StorefrontThemeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StorefrontThemeEditorEvent {
    /// The theme was published: colour, typeface, layout.
    #[args(theme)]
    Publish(Vec<String>),
}

/// dressing the storefront: the accent colour, the type and the layout picked on one side, a sample card taking them on the other, published with a key.
#[component]
pub fn StorefrontThemeEditor(props: StorefrontThemeEditorProps, cx: Scope<StorefrontThemeEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let color = signal(String::new());
            effect(move || color.set(props.color.get().to_string()));
            let font = signal(0u32);
            let layout = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = move |v: Vec<SharedString>, i: u32| v.get(i as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Fold)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            color_picker().label(copy::TE_COLOR()).value(props.color).labels(split(copy::TE_COLOR_WORDS())).on_change(move |c: &String| color.set(c.clone()))
                                .variant(Prop::bind(move || match props.variant.get() { StorefrontThemeEditorVariant::Panel => ColorPickerVariant::Panel, StorefrontThemeEditorVariant::Compact => ColorPickerVariant::Compact }))
                        )
                        .child(
                            dropdown_menu().label(copy::TE_FONT()).trigger(copy::TE_FONT_TRIGGER()).items(props.fonts).value(Prop::bind(move || font.get())).checked(copy::TE_CHECKED()).on_change(move |i: &u32| font.set(*i))
                        )
                        .child(
                            segmented_control().label(copy::TE_LAYOUT()).items(split(copy::TE_LAYOUTS())).value(Prop::bind(move || layout.get())).on_change(move |i: &u32| layout.set(*i))
                        )
                        .child(
                            button().label(copy::TE_PUBLISH()).variant(ButtonVariant::Primary)
                                .on_press(move || cx.emit(StorefrontThemeEditorEvent::Publish(vec![color.get(), nth(props.fonts.get(), font.get()).to_string(), nth(split(copy::TE_LAYOUTS()), layout.get()).to_string()])))
                        )
                )
                .child(
                    card().title(copy::TE_PREVIEW()).variant(CardVariant::Rail)
                        .body(Prop::bind(move || SharedString::from(copy::TE_SAMPLE().replace("{color}", &color.get()).replace("{font}", &nth(props.fonts.get(), font.get())).replace("{layout}", &nth(split(copy::TE_LAYOUTS()), layout.get())))))
                )
        })
    })
}
