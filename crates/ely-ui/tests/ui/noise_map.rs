//! 2444 NoiseMap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{noise_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_map().sites(vec!["School".into(), "Market".into()]).levels(vec![48.0, 71.0]).history(vec![vec![40.0], vec![70.0]]).hours(vec!["08".into()]).limit(65.0).on_site(move |i: &u32| said.set(format!("site {i}").into())))))
}

#[test]
fn noise_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Market$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Market$/i", app.screen().texts());
    app.press("text:/^Market$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:site 1").unwrap(), "missing {}; on screen: {:?}", "text:said:site 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NM_DAY".into(), "QV0S0".into()), ("NM_NOW".into(), "QV1S0".into()), ("NM_READOUT".into(), "QV2S0 {db}".into()), ("NM_SERIES".into(), "QV3S0 | QV3S1".into()), ("NM_SITES".into(), "QV4S0".into()), ("NM_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_map().sites(vec!["School".into(), "Market".into()]).levels(vec![48.0, 71.0]).history(vec![vec![40.0], vec![70.0]]).hours(vec!["08".into()]).limit(65.0).on_site(move |i: &u32| said.set(format!("site {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(noise_map().sites(vec!["School".into(), "Market".into()]).levels(vec![48.0, 71.0]).history(vec![vec![40.0], vec![70.0]]).hours(vec!["08".into()]).limit(65.0).on_site(move |i: &u32| said.set(format!("site {i}").into())))))
}

#[test]
fn noise_map_overrides_copy() {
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
