//! 1777 CarShareBooking: generated from compose; renders and answers its checks.

use ely_nsh_travel::{car_share_booking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_share_booking().dates("2026-12-12/2026-12-13").on_book(move |v: &String| said.set(format!("book {v}").into())))))
}

#[test]
fn car_share_booking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK CAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 2026-12-12/2026-12-13").unwrap(), "missing {}; on screen: {:?}", "text:said:book 2026-12-12/2026-12-13", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_BOOK".into(), "QV0S0".into()), ("CB_CARS".into(), "QV1S0".into()), ("CB_KEYS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("CB_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("CB_TOTAL".into(), "QV4S0 {price}".into()), ("CB_WEEKDAYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into()), ("CB_WHEN".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_share_booking().dates("2026-12-12/2026-12-13").on_book(move |v: &String| said.set(format!("book {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_share_booking().dates("2026-12-12/2026-12-13").on_book(move |v: &String| said.set(format!("book {v}").into())))))
}

#[test]
fn car_share_booking_overrides_copy() {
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
