//! 1234 DataSeeder: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{data_seeder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_seeder().tables(vec!["users".into()]).columns(vec!["email".into(), "name".into()]).on_seed(move |e: &ely_nsh_devtools::DataSeederEvent| { let ely_nsh_devtools::DataSeederEvent::Seed(t, r, c) = e; said.set(format!("seed {t} {r} {}", c.len()).into()) }))))
}

#[test]
fn data_seeder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:name").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:START SEEDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seed 0 100 1").unwrap(), "missing {}; on screen: {:?}", "text:said:seed 0 100 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_COLUMNS".into(), "QV0S0".into()), ("DS_FORMAT".into(), "QV1S0 {value}".into()), ("DS_PICK".into(), "QV2S0".into()), ("DS_PROGRESS".into(), "QV3S0".into()), ("DS_ROWS".into(), "QV4S0".into()), ("DS_ROWS_HINT".into(), "QV5S0".into()), ("DS_START".into(), "QV6S0".into()), ("DS_TABLE".into(), "QV7S0".into()), ("DS_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_seeder().tables(vec!["users".into()]).columns(vec!["email".into(), "name".into()]).on_seed(move |e: &ely_nsh_devtools::DataSeederEvent| { let ely_nsh_devtools::DataSeederEvent::Seed(t, r, c) = e; said.set(format!("seed {t} {r} {}", c.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(data_seeder().tables(vec!["users".into()]).columns(vec!["email".into(), "name".into()]).on_seed(move |e: &ely_nsh_devtools::DataSeederEvent| { let ely_nsh_devtools::DataSeederEvent::Seed(t, r, c) = e; said.set(format!("seed {t} {r} {}", c.len()).into()) }))))
}

#[test]
fn data_seeder_overrides_copy() {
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
