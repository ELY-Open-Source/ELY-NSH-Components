//! 1022 StudentIdCard: generated from compose; renders and answers its checks.

use ely_nsh_education::{student_id_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_id_card().school("Fjord Academy").name("Lina Haddad").number("S0713").lit(true).on_wallet(move || said.set("wallet".into()))))
}

#[test]
fn student_id_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:S0713").unwrap(), "missing {}; on screen: {:?}", "text:S0713", app.screen().texts());
    app.press("text:ADD TO WALLET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wallet").unwrap(), "missing {}; on screen: {:?}", "text:said:wallet", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ID_BARCODE".into(), "QV0S0".into()), ("ID_DETAILS".into(), "QV1S0".into()), ("ID_EXPIRED".into(), "QV2S0".into()), ("ID_KIND".into(), "QV3S0".into()), ("ID_STATUS".into(), "QV4S0".into()), ("ID_TERMS".into(), "QV5S0 | QV5S1".into()), ("ID_VALID".into(), "QV6S0".into()), ("ID_WALLET".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_id_card().school("Fjord Academy").name("Lina Haddad").number("S0713").lit(true).on_wallet(move || said.set("wallet".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_id_card().school("Fjord Academy").name("Lina Haddad").number("S0713").lit(true).on_wallet(move || said.set("wallet".into()))))
}

#[test]
fn student_id_card_overrides_copy() {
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
