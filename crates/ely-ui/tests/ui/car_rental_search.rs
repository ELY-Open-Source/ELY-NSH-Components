//! 1800 CarRentalSearch: generated from compose; renders and answers its checks.

use ely_nsh_travel::{car_rental_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_rental_search().place("Faro Airport").on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn car_rental_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEARCH CARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:search Faro Airport").unwrap(), "missing {}; on screen: {:?}", "text:said:search Faro Airport", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_AGE".into(), "QV0S0".into()), ("CS_AGE_HINT".into(), "QV1S0".into()), ("CS_CLEAR".into(), "QV2S0".into()), ("CS_DROPOFF".into(), "QV3S0".into()), ("CS_KEYS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CS_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("CS_NOTE".into(), "QV6S0".into()), ("CS_OFF".into(), "QV7S0".into()), ("CS_ON".into(), "QV8S0".into()), ("CS_PICKUP".into(), "QV9S0".into()), ("CS_PLACE".into(), "QV10S0".into()), ("CS_PLACE_HINT".into(), "QV11S0".into()), ("CS_SAME".into(), "QV12S0".into()), ("CS_SEARCH".into(), "QV13S0".into()), ("CS_TITLE".into(), "QV14S0".into()), ("CS_WEEKDAYS".into(), "QV15S0 | QV15S1 | QV15S2 | QV15S3 | QV15S4 | QV15S5 | QV15S6".into()), ("CS_YEARS".into(), "QV16S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_rental_search().place("Faro Airport").on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_rental_search().place("Faro Airport").on_search(move |v: &String| said.set(format!("search {v}").into())))))
}

#[test]
fn car_rental_search_overrides_copy() {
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
