//! OtpInput: a one-time code in monospace cells under a small label; PinInput is its masked alias.

use nsh_core::{element::is_desktop, prelude::*};

use super::{
    form_field::named,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};
use crate::alias;

/// The look of an [`OtpInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OtpInputVariant {
    /// Digits shown, in two groups.
    #[default]
    Default,
    /// Digits hidden as bullets, in one group (PinInput).
    Pin,
}

/// The props of [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OtpInputProps {
    /// The name above it, uppercased; also what screen readers call the code.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The code; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// How many digits: one cell each.
    #[prop(default = 6)]
    pub length: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OtpInputVariant>,
    /// Small, default or large cells.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No focus and no editing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of an [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtpInputEvent {
    /// The code changed.
    Change(SharedString),
    /// The last cell was filled: the code, to verify.
    Complete(SharedString),
}

/// The Tailwind classes of a cell: 4pt-grid sides (44pt tall off desktop), a hairline frame, monospace digits; the next cell takes the ring.
pub(crate) fn cell_class(size: Size, desktop: bool) -> &'static str {
    match size {
        Size::Small if !desktop => {
            "w-8 h-11 rounded-sm border border-border bg-background font-mono text-base text-foreground items-center justify-center transition-colors duration-120 focus:border-ring data-filled:border-foreground disabled:opacity-40"
        }
        Size::Small => {
            "w-8 h-10 rounded-sm border border-border bg-background font-mono text-base text-foreground items-center justify-center transition-colors duration-120 focus:border-ring data-filled:border-foreground disabled:opacity-40"
        }
        Size::Default => {
            "w-10 h-12 rounded-sm border border-border bg-background font-mono text-lg text-foreground items-center justify-center transition-colors duration-120 focus:border-ring data-filled:border-foreground disabled:opacity-40"
        }
        Size::Large => {
            "w-12 h-14 rounded-sm border border-border bg-background font-mono text-2xl text-foreground items-center justify-center transition-colors duration-120 focus:border-ring data-filled:border-foreground disabled:opacity-40"
        }
    }
}

/// A code in cells: typing, paste and the platforms' one-time-code autofill fill them left to right.
#[component]
pub fn OtpInput(props: OtpInputProps, cx: Scope<OtpInputEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let pin = move || props.variant.get() == OtpInputVariant::Pin;
    let code = nsh_base::otp_input()
        .length(props.length)
        .value(move || Some(props.value.get()))
        .masked(pin)
        .disabled(props.disabled)
        .groups(move || if pin() { 1_u32 } else { 2 })
        .accessibility_label(move || Some(spoken()))
        .cell_class(move || {
            Some(SharedString::from(cell_class(
                props.size.get(),
                is_desktop(),
            )))
        })
        .group_class(Some(SharedString::from("flex-row gap-2")))
        .on_change(move |v: &SharedString| cx.emit(OtpInputEvent::Change(v.clone())))
        .on_complete(move |e: &nsh_base::OtpInputCompleteEvent| {
            cx.emit(OtpInputEvent::Complete(e.value.clone()))
        });
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(code)
}

alias!(
    OtpInput,
    OtpInputVariant::Pin,
    #[doc = "A PIN: digits hidden as bullets, in one group."]
    PinInput
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cell_is_monospace_on_the_grid_and_rings_the_next_digit() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert!(!cell_class(size, false).contains("h-10"));
            let class = cell_class(size, true);
            assert!(class.contains("font-mono") && class.contains("focus:border-ring"));
            assert!(class.contains("duration-120"));
        }
    }
}
