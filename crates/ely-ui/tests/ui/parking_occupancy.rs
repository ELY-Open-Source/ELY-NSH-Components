//! 2476 ParkingOccupancy: generated from compose; renders and answers its checks.

use ely_nsh_gov::{parking_occupancy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_occupancy().lots(vec!["Station P1".into()]).free(vec![42]).total(vec![300]).on_select(move |i: &u32| said.set(format!("lot {i}").into())))))
}

#[test]
fn parking_occupancy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Station P1$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lot 0").unwrap(), "missing {}; on screen: {:?}", "text:said:lot 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PO_FORMAT".into(), "QV0S0 {value}".into()), ("PO_FREE".into(), "QV1S0".into()), ("PO_FULL".into(), "QV2S0".into()), ("PO_LINE".into(), "QV3S0 {free} {total}".into()), ("PO_LOTS".into(), "QV4S0".into()), ("PO_NONE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_occupancy().lots(vec!["Station P1".into()]).free(vec![42]).total(vec![300]).on_select(move |i: &u32| said.set(format!("lot {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_occupancy().lots(vec!["Station P1".into()]).free(vec![42]).total(vec![300]).on_select(move |i: &u32| said.set(format!("lot {i}").into())))))
}

#[test]
fn parking_occupancy_overrides_copy() {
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
