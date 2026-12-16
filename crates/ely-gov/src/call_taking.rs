//! 2491 CallTaking: taking an emergency call: the caller's number, the address, the incident type, the priority, whether anyone is hurt, and what was said. (compose 5fb7f096)

use ely_nsh_base::{FormVariant, SegmentedControlVariant, SelectItem, TextAreaVariant, TextFieldVariant, checkbox, combobox, form, segmented_control, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallTaking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallTakingProps {
    /// The incident types.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<CallTakingVariant>,
}

/// The looks of [`CallTaking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallTakingVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`CallTaking`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallTakingEvent {
    /// The incident was created.
    #[args(kind, priority, address, phone, hurt, notes)]
    Create(u32, u32, String, String, bool, String),
}

/// taking an emergency call: the caller's number, the address, the incident type, the priority, whether anyone is hurt, and what was said.
#[component]
pub fn CallTaking(props: CallTakingProps, cx: Scope<CallTakingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let phone = signal(SharedString::default());
            let address = signal(SharedString::default());
            let kind = signal(Option::<SharedString>::None);
            let priority = signal(1u32);
            let hurt = signal(false);
            let notes = signal(SharedString::default());
            let items = move || props.types.with(|t| t.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let at = move || kind.with(|k| k.as_ref().and_then(|v| v.parse::<u32>().ok()));
            let missing = move || if address.get().trim().is_empty() { copy::CK_NEED_PLACE() } else if at().is_none() { copy::CK_NEED_TYPE() } else { SharedString::default() };
            form().title(copy::CK_TITLE()).submit(copy::CK_CREATE()).invalid(Prop::bind(move || !missing().is_empty())).message(Prop::bind(move || SharedString::from(missing())))
                .variant(Prop::bind(move || match props.variant.get() { CallTakingVariant::Sheet => FormVariant::Sheet, CallTakingVariant::Bare => FormVariant::Bare }))
                .on_submit(move || if let (true, Some(t)) = (missing().is_empty(), at()) { cx.emit(CallTakingEvent::Create(t, priority.get(), address.get().to_string(), phone.get().to_string(), hurt.get(), notes.get().to_string())) })
                .child(
                    text_field().label(copy::CK_PHONE()).value(Prop::bind(move || phone.get())).variant(TextFieldVariant::Phone).on_change(move |v: &String| phone.set(SharedString::from(v.clone())))
                )
                .child(
                    text_field().label(copy::CK_PLACE()).value(Prop::bind(move || address.get())).placeholder(copy::CK_PLACE_HINT()).on_change(move |v: &String| address.set(SharedString::from(v.clone())))
                )
                .child(
                    combobox().label(copy::CK_TYPE()).items(Prop::bind(items)).value(Prop::bind(move || kind.get())).placeholder(copy::CK_TYPE_HINT()).empty(copy::CK_NO_TYPE())
                        .on_change(move |v: &String| kind.set(Some(SharedString::from(v.clone()))))
                )
                .child(
                    segmented_control().label(copy::CK_PRIORITY()).items(split(copy::CK_PRIORITIES())).value(Prop::bind(move || priority.get())).variant(SegmentedControlVariant::Solid).on_change(move |i: &u32| priority.set(*i))
                )
                .child(
                    checkbox().label(copy::CK_HURT()).hint(copy::CK_HURT_HINT()).checked(Prop::bind(move || hurt.get())).on_change(move |b: &bool| hurt.set(*b))
                )
                .child(
                    text_area().label(copy::CK_NOTES()).value(Prop::bind(move || notes.get())).placeholder(copy::CK_NOTES_HINT()).max(1000).variant(TextAreaVariant::Grow).on_change(move |v: &String| notes.set(SharedString::from(v.clone())))
                )
        })
    })
}
