//! 0723 BinLocationGrid: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{bin_location_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bin_location_grid().aisles(vec!["A".into(), "B".into()]).bins(vec![vec!["A-01".into(), "A-02".into()], vec!["B-01".into()]]).contents(vec![vec!["LAMP × 12".into(), "".into()], vec!["".into()]])))
}

#[test]
fn bin_location_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:A-01").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:LAMP × 12").unwrap(), "missing {}; on screen: {:?}", "text:LAMP × 12", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BG_AISLES".into(), "QV0S0".into()), ("BG_EMPTY".into(), "QV1S0".into()), ("BG_HINT".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bin_location_grid().aisles(vec!["A".into(), "B".into()]).bins(vec![vec!["A-01".into(), "A-02".into()], vec!["B-01".into()]]).contents(vec![vec!["LAMP × 12".into(), "".into()], vec!["".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bin_location_grid().aisles(vec!["A".into(), "B".into()]).bins(vec![vec!["A-01".into(), "A-02".into()], vec!["B-01".into()]]).contents(vec![vec!["LAMP × 12".into(), "".into()], vec!["".into()]])))
}

#[test]
fn bin_location_grid_overrides_copy() {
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
