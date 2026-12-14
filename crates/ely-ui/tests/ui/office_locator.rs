//! 2429 OfficeLocator: generated from compose; renders and answers its checks.

use ely_nsh_gov::{office_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(office_locator().offices(vec!["North Hall".into(), "Harbor Hall".into()]).points(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).addresses(vec!["1 Elm Rd".into(), "8 Quay St".into()]).hours(vec!["09-17".into(), "08-20".into()]).on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn office_locator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Harbor Hall$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^08-20$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^08-20$/i", app.screen().texts());
    app.press("text:GET DIRECTIONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 1").unwrap(), "missing {}; on screen: {:?}", "text:said:go 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OL_GO".into(), "QV0S0".into()), ("OL_HALLS".into(), "QV1S0".into()), ("OL_MAP".into(), "QV2S0".into()), ("OL_NONE".into(), "QV3S0".into()), ("OL_SERIES".into(), "QV4S0 | QV4S1".into()), ("OL_TERMS".into(), "QV5S0 | QV5S1".into()), ("OL_UNITS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(office_locator().offices(vec!["North Hall".into(), "Harbor Hall".into()]).points(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).addresses(vec!["1 Elm Rd".into(), "8 Quay St".into()]).hours(vec!["09-17".into(), "08-20".into()]).on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(office_locator().offices(vec!["North Hall".into(), "Harbor Hall".into()]).points(vec![vec![1.0, 2.0], vec![3.0, 1.0]]).addresses(vec!["1 Elm Rd".into(), "8 Quay St".into()]).hours(vec!["09-17".into(), "08-20".into()]).on_directions(move |i: &u32| said.set(format!("go {i}").into())))))
}

#[test]
fn office_locator_overrides_copy() {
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
