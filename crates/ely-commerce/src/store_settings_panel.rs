//! 0702 StoreSettingsPanel: the shop's settings in sections: its name edited in place and its currency, taxes shown in prices, and which emails it sends; saved as one. (compose bb3b4726)

use ely_nsh_base::{FormSectionVariant, FormVariant, InlineEditVariant, checkbox_group, form, form_section, inline_edit, segmented_control, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoreSettingsPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoreSettingsPanelProps {
    /// The shop's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The currencies it can sell in.
    #[prop(default)]
    pub currencies: Prop<Vec<SharedString>>,
    /// Ruled or card sections.
    #[prop(default)]
    pub variant: Prop<StoreSettingsPanelVariant>,
}

/// The looks of [`StoreSettingsPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoreSettingsPanelVariant {
    /// Ruled sections.
    #[default]
    Rule,
    /// Card sections.
    Card,
}

/// What a [`StoreSettingsPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoreSettingsPanelEvent {
    /// The settings were saved: name, currency, taxes, then the emails on.
    #[args(settings)]
    Save(Vec<String>),
}

/// the shop's settings in sections: its name edited in place and its currency, taxes shown in prices, and which emails it sends; saved as one.
#[component]
pub fn StoreSettingsPanel(props: StoreSettingsPanelProps, cx: Scope<StoreSettingsPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            effect(move || name.set(props.name.get().to_string()));
            let currency = signal(0u32);
            let taxes = signal(true);
            let emails = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { StoreSettingsPanelVariant::Rule => FormSectionVariant::Rule, StoreSettingsPanelVariant::Card => FormSectionVariant::Card };
            form().title(copy::SE_TITLE()).submit(copy::SE_SAVE()).variant(FormVariant::Bare)
                .on_submit(move || cx.emit(StoreSettingsPanelEvent::Save([name.get(), props.currencies.with(|c| c.get(currency.get() as usize).cloned().unwrap_or_default()).to_string(), taxes.get().to_string()]
                .into_iter().chain(emails.get().iter().map(|e| e.to_string())).collect())))
                .child(
                    form_section().title(copy::SE_STORE()).index(copy::SE_ONE()).expanded(true).expand(copy::SE_EXPAND()).collapse(copy::SE_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            inline_edit().label(copy::SE_NAME()).value(props.name).placeholder(copy::SE_NAME_HINT()).variant(InlineEditVariant::Title).on_commit(move |v: &String| name.set(v.clone()))
                        )
                        .child(
                            segmented_control().label(copy::SE_CURRENCY()).items(props.currencies).value(Prop::bind(move || currency.get())).on_change(move |i: &u32| currency.set(*i))
                        )
                )
                .child(
                    form_section().title(copy::SE_TAX()).index(copy::SE_TWO()).expanded(true).expand(copy::SE_EXPAND()).collapse(copy::SE_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            switch().label(copy::SE_TAX_IN()).hint(copy::SE_TAX_HINT()).on(copy::SE_ON()).off(copy::SE_OFF()).checked(Prop::bind(move || taxes.get())).on_change(move |v: &bool| taxes.set(*v))
                        )
                )
                .child(
                    form_section().title(copy::SE_EMAILS()).index(copy::SE_THREE()).expanded(true).expand(copy::SE_EXPAND()).collapse(copy::SE_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            checkbox_group().label(copy::SE_SEND()).items(split(copy::SE_EMAIL_NAMES())).value(Prop::bind(move || emails.get()))
                                .on_change(move |v: &Vec<String>| emails.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                        )
                )
        })
    })
}
