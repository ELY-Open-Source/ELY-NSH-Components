//! 2410 RightOfWayPatrol: generated from compose; renders and answers its checks.

use ely_nsh_energy::{RightOfWayPatrolEvent, right_of_way_patrol};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(right_of_way_patrol().on_file(move |e: &RightOfWayPatrolEvent| { let RightOfWayPatrolEvent::File(f, _) = e; said.set(format!("file {}", f.len()).into()) }))))
}

#[test]
fn right_of_way_patrol_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Encroachment").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:FILE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:file 1").unwrap(), "missing {}; on screen: {:?}", "text:said:file 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RW_FILE".into(), "QV0S0".into()), ("RW_FINDINGS".into(), "QV1S0".into()), ("RW_GALLERY".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("RW_ITEMS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("RW_NOTES".into(), "QV4S0".into()), ("RW_NOTES_HINT".into(), "QV5S0".into()), ("RW_PHOTOS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(right_of_way_patrol().on_file(move |e: &RightOfWayPatrolEvent| { let RightOfWayPatrolEvent::File(f, _) = e; said.set(format!("file {}", f.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(right_of_way_patrol().on_file(move |e: &RightOfWayPatrolEvent| { let RightOfWayPatrolEvent::File(f, _) = e; said.set(format!("file {}", f.len()).into()) }))))
}

#[test]
fn right_of_way_patrol_overrides_copy() {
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
