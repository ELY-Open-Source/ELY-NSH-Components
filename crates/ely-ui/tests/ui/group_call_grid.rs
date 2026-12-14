//! 1927 GroupCallGrid: generated from compose; renders and answers its checks.

use ely_nsh_social::{group_call_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_call_grid().names(vec!["Mara".into(), "Theo".into()]).on_end(move || said.set("end".into())))))
}

#[test]
fn group_call_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:End").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GC_COUNT".into(), "QV0S0 {n}".into()), ("GC_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 | QV1S7 | QV1S8".into()), ("GC_KEYS_LABEL".into(), "QV2S0".into()), ("GC_LABEL".into(), "QV3S0".into()), ("GC_WORDS".into(), "QV4S0 {name} | QV4S1 {name} | QV4S2 | QV4S3 | QV4S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_call_grid().names(vec!["Mara".into(), "Theo".into()]).on_end(move || said.set("end".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_call_grid().names(vec!["Mara".into(), "Theo".into()]).on_end(move || said.set("end".into())))))
}

#[test]
fn group_call_grid_overrides_copy() {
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
