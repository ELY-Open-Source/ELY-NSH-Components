//! 1218 EndpointList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{endpoint_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(endpoint_list().tags(vec!["Users".into(), "Orders".into()]).owners(vec![1, 0]).methods(vec![1, 0]).paths(vec!["/orders".into(), "/users".into()]).on_select(move |i: &u32| said.set(format!("ep {i}").into())))))
}

#[test]
fn endpoint_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/orders$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ep 0").unwrap(), "missing {}; on screen: {:?}", "text:said:ep 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AB_METHODS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("EL_CLEAR".into(), "QV1S0".into()), ("EL_COUNT".into(), "QV2S0 {n}".into()), ("EL_FIND".into(), "QV3S0".into()), ("EL_FIND_HINT".into(), "QV4S0".into()), ("EL_LABEL".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(endpoint_list().tags(vec!["Users".into(), "Orders".into()]).owners(vec![1, 0]).methods(vec![1, 0]).paths(vec!["/orders".into(), "/users".into()]).on_select(move |i: &u32| said.set(format!("ep {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(endpoint_list().tags(vec!["Users".into(), "Orders".into()]).owners(vec![1, 0]).methods(vec![1, 0]).paths(vec!["/orders".into(), "/users".into()]).on_select(move |i: &u32| said.set(format!("ep {i}").into())))))
}

#[test]
fn endpoint_list_overrides_copy() {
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
