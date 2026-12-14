//! 0832 EmergencyContactCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{emergency_contact_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(emergency_contact_card().name("Ola Lie").relation("Husband").phone("+47 912 34 567").on_edit(move || said.set("edit".into()))))
}

#[test]
fn emergency_contact_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT CONTACT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_EDIT".into(), "QV0S0".into()), ("EC_STATS".into(), "QV1S0".into()), ("EC_TITLE".into(), "QV2S0".into()), ("EC_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(emergency_contact_card().name("Ola Lie").relation("Husband").phone("+47 912 34 567").on_edit(move || said.set("edit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(emergency_contact_card().name("Ola Lie").relation("Husband").phone("+47 912 34 567").on_edit(move || said.set("edit".into()))))
}

#[test]
fn emergency_contact_card_overrides_copy() {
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
