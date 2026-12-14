//! 1793 HotelSearch: generated from compose; renders and answers its checks.

use ely_nsh_travel::{hotel_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotel_search().recent(vec!["Lisbon".into()]))))
}

#[test]
fn hotel_search_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/lisbon/i").unwrap(), "missing {}; on screen: {:?}", "text:/lisbon/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HS_CLEAR".into(), "QV0S0".into()), ("HS_KEYS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("HS_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("HS_PLACEHOLDER".into(), "QV3S0".into()), ("HS_RECENT".into(), "QV4S0".into()), ("HS_SCOPE".into(), "QV5S0".into()), ("HS_SCOPES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("HS_STARS".into(), "QV7S0".into()), ("HS_STAR_LIST".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("HS_STAY".into(), "QV9S0".into()), ("HS_SUBMIT".into(), "QV10S0".into()), ("HS_WEEKDAYS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 | QV11S4 | QV11S5 | QV11S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotel_search().recent(vec!["Lisbon".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotel_search().recent(vec!["Lisbon".into()]))))
}

#[test]
fn hotel_search_overrides_copy() {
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
