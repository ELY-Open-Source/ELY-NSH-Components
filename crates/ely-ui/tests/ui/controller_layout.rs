//! 2099 ControllerLayout: generated from compose; renders and answers its checks.

use ely_nsh_game::{controller_layout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(controller_layout().schemes(vec!["Default".into(), "Swap".into()]).actions(vec![vec!["Jump".into()], vec!["Dodge".into()]]).on_scheme(move |i: &u32| said.set(format!("scheme {i}").into())))))
}

#[test]
fn controller_layout_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SWAP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scheme 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scheme 1", app.screen().texts());
    assert!(app.screen().matches("text:Dodge").unwrap(), "missing {}; on screen: {:?}", "text:Dodge", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PD_BUTTONS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("PD_LEVEL".into(), "QV1S0 {value}".into()), ("PD_SCHEME".into(), "QV2S0".into()), ("PD_SENSITIVITY".into(), "QV3S0".into()), ("PD_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(controller_layout().schemes(vec!["Default".into(), "Swap".into()]).actions(vec![vec!["Jump".into()], vec!["Dodge".into()]]).on_scheme(move |i: &u32| said.set(format!("scheme {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(controller_layout().schemes(vec!["Default".into(), "Swap".into()]).actions(vec![vec!["Jump".into()], vec!["Dodge".into()]]).on_scheme(move |i: &u32| said.set(format!("scheme {i}").into())))))
}

#[test]
fn controller_layout_overrides_copy() {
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
