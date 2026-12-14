//! 2315 CrewLocations: generated from compose; renders and answers its checks.

use ely_nsh_energy::{crew_locations};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crew_locations().crews(vec!["Crew 7".into()]).statuses(vec![1]).places(vec!["Elm St".into()]).jobs(vec!["OT-4471".into()]).etas(vec!["12 min".into()]).on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[test]
fn crew_locations_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Elm St").unwrap(), "missing {}; on screen: {:?}", "text:Elm St", app.screen().texts());
    app.press("text:12 min").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CR_EMPTY".into(), "QV1S0".into()), ("CR_SORT".into(), "QV2S0 {column}".into()), ("CR_TABLE".into(), "QV3S0".into()), ("CR_TITLE".into(), "QV4S0".into()), ("CR_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crew_locations().crews(vec!["Crew 7".into()]).statuses(vec![1]).places(vec!["Elm St".into()]).jobs(vec!["OT-4471".into()]).etas(vec!["12 min".into()]).on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crew_locations().crews(vec!["Crew 7".into()]).statuses(vec![1]).places(vec!["Elm St".into()]).jobs(vec!["OT-4471".into()]).etas(vec!["12 min".into()]).on_send(move |i: &u32| said.set(format!("send {i}").into())))))
}

#[test]
fn crew_locations_overrides_copy() {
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
