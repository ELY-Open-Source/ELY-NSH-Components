//! 0756 KitAssembly: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{kit_assembly};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kit_assembly().kit("DESK SET").parts(vec!["LAMP".into(), "MAT".into()]).need(vec![1.0, 2.0]).have(vec![9.0, 10.0]).on_build(move |n: &f64| said.set(format!("build {n}").into()))))
}

#[test]
fn kit_assembly_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Max buildable 5 kits").unwrap(), "missing {}; on screen: {:?}", "label:Max buildable 5 kits", app.screen().texts());
    app.press("text:ASSEMBLE KITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:build 1").unwrap(), "missing {}; on screen: {:?}", "text:said:build 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KA_BUILD".into(), "QV0S0".into()), ("KA_EMPTY".into(), "QV1S0".into()), ("KA_GO".into(), "QV2S0".into()), ("KA_LINE".into(), "QV3S0 {need} {have}".into()), ("KA_MOST".into(), "QV4S0".into()), ("KA_PARTS".into(), "QV5S0".into()), ("KA_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kit_assembly().kit("DESK SET").parts(vec!["LAMP".into(), "MAT".into()]).need(vec![1.0, 2.0]).have(vec![9.0, 10.0]).on_build(move |n: &f64| said.set(format!("build {n}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kit_assembly().kit("DESK SET").parts(vec!["LAMP".into(), "MAT".into()]).need(vec![1.0, 2.0]).have(vec![9.0, 10.0]).on_build(move |n: &f64| said.set(format!("build {n}").into()))))
}

#[test]
fn kit_assembly_overrides_copy() {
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
