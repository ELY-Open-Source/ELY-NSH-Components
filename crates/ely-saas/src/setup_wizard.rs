//! 1060 SetupWizard: setting up a new account in steps: the person's name and role, teammates to invite by email, the tools to connect, then a summary before finishing. (compose 3f0af7ff)

use ely_nsh_base::{DescriptionListVariant, FormWizardVariant, SelectItem, Size, StackVariant, chip_select, description_list, form_wizard, select, stack, tag_input, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SetupWizard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SetupWizardProps {
    /// The job roles to choose from.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The tools that can be connected.
    #[prop(default)]
    pub integrations: Prop<Vec<SharedString>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<SetupWizardVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SetupWizard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SetupWizardVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`SetupWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SetupWizardEvent {
    /// Setup was finished.
    #[args(name, invites, tools)]
    Finish(String, Vec<String>, Vec<String>),
}

/// setting up a new account in steps: the person's name and role, teammates to invite by email, the tools to connect, then a summary before finishing.
#[component]
pub fn SetupWizard(props: SetupWizardProps, cx: Scope<SetupWizardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let name = signal(String::new());
            let role = signal(None::<SharedString>);
            let invites = signal(Vec::<SharedString>::new());
            let tools = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(text_field().label(copy::SW_NAME()).value(name.get()).size(props.size).on_change(move |v: &String| name.set(v.clone())))
                    .child(select().label(copy::SW_ROLE()).items(props.roles.get().into_iter().map(|r| SelectItem::new(r.clone(), r)).collect::<Vec<_>>()).value(role.get()).placeholder(copy::SW_PICK()).size(props.size).on_change(move |v: &String| role.set(Some(v.clone().into()))))
                    .into_element(),
                1 => tag_input().label(copy::SW_INVITE()).tags(invites.get()).add(copy::SW_ADD()).placeholder(copy::SW_EMAILS()).remove(copy::SW_REMOVE()).size(props.size)
                    .on_add(move |v: &String| invites.update(|t| t.push(v.clone().into()))).on_remove(move |i: &u32| invites.update(|t| { if (*i as usize) < t.len() { t.remove(*i as usize); } })).into_element(),
                2 => chip_select().label(copy::SW_TOOLS()).items(props.integrations.get()).value(tools.get()).size(props.size).on_change(move |v: &Vec<String>| tools.set(v.iter().map(|s| SharedString::from(s.clone())).collect())).into_element(),
                _ => description_list().title(copy::SW_SUMMARY()).terms(split(copy::SW_TERMS()))
                    .details(vec![SharedString::from(name.get()), role.get().unwrap_or_default(), SharedString::from(invites.get().len().to_string()), SharedString::from(tools.get().len().to_string())]).variant(DescriptionListVariant::Rows).into_element(),
            });
            form_wizard().steps(split(copy::SW_STEPS())).value(Prop::bind(move || step.get())).next(copy::SW_NEXT()).back(copy::SW_BACK()).finish(copy::SW_FINISH()).step_label(copy::SW_STEP())
                .variant(Prop::bind(move || match props.variant.get() { SetupWizardVariant::Stops => FormWizardVariant::Stops, SetupWizardVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || cx.emit(SetupWizardEvent::Finish(name.get(), invites.get().iter().map(|s| s.to_string()).collect(), tools.get().iter().map(|s| s.to_string()).collect())))
                .child(
                    fields
                )
        })
    })
}
