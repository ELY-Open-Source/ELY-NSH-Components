//! 1249 IamPolicyEditor: writing an access policy: allow or deny, the resource it covers, the actions moved between two lists, the policy as JSON as it is built, and a save key. (compose 82517136)

use ely_nsh_base::{ButtonVariant, CodeBlockVariant, Size, StackVariant, TransferListWords, button, code_block, segmented_control, stack, text_field, transfer_list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IamPolicyEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IamPolicyEditorProps {
    /// Every action the policy can grant.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The actions in the policy.
    #[prop(default)]
    pub granted: Prop<Vec<SharedString>>,
    /// The resource it covers.
    #[prop(default)]
    pub resource: Prop<SharedString>,
    /// Panel or bare JSON.
    #[prop(default)]
    pub variant: Prop<IamPolicyEditorVariant>,
}

/// The looks of [`IamPolicyEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IamPolicyEditorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`IamPolicyEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IamPolicyEditorEvent {
    /// The policy was saved, as JSON.
    #[args(policy)]
    Save(String),
}

/// writing an access policy: allow or deny, the resource it covers, the actions moved between two lists, the policy as JSON as it is built, and a save key.
#[component]
pub fn IamPolicyEditor(props: IamPolicyEditorProps, cx: Scope<IamPolicyEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rule = signal(0u32);
            let resource = signal(props.resource.get_untracked().to_string());
            effect(move || resource.set(props.resource.get().to_string()));
            let picked = signal(props.granted.get_untracked().iter().map(|x| x.to_string()).collect::<Vec<_>>());
            effect(move || picked.set(props.granted.get().iter().map(|x| x.to_string()).collect::<Vec<_>>()));
            let mut words = TransferListWords::default();
            (words.source, words.target, words.add, words.remove) = (copy::IP_ALL().into(), copy::IP_GRANTED().into(), copy::IP_ADD().into(), copy::IP_REMOVE().into());
            (words.add_all, words.remove_all, words.search, words.count, words.empty) = (copy::IP_ADD_ALL().into(), copy::IP_REMOVE_ALL().into(), copy::IP_SEARCH().into(), copy::IP_COUNT().into(), copy::IP_EMPTY().into());
            let json = move || format!("{{\n  \"Effect\": \"{}\",\n  \"Action\": [{}],\n  \"Resource\": \"{}\"\n}}", ["Allow", "Deny"][rule.get().min(1) as usize], picked.with(|p| p.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(", ")), resource.get());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::IP_EFFECT()).items(Prop::bind(move || ely_nsh_base::copy::parts(copy::IP_EFFECTS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).value(Prop::bind(move || rule.get())).size(Size::Small).on_change(move |i: &u32| rule.set(*i))
                        )
                        .child(
                            text_field().label(copy::IP_RESOURCE()).value(props.resource).placeholder(copy::IP_RESOURCE_HINT()).size(Size::Small).on_change(move |v: &String| resource.set(v.clone()))
                        )
                )
                .child(
                    transfer_list().items(props.actions).value(props.granted).size(Size::Small).words(words).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    code_block().title(copy::IP_PREVIEW()).copy(copy::IP_COPY()).code(Prop::bind(move || SharedString::from(json())))
                        .variant(Prop::bind(move || match props.variant.get() { IamPolicyEditorVariant::Panel => CodeBlockVariant::Panel, IamPolicyEditorVariant::Bare => CodeBlockVariant::Bare }))
                )
                .child(
                    button().label(copy::IP_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(IamPolicyEditorEvent::Save(json())))
                )
        })
    })
}
