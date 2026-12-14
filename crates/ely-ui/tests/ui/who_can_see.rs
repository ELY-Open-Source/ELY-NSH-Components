//! 1939 WhoCanSee: generated from compose; renders and answers its checks.

use ely_nsh_social::{who_can_see};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(who_can_see().on_change(move |i: &u32| said.set(format!("audience {i}").into())))))
}

#[test]
fn who_can_see_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ONLY ME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:audience 3").unwrap(), "missing {}; on screen: {:?}", "text:said:audience 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WC_ADD".into(), "QV0S0".into()), ("WC_AUDIENCES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("WC_FIND".into(), "QV2S0".into()), ("WC_HINTS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("WC_LABEL".into(), "QV4S0".into()), ("WC_NOTE".into(), "QV5S0".into()), ("WC_PEOPLE".into(), "QV6S0".into()), ("WC_REMOVE".into(), "QV7S0 {tag}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(who_can_see().on_change(move |i: &u32| said.set(format!("audience {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(who_can_see().on_change(move |i: &u32| said.set(format!("audience {i}").into())))))
}

#[test]
fn who_can_see_overrides_copy() {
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
