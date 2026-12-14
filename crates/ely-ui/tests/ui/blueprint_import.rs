//! 1595 BlueprintImport: generated from compose; renders and answers its checks.

use ely_nsh_home::{blueprint_import};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blueprint_import())))
}

#[test]
fn blueprint_import_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Paste a link to a YAML or JSON blueprint.").unwrap(), "missing {}; on screen: {:?}", "text:Paste a link to a YAML or JSON blueprint.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BI_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("BI_DROP".into(), "QV1S0".into()), ("BI_HINT".into(), "QV2S0".into()), ("BI_PLACEHOLDER".into(), "QV3S0".into()), ("BI_URL".into(), "QV4S0".into()), ("BI_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blueprint_import())))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blueprint_import())))
}

#[test]
fn blueprint_import_overrides_copy() {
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
