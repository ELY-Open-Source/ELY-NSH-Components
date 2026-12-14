//! 0597 ProductSpecsTable: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{product_specs_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_specs_table().groups(vec!["POWER".into(), "SIZE".into()]).counts(vec![1, 1]).terms(vec!["WATTS".into(), "HEIGHT".into()]).details(vec!["9 W".into(), "42 cm".into()])))
}

#[test]
fn product_specs_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:9 W").unwrap(), "missing {}; on screen: {:?}", "text:9 W", app.screen().texts());
    app.press("text:SIZE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:42 cm").unwrap(), "missing {}; on screen: {:?}", "text:42 cm", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_GROUPS".into(), "QV0S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_specs_table().groups(vec!["POWER".into(), "SIZE".into()]).counts(vec![1, 1]).terms(vec!["WATTS".into(), "HEIGHT".into()]).details(vec!["9 W".into(), "42 cm".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_specs_table().groups(vec!["POWER".into(), "SIZE".into()]).counts(vec![1, 1]).terms(vec!["WATTS".into(), "HEIGHT".into()]).details(vec!["9 W".into(), "42 cm".into()])))
}

#[test]
fn product_specs_table_overrides_copy() {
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
