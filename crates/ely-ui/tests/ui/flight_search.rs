//! 1786 FlightSearch: generated from compose; renders and answers its checks.

use ely_nsh_travel::{flight_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flight_search().airports(vec!["LHR".into(), "JFK".into()]).on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn flight_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Swap origin and destination/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SEARCH FLIGHTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search JFK > LHR").unwrap(), "missing {}; on screen: {:?}", "text:said:search JFK > LHR", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FS_CABIN".into(), "QV0S0".into()), ("FS_CABINS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("FS_CABIN_KEY".into(), "QV2S0".into()), ("FS_CHECKED".into(), "QV3S0 {item}".into()), ("FS_DATES".into(), "QV4S0".into()), ("FS_FROM".into(), "QV5S0".into()), ("FS_FROM_HINT".into(), "QV6S0".into()), ("FS_KEYS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("FS_MONTHS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4 | QV8S5 | QV8S6 | QV8S7 | QV8S8 | QV8S9 | QV8S10 | QV8S11".into()), ("FS_NONE".into(), "QV9S0".into()), ("FS_PEOPLE".into(), "QV10S0".into()), ("FS_SEARCH".into(), "QV11S0".into()), ("FS_SWAP".into(), "QV12S0".into()), ("FS_TITLE".into(), "QV13S0".into()), ("FS_TO".into(), "QV14S0".into()), ("FS_TO_HINT".into(), "QV15S0".into()), ("FS_TRAVELLERS".into(), "QV16S0".into()), ("FS_TRIP".into(), "QV17S0".into()), ("FS_TRIPS".into(), "QV18S0 | QV18S1 | QV18S2".into()), ("FS_WEEKDAYS".into(), "QV19S0 | QV19S1 | QV19S2 | QV19S3 | QV19S4 | QV19S5 | QV19S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flight_search().airports(vec!["LHR".into(), "JFK".into()]).on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flight_search().airports(vec!["LHR".into(), "JFK".into()]).on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn flight_search_overrides_copy() {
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
