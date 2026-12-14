//! 2433 DistrictMap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{district_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(district_map().districts(vec!["Old Town".into(), "Riverside".into()]).centres(vec![vec![1.0, 1.0], vec![4.0, 2.0]]).figures(vec![vec!["210k".into()], vec!["340k".into()]]).on_select(move |i: &u32| said.set(format!("district {i}").into())))))
}

#[test]
fn district_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^210k$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^210k$/i", app.screen().texts());
    app.press("text:/^Riverside$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^340k$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^340k$/i", app.screen().texts());
    assert!(app.screen().matches("text:said:district 1").unwrap(), "missing {}; on screen: {:?}", "text:said:district 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DM_DISTRICTS".into(), "QV0S0".into()), ("DM_FIGURES".into(), "QV1S0".into()), ("DM_MAP".into(), "QV2S0".into()), ("DM_SERIES".into(), "QV3S0 | QV3S1".into()), ("DM_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("DM_UNITS".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(district_map().districts(vec!["Old Town".into(), "Riverside".into()]).centres(vec![vec![1.0, 1.0], vec![4.0, 2.0]]).figures(vec![vec!["210k".into()], vec!["340k".into()]]).on_select(move |i: &u32| said.set(format!("district {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(district_map().districts(vec!["Old Town".into(), "Riverside".into()]).centres(vec![vec![1.0, 1.0], vec![4.0, 2.0]]).figures(vec![vec!["210k".into()], vec!["340k".into()]]).on_select(move |i: &u32| said.set(format!("district {i}").into())))))
}

#[test]
fn district_map_overrides_copy() {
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
