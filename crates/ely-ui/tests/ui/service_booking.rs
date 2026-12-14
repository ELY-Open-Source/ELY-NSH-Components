//! 1716 ServiceBooking: generated from compose; renders and answers its checks.

use ely_nsh_car::{service_booking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_booking().date("2026-05-14").on_book(move |e: &ely_nsh_car::ServiceBookingEvent| { let ely_nsh_car::ServiceBookingEvent::Book(_, d, _) = e; said.set(format!("book {d}").into()) }))))
}

#[test]
fn service_booking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK SERVICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 2026-05-14").unwrap(), "missing {}; on screen: {:?}", "text:said:book 2026-05-14", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_BODY".into(), "QV0S0".into()), ("SB_BOOK".into(), "QV1S0".into()), ("SB_CENTRE".into(), "QV2S0".into()), ("SB_DAY".into(), "QV3S0".into()), ("SB_JOBS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("SB_KEYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("SB_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("SB_PICK".into(), "QV7S0".into()), ("SB_TITLE".into(), "QV8S0".into()), ("SB_WEEKDAYS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6".into()), ("SB_WORK".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_booking().date("2026-05-14").on_book(move |e: &ely_nsh_car::ServiceBookingEvent| { let ely_nsh_car::ServiceBookingEvent::Book(_, d, _) = e; said.set(format!("book {d}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_booking().date("2026-05-14").on_book(move |e: &ely_nsh_car::ServiceBookingEvent| { let ely_nsh_car::ServiceBookingEvent::Book(_, d, _) = e; said.set(format!("book {d}").into()) }))))
}

#[test]
fn service_booking_overrides_copy() {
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
