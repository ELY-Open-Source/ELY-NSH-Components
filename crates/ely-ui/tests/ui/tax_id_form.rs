//! 1116 TaxIdForm: generated from compose; renders and answers its checks.

use ely_nsh_saas::{tax_id_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(tax_id_form().countries(vec!["Norway".into()]).masks(vec!["NO#########MVA".into()]).on_save(move |_e: &ely_nsh_saas::TaxIdFormEvent| said.set("save".into())))))
}

#[test]
fn tax_id_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO#########MVA").unwrap(), "missing {}; on screen: {:?}", "text:NO#########MVA", app.screen().texts());
    app.press("text:SAVE TAX ID").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TX_COUNTRY".into(), "QV0S0".into()), ("TX_NOTE".into(), "QV1S0".into()), ("TX_NUMBER".into(), "QV2S0".into()), ("TX_PICK".into(), "QV3S0".into()), ("TX_REVERSE".into(), "QV4S0".into()), ("TX_REVERSE_HINT".into(), "QV5S0".into()), ("TX_SAVE".into(), "QV6S0".into()), ("TX_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(tax_id_form().countries(vec!["Norway".into()]).masks(vec!["NO#########MVA".into()]).on_save(move |_e: &ely_nsh_saas::TaxIdFormEvent| said.set("save".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(tax_id_form().countries(vec!["Norway".into()]).masks(vec!["NO#########MVA".into()]).on_save(move |_e: &ely_nsh_saas::TaxIdFormEvent| said.set("save".into())))))
}

#[test]
fn tax_id_form_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
