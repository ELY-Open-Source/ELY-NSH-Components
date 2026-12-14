//! 1174 LabelManager: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{label_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_manager().names(vec!["bug".into(), "docs".into()]).on_remove(move |i: &u32| said.set(format!("remove {i}").into()))))
}

#[test]
fn label_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/docs$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove 1").unwrap(), "missing {}; on screen: {:?}", "text:said:remove 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LM_ADD".into(), "QV0S0".into()), ("LM_COLOR".into(), "QV1S0".into()), ("LM_HINT".into(), "QV2S0".into()), ("LM_LABEL".into(), "QV3S0".into()), ("LM_NOTE".into(), "QV4S0".into()), ("LM_REMOVE".into(), "QV5S0 {tag}".into()), ("LM_SWATCHES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_manager().names(vec!["bug".into(), "docs".into()]).on_remove(move |i: &u32| said.set(format!("remove {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(label_manager().names(vec!["bug".into(), "docs".into()]).on_remove(move |i: &u32| said.set(format!("remove {i}").into()))))
}

#[test]
fn label_manager_overrides_copy() {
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
