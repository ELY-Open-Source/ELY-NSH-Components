//! 1054 WorkspaceCreate: a new workspace: its name, the web address made from it and editable, and the team's size picked from cards. (compose ffc44666)

use ely_nsh_base::{FormVariant, RadioGroupVariant, Size, form, input_affix, radio_group, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkspaceCreate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkspaceCreateProps {
    /// The address's fixed tail, such as .acme.app.
    #[prop(default)]
    pub domain: Prop<SharedString>,
    /// The team sizes to pick from.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<WorkspaceCreateVariant>,
    /// The fields' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`WorkspaceCreate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkspaceCreateVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`WorkspaceCreate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkspaceCreateEvent {
    /// The workspace was asked for.
    #[args(name, slug, team)]
    Create(String, String, u32),
}

/// a new workspace: its name, the web address made from it and editable, and the team's size picked from cards.
#[component]
pub fn WorkspaceCreate(props: WorkspaceCreateProps, cx: Scope<WorkspaceCreateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let edited = signal(None::<String>);
            let team = signal(0u32);
            let slug = move || edited.get().unwrap_or_else(|| name.get().to_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-"));
            form().title(copy::WC_TITLE()).submit(copy::WC_CREATE()).message(copy::WC_NOTE())
                .variant(Prop::bind(move || match props.variant.get() { WorkspaceCreateVariant::Sheet => FormVariant::Sheet, WorkspaceCreateVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(WorkspaceCreateEvent::Create(name.get(), slug(), team.get())))
                .child(
                    text_field().label(copy::WC_NAME()).placeholder(copy::WC_NAME_HINT()).size(props.size).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    input_affix().label(copy::WC_URL()).value(Prop::bind(move || SharedString::from(slug()))).suffix(props.domain).hint(copy::WC_URL_HINT()).size(props.size).on_change(move |v: &String| edited.set(Some(v.clone())))
                )
                .child(
                    radio_group().label(copy::WC_TEAM()).items(props.sizes).value(Prop::bind(move || team.get())).variant(RadioGroupVariant::Card).size(Size::Small).on_change(move |i: &u32| team.set(*i))
                )
        })
    })
}
