//! 2424 PermitStatus: generated from compose; renders and answers its checks.

use ely_nsh_gov::{permit_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(permit_status().permit("Street vending").number("PV-30418").state(1).left(20).term(365).conditions(vec!["Hours 08-20".into()]).on_renew(move || said.set("renew".into())))))
}

#[test]
fn permit_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Hours 08-20$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Hours 08-20$/i", app.screen().texts());
    assert!(app.screen().matches("text:EXPIRING").unwrap(), "missing {}; on screen: {:?}", "text:EXPIRING", app.screen().texts());
    app.press("text:RENEW PERMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:renew").unwrap(), "missing {}; on screen: {:?}", "text:said:renew", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_CODE".into(), "QV0S0".into()), ("PS_CONDITIONS".into(), "QV1S0".into()), ("PS_FORMAT".into(), "QV2S0 {value}".into()), ("PS_LEFT".into(), "QV3S0".into()), ("PS_NONE".into(), "QV4S0".into()), ("PS_RENEW".into(), "QV5S0".into()), ("PS_STATES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(permit_status().permit("Street vending").number("PV-30418").state(1).left(20).term(365).conditions(vec!["Hours 08-20".into()]).on_renew(move || said.set("renew".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(permit_status().permit("Street vending").number("PV-30418").state(1).left(20).term(365).conditions(vec!["Hours 08-20".into()]).on_renew(move || said.set("renew".into())))))
}

#[test]
fn permit_status_overrides_copy() {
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
