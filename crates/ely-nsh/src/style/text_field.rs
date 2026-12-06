//! TextField: one line of text under a small label; PasswordField, SearchField, EmailField, PhoneField, UrlField and InputAffix are its aliases.

use nsh_base::theme;
use nsh_core::{AutoFill, element::input, prelude::*};

use super::{
    adapt::field_height,
    form_field::named,
    glyph::{Glyph, paint},
    icon_button::icon_button,
    resolve,
    tokens::{FONT_MONO, FONT_SANS, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_VALUE},
    typography::label,
};
use crate::headless::motion::QUICK_MS;
use crate::{alias, copy};

/// The look of a [`TextField`], which also sets what it holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextFieldVariant {
    /// Plain text.
    #[default]
    Default,
    /// Hidden as typed, with a reveal button (PasswordField).
    Password,
    /// A search glyph before and a clear button after (SearchField).
    Search,
    /// An e-mail address: its keyboard and autofill (EmailField).
    Email,
    /// A phone number in monospace: the phone pad (PhoneField).
    Phone,
    /// A web address: its keyboard (UrlField).
    Url,
    /// Code or a formula in monospace: no corrections or capitals.
    Code,
}

/// The props of [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The look and what it holds.
    #[prop(default)]
    pub variant: Prop<TextFieldVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Read only and dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A unit or sign before the text, in monospace (InputAffix).
    #[prop(default)]
    pub prefix: Prop<SharedString>,
    /// A unit after the text, in monospace (InputAffix).
    #[prop(default)]
    pub suffix: Prop<SharedString>,
}

/// The events of a [`TextField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldEvent {
    /// The text changed (typed, pasted, or cleared).
    Change(SharedString),
    /// Return was pressed.
    Submit(SharedString),
}

/// Height, horizontal padding and text size of each step.
pub(crate) fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (32.0, 8.0, 12.0),
        Size::Default => (40.0, 12.0, 14.0),
        Size::Large => (48.0, 16.0, 16.0),
    }
}

/// The keyboard, autofill and corrections each variant asks the platform for.
fn keyboard(variant: TextFieldVariant) -> (KeyboardType, AutoFill, bool) {
    match variant {
        TextFieldVariant::Default | TextFieldVariant::Search => {
            (KeyboardType::Default, AutoFill::Default, true)
        }
        TextFieldVariant::Password => (KeyboardType::Default, AutoFill::Password, false),
        TextFieldVariant::Email => (KeyboardType::Email, AutoFill::Email, false),
        TextFieldVariant::Phone => (KeyboardType::Phone, AutoFill::Tel, false),
        TextFieldVariant::Url => (KeyboardType::Url, AutoFill::Default, false),
        TextFieldVariant::Code => (KeyboardType::Default, AutoFill::Default, false),
    }
}

/// A unit beside the text: monospace and dimmed.
fn affix(content: Prop<SharedString>, size: impl Fn() -> f32 + Copy + 'static) -> impl IntoElement {
    text(content)
        .font_family(FONT_MONO.family)
        .text_size(move || px(size()))
        .text_color(move || theme().muted_foreground)
}

