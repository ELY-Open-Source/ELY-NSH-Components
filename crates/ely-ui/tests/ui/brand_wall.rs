//! 0616 BrandWall: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{brand_wall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(brand_wall().brands(vec!["NORD".into(), "FJELL".into()])))
}

#[test]
fn brand_wall_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:NORD").unwrap(), "missing {}; on screen: {:?}", "label:NORD", app.screen().texts());
    assert!(app.screen().matches("label:FJELL").unwrap(), "missing {}; on screen: {:?}", "label:FJELL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BW_CLEAR".into(), "QV0S0".into()), ("BW_NONE".into(), "QV1S0".into()), ("BW_NONE_BODY".into(), "QV2S0".into()), ("BW_PLACEHOLDER".into(), "QV3S0".into()), ("BW_SEARCH".into(), "QV4S0".into()), ("BW_SHOP".into(), "QV5S0 {brand}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(brand_wall().brands(vec!["NORD".into(), "FJELL".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(brand_wall().brands(vec!["NORD".into(), "FJELL".into()])))
}

#[test]
fn brand_wall_overrides_copy() {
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
