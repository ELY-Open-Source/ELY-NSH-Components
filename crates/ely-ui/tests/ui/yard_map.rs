//! 0770 YardMap: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{yard_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yard_map().slots(vec!["Y-01".into(), "Y-02".into()]).trailers(vec!["TRL 448".into(), "".into()]).on_select(move |i: &u32| said.set(format!("slot {i}").into()))))
}

#[test]
fn yard_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRL 448").unwrap(), "missing {}; on screen: {:?}", "text:TRL 448", app.screen().texts());
    app.press("text:Y-02").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:slot 1").unwrap(), "missing {}; on screen: {:?}", "text:said:slot 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("YM_EMPTY".into(), "QV0S0".into()), ("YM_FREE".into(), "QV1S0".into()), ("YM_HINT".into(), "QV2S0".into()), ("YM_LABEL".into(), "QV3S0".into()), ("YM_PICKED".into(), "QV4S0 {slot}".into()), ("YM_SLOTS".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yard_map().slots(vec!["Y-01".into(), "Y-02".into()]).trailers(vec!["TRL 448".into(), "".into()]).on_select(move |i: &u32| said.set(format!("slot {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yard_map().slots(vec!["Y-01".into(), "Y-02".into()]).trailers(vec!["TRL 448".into(), "".into()]).on_select(move |i: &u32| said.set(format!("slot {i}").into()))))
}

#[test]
fn yard_map_overrides_copy() {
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
