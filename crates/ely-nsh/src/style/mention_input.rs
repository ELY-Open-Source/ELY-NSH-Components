//! MentionInput: a text field whose `@` query lists matching names under it; the Slash look (SlashMenu) lists commands after `/`.

use nsh_base::theme;
use nsh_core::{keymap::When, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    text_field::text_field,
    tokens::{RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::body,
};
use crate::{
    alias, copy,
    headless::{mention, motion::QUICK_MS},
};

/// The look of a [`MentionInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MentionInputVariant {
    /// `@` lists names.
    #[default]
    Mention,
    /// `/` lists commands (SlashMenu).
    Slash,
}

impl MentionInputVariant {
    fn trigger(self) -> char {
        match self {
            Self::Mention => '@',
            Self::Slash => '/',
        }
    }

    fn list(self) -> &'static str {
        match self {
            Self::Mention => copy::MENTION_LIST,
            Self::Slash => copy::SLASH_LIST,
        }
    }
}

/// The props of [`MentionInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MentionInputProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The names an `@` can mention, or the commands a `/` can run.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// Names after `@` or commands after `/`.
    #[prop(default)]
    pub variant: Prop<MentionInputVariant>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No typing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`MentionInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MentionInputEvent {
    /// The text changed, a mention included.
    Change(SharedString),
    /// A name was mentioned, or a command chosen.
    Mention(SharedString),
    /// Return was pressed with no list open.
    Submit(SharedString),
}

/// While a list shows: Up and Down move, Tab or Return picks, Escape closes it.
#[derive(Clone, Copy)]
enum Key {
    Up,
    Down,
    Pick,
    Close,
}

const KEYS: [(&str, Key); 5] = [
    ("up", Key::Up),
    ("down", Key::Down),
    ("tab", Key::Pick),
    ("enter", Key::Pick),
    ("escape", Key::Close),
];

/// Suggestions sit in the flow under the field, not in an overlay; each row is a press target.
#[component]
pub fn MentionInput(props: MentionInputProps, cx: Scope<MentionInputEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let closed = signal(false);
    let at = signal(0usize);
    let found = computed(move || {
        let text = props.value.get();
        match mention::pending(&text, props.variant.get().trigger()) {
            Some((_, query)) => props.options.with(|o| mention::matches(o, query)),
            None => Vec::new(),
        }
    });
    let showing = move || !closed.get() && !found.with(Vec::is_empty);
    let pick = move |name: SharedString| {
        let trigger = props.variant.get_untracked().trigger();
        let next: SharedString =
            mention::complete(&props.value.get_untracked(), trigger, &name).into();
        cx.emit(MentionInputEvent::Mention(name));
        cx.emit(MentionInputEvent::Change(next));
        at.set(0);
    };
    effect(move || {
        if !showing() {
            return;
        }
        let always = KeyOptions {
            when: When::Always,
            repeat: true,
        };
        for (keystroke, key) in KEYS {
            on_key_with(keystroke, always, move |_| {
                let n = found.with(Vec::len);
                match key {
                    Key::Up => at.update(|i| *i = (*i + n - 1) % n),
                    Key::Down => at.update(|i| *i = (*i + 1) % n),
                    Key::Pick => {
                        if let Some(name) = found.with(|f| f.get(at.get_untracked()).cloned()) {
                            pick(name);
                        }
                    }
                    Key::Close => closed.set(true),
                }
            });
        }
    });
    let row = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let lit = move || at.get() == index.get();
        view()
            .role(AccessibilityRole::Button)
            .label(move || {
                SharedString::from(format!("{}{}", props.variant.get().trigger(), name.get()))
            })
            .accessibility_state(move || AccessibilityState {
                selected: lit(),
                ..Default::default()
            })
            .on_press(move |_: &PressEvent| pick(name.get_untracked()))
            .h(px(touch_height(32.0)))
            .px(px(12.0))
            .rounded(RADIUS)
            .justify_center()
            .bg(move || {
                if lit() {
                    theme().muted
                } else {
                    theme().background
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(
                body(move || format!("{}{}", props.variant.get().trigger(), name.get()))
                    .text_color(move || theme().foreground),
            )
    };
    let list = move || {
        view()
            .flex_col()
            .pt(SPACE_SMALL)
            .role(AccessibilityRole::List)
            .label(move || {
                SharedString::from(format!("{}, {}", spoken(), props.variant.get().list()))
            })
            .child(each(move || found.get(), |n| n.clone(), row))
    };
    view()
        .flex_col()
        .gap(px(4.0))
        .w_full()
        .child(
            text_field()
                .label(props.label)
                .value(props.value)
                .placeholder(props.placeholder)
                .size(props.size)
                .disabled(props.disabled)
                .on_change(move |t: &SharedString| {
                    closed.set(false);
                    at.set(0);
                    cx.emit(MentionInputEvent::Change(t.clone()));
                })
                .on_submit(move |t: &SharedString| {
                    if !showing() {
                        cx.emit(MentionInputEvent::Submit(t.clone()));
                    }
                }),
        )
        .child(when(showing, list))
}

alias!(
    MentionInput,
    MentionInputVariant::Slash,
    #[doc = "A text field whose `/` lists commands to run."]
    SlashMenu
);
