//! 2513 ParkFacilities: generated from compose; renders and answers its checks.

use ely_nsh_gov::{park_facilities};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(park_facilities().parks(vec!["Riverside Park".into(), "Hill Park".into()]).facilities(vec![vec!["Playground".into()], vec!["Tennis courts".into()]]).hours(vec![vec!["06-22".into()], vec!["08-21".into()]]).on_park(move |i: &u32| said.set(format!("park {i}").into())))))
}

#[test]
fn park_facilities_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Playground$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Playground$/i", app.screen().texts());
    app.press("text:/^Hill Park$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Tennis courts$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Tennis courts$/i", app.screen().texts());
    assert!(app.screen().matches("text:said:park 1").unwrap(), "missing {}; on screen: {:?}", "text:said:park 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_FACILITIES".into(), "QV0S0".into()), ("PF_NONE".into(), "QV1S0".into()), ("PF_NO_PHOTO".into(), "QV2S0".into()), ("PF_PARKS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(park_facilities().parks(vec!["Riverside Park".into(), "Hill Park".into()]).facilities(vec![vec!["Playground".into()], vec!["Tennis courts".into()]]).hours(vec![vec!["06-22".into()], vec!["08-21".into()]]).on_park(move |i: &u32| said.set(format!("park {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(park_facilities().parks(vec!["Riverside Park".into(), "Hill Park".into()]).facilities(vec![vec!["Playground".into()], vec!["Tennis courts".into()]]).hours(vec![vec!["06-22".into()], vec!["08-21".into()]]).on_park(move |i: &u32| said.set(format!("park {i}").into())))))
}

#[test]
fn park_facilities_overrides_copy() {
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