/// One line of text in a hairline frame that takes the ring color while focused.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let variant = move || props.variant.get();
    let metric = move || metrics(props.size.get());
    let revealed = signal(false);
    let is = move |v: TextFieldVariant| variant() == v;
    let search = move || {
        canvas(move || paint(Glyph::Search, metric().2, resolve(theme().muted_foreground)))
            .size(move || px(metric().2))
    };
    let spoken = named(props.label);
    let field = input()
        .flex_1()
        .min_w_0()
        .self_stretch()
        .value(move || props.value.get().to_string())
        .placeholder(move || props.placeholder.get().to_string())
        .placeholder_color(move || resolve(theme().muted_foreground))
        .caret_color(move || resolve(theme().primary))
        .optional_label(move || Some(spoken()))
        .masked(move || is(TextFieldVariant::Password) && !revealed.get())
        .keyboard_type(move || keyboard(variant()).0)
        .auto_fill(move || keyboard(variant()).1)
        .auto_correct(move || keyboard(variant()).2)
        .auto_capitalize(move || {
            if keyboard(variant()).2 {
                AutoCapitalize::Sentences
            } else {
                AutoCapitalize::None
            }
        })
        .readonly(props.disabled)
        .disabled(props.disabled)
        .font_family(move || {
            if is(TextFieldVariant::Phone) || is(TextFieldVariant::Code) {
                FONT_MONO.family
            } else {
                FONT_SANS.family
            }
        })
        .font_weight(WEIGHT_VALUE)
        .text_size(move || px(metric().2))
        .text_color(move || theme().foreground)
        .on_change(move |t: &str| cx.emit(TextFieldEvent::Change(t.to_owned().into())))
        .on_submit(move |t: &str| cx.emit(TextFieldEvent::Submit(t.to_owned().into())));
    let field = if props.variant.get_untracked() == TextFieldVariant::Search {
        field.role(AccessibilityRole::Search)
    } else {
        field
    };
    let reveal = move || {
        icon_button()
            .glyph(move || {
                if revealed.get() {
                    Glyph::EyeOff
                } else {
                    Glyph::Eye
                }
            })
            .label(move || {
                SharedString::from(if revealed.get() {
                    copy::HIDE_PASSWORD
                } else {
                    copy::SHOW_PASSWORD
                })
            })
            .size(Size::Small)
            .disabled(props.disabled)
            .on_press(move || revealed.set(!revealed.get_untracked()))
    };
    let clear = move || {
        icon_button()
            .glyph(Glyph::Close)
            .label(SharedString::from(copy::CLEAR))
            .size(Size::Small)
            .disabled(props.disabled)
            .on_press(move || cx.emit(TextFieldEvent::Change(SharedString::default())))
    };
    let frame = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(move || px(field_height(metric().0)))
        .pl(move || px(metric().1))
        .pr(move || {
            px(
                if is(TextFieldVariant::Password) || is(TextFieldVariant::Search) {
                    0.0
                } else {
                    metric().1
                },
            )
        })
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus_within(|s| s.border_color(move || theme().ring))
        .child(when(move || is(TextFieldVariant::Search), search))
        .child(when(
            move || !props.prefix.get().is_empty(),
            move || affix(props.prefix, move || metric().2),
        ))
        .child(field)
        .child(when(
            move || !props.suffix.get().is_empty(),
            move || affix(props.suffix, move || metric().2),
        ))
        .child(when(move || is(TextFieldVariant::Password), reveal))
        .child(when(
            move || is(TextFieldVariant::Search) && !props.value.get().is_empty(),
            clear,
        ));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(frame)
}

alias!(
    TextField,
    TextFieldVariant::Password,
    #[doc = "A password: hidden as typed, with a reveal button."]
    PasswordField
);
alias!(
    TextField,
    TextFieldVariant::Search,
    #[doc = "A search field: a search glyph before, a clear button once it holds text."]
    SearchField
);
alias!(
    TextField,
    TextFieldVariant::Email,
    #[doc = "An e-mail address, with its keyboard and autofill."]
    EmailField
);
alias!(
    TextField,
    TextFieldVariant::Phone,
    #[doc = "A phone number in monospace, on the phone pad."]
    PhoneField
);
alias!(
    TextField,
    TextFieldVariant::Url,
    #[doc = "A web address, on its keyboard."]
    UrlField
);
alias!(
    TextField,
    TextFieldVariant::Default,
    #[doc = "A text field with a unit or sign before and after it (`prefix`, `suffix`)."]
    InputAffix
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::tokens::GRID;

    #[test]
    fn metrics_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (height, pad, _) = metrics(size);
            assert_eq!(height % GRID.0, 0.0);
            assert_eq!(pad % GRID.0, 0.0);
        }
    }

    #[test]
    fn addresses_and_secrets_skip_corrections() {
        for variant in [
            TextFieldVariant::Password,
            TextFieldVariant::Email,
            TextFieldVariant::Phone,
            TextFieldVariant::Url,
        ] {
            assert!(!keyboard(variant).2, "{variant:?} autocorrects");
        }
        assert_eq!(keyboard(TextFieldVariant::Phone).0, KeyboardType::Phone);
        assert_eq!(keyboard(TextFieldVariant::Password).1, AutoFill::Password);
    }
}
