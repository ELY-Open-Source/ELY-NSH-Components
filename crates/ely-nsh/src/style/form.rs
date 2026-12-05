//! Form: a titled column of fields over one submit button; AddressForm, LoginForm, SignupForm and PaymentCardForm are its preset field sets.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    form_field::error_line,
    masked_input::masked_input,
    stack::space,
    text_field::{TextFieldVariant, text_field},
    tokens::{SPACE_SMALL, Size},
    typography::title,
};
use crate::headless::form::{self, ADDRESS, CARD, Field, Kind, LOGIN, SIGNUP, pattern};
use crate::{alias, copy};

/// The look of a [`Form`], which also sets its fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FormVariant {
    /// The app's own fields, as children.
    #[default]
    Default,
    /// A postal address (AddressForm).
    Address,
    /// E-mail and password, with a forgotten-password link (LoginForm).
    Login,
    /// Name, e-mail, a password and its confirmation (SignupForm).
    Signup,
    /// Card number, name, expiry and CVC (PaymentCardForm).
    PaymentCard,
}

/// The props of [`Form`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    /// The bold title above the fields; none shows none.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The submit button's label; none takes the preset's.
    #[prop(default)]
    pub submit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormVariant>,
    /// The fields' and button's size, and the gap between them.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No field or button takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The submit is in flight: the button shows it is working.
    #[prop(default)]
    pub busy: Prop<bool>,
    /// A default form's fields.
    pub children: Prop<Children>,
}

/// The events of a [`Form`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormEvent {
    /// The submit was pressed and every preset field passed: their values, in order.
    Submit(Vec<SharedString>),
    /// The forgotten-password link was pressed.
    Forgot,
}

fn preset(variant: FormVariant) -> (&'static [Field], &'static str) {
    match variant {
        FormVariant::Default => (&[], copy::FORM_SUBMIT),
        FormVariant::Address => (&ADDRESS, copy::ADDRESS_SUBMIT),
        FormVariant::Login => (&LOGIN, copy::LOGIN_SUBMIT),
        FormVariant::Signup => (&SIGNUP, copy::SIGNUP_SUBMIT),
        FormVariant::PaymentCard => (&CARD, copy::CARD_SUBMIT),
    }
}

fn keyboard(kind: Kind) -> TextFieldVariant {
    match kind {
        Kind::Email => TextFieldVariant::Email,
        Kind::Password | Kind::Confirm => TextFieldVariant::Password,
        _ => TextFieldVariant::Default,
    }
}

/// Narrowest field cell; two fit abreast only with room for both.
const CELL: f32 = 240.0;

/// One column, or two where two cells and the gap fit.
fn columns(width: f32, gap: f32) -> u16 {
    if width >= CELL * 2.0 + gap { 2 } else { 1 }
}

/// Preset fields in one or two columns; Return in a preset field submits. A default form holds the app's own fields, which submit through their own `onSubmit`.
#[component]
pub fn Form(props: FormProps, cx: Scope<FormEvent>) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let (fields, default_submit) = preset(variant);
    let values = signal(vec![SharedString::default(); fields.len()]);
    let errors = signal(vec![""; fields.len()]);
    let gap = move || space(props.size.get());
    let submit = move || {
        if props.disabled.get_untracked() || props.busy.get_untracked() {
            return;
        }
        let now = values.get_untracked();
        let found = form::check(fields, &now);
        let passed = found.iter().all(|m| m.is_empty());
        log::info!(
            "form {variant:?} submit: {} errors",
            found.iter().filter(|m| !m.is_empty()).count()
        );
        errors.set(found);
        if passed {
            cx.emit(FormEvent::Submit(now));
        }
    };
    let width = signal(0.0_f32);
    let cell = move |at: usize| {
        let field = fields[at];
        let set = move |next: SharedString| {
            values.update(|v| v[at] = next);
            errors.update(|e| e[at] = "");
        };
        let value = move || values.with(|v| v[at].clone());
        let label = SharedString::from(field.label);
        let input = match pattern(field.kind) {
            Some(p) => masked_input()
                .label(label)
                .pattern(SharedString::from(p))
                .value(value)
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |next: &SharedString| set(next.clone()))
                .on_submit(move |_: &SharedString| submit())
                .into_element(),
            None => text_field()
                .label(label)
                .value(value)
                .variant(keyboard(field.kind))
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |next: &SharedString| set(next.clone()))
                .on_submit(move |_: &SharedString| submit())
                .into_element(),
        };
        view()
            .flex_col()
            .gap(px(8.0))
            .min_w_0()
            .child(input)
            .child(when(
                move || !errors.with(|e| e[at].is_empty()),
                move || error_line(move || SharedString::from(errors.with(|e| e[at]))),
            ))
    };
    let body = view()
        .grid()
        .w_full()
        .grid_cols(move || columns(width.get(), gap().0))
        .gap(gap)
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .children((0..fields.len()).map(cell).collect::<Vec<_>>());
    let label = move || {
        let own = props.submit.get();
        if own.is_empty() {
            SharedString::from(default_submit)
        } else {
            own
        }
    };
    let actions = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(SPACE_SMALL)
        .child(
            button()
                .label(label)
                .variant(ButtonVariant::Primary)
                .size(props.size)
                .disabled(props.disabled)
                .busy(props.busy)
                .on_press(submit),
        )
        .child(when(
            move || variant == FormVariant::Login,
            move || {
                button()
                    .label(SharedString::from(copy::LOGIN_FORGOT))
                    .variant(ButtonVariant::Link)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_press(move || cx.emit(FormEvent::Forgot))
            },
        ));
    view()
        .flex_col()
        .gap(gap)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .child(when(
            move || !props.title.get().is_empty(),
            move || title(props.title).role(AccessibilityRole::Header),
        ))
        .child(body)
        .child(props.children)
        .child(actions)
}

alias!(
    Form,
    FormVariant::Address,
    #[doc = "A postal address: two lines, city, region, postal code and country."]
    AddressForm
);
alias!(
    Form,
    FormVariant::Login,
    #[doc = "E-mail and password, with a forgotten-password link."]
    LoginForm
);
alias!(
    Form,
    FormVariant::Signup,
    #[doc = "Name, e-mail, a password and its confirmation."]
    SignupForm
);
alias!(
    Form,
    FormVariant::PaymentCard,
    #[doc = "Card number, name, expiry and CVC."]
    PaymentCardForm
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_go_two_abreast_only_with_room() {
        assert_eq!(columns(479.0, 24.0), 1);
        assert_eq!(columns(504.0, 24.0), 2);
        assert_eq!(columns(1400.0, 24.0), 2);
    }

    #[test]
    fn presets_have_a_submit_label_or_take_the_apps() {
        assert_eq!(preset(FormVariant::Login).1, "Log in");
        assert_eq!(preset(FormVariant::Address).0.len(), 6);
        assert_eq!(preset(FormVariant::Default).0.len(), 0);
    }
}
