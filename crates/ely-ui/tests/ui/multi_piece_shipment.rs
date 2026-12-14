//! 0713 MultiPieceShipment: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{multi_piece_shipment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_piece_shipment().rows(vec![vec!["1/2".into(), "4 KG".into(), "DELIVERED".into()], vec!["2/2".into(), "6 KG".into(), "IN TRANSIT".into()]]).delivered(1).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn multi_piece_shipment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2/2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MP_ARRIVED".into(), "QV0S0".into()), ("MP_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("MP_EMPTY".into(), "QV2S0".into()), ("MP_FORMAT".into(), "QV3S0 {value}".into()), ("MP_PIECES".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_piece_shipment().rows(vec![vec!["1/2".into(), "4 KG".into(), "DELIVERED".into()], vec!["2/2".into(), "6 KG".into(), "IN TRANSIT".into()]]).delivered(1).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_piece_shipment().rows(vec![vec!["1/2".into(), "4 KG".into(), "DELIVERED".into()], vec!["2/2".into(), "6 KG".into(), "IN TRANSIT".into()]]).delivered(1).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn multi_piece_shipment_overrides_copy() {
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
