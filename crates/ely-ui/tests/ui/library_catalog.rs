//! 2514 LibraryCatalog: generated from compose; renders and answers its checks.

use ely_nsh_gov::{library_catalog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(library_catalog().titles(vec!["River Town".into(), "Night Bus".into()]).authors(vec!["He Wei".into(), "A. Lund".into()]).details(vec![vec!["2001".into()], vec!["2019".into()]]).free(vec![0, 2]).on_reserve(move |i: &u32| said.set(format!("reserve {i}").into())))))
}

#[test]
fn library_catalog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Night Bus$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^2019$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^2019$/i", app.screen().texts());
    app.press("text:RESERVE COPY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reserve 1").unwrap(), "missing {}; on screen: {:?}", "text:said:reserve 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LC_BOOKS".into(), "QV0S0".into()), ("LC_CLEAR".into(), "QV1S0".into()), ("LC_FIND".into(), "QV2S0".into()), ("LC_FIND_HINT".into(), "QV3S0".into()), ("LC_NONE".into(), "QV4S0".into()), ("LC_RESERVE".into(), "QV5S0".into()), ("LC_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(library_catalog().titles(vec!["River Town".into(), "Night Bus".into()]).authors(vec!["He Wei".into(), "A. Lund".into()]).details(vec![vec!["2001".into()], vec!["2019".into()]]).free(vec![0, 2]).on_reserve(move |i: &u32| said.set(format!("reserve {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(library_catalog().titles(vec!["River Town".into(), "Night Bus".into()]).authors(vec!["He Wei".into(), "A. Lund".into()]).details(vec![vec!["2001".into()], vec!["2019".into()]]).free(vec![0, 2]).on_reserve(move |i: &u32| said.set(format!("reserve {i}").into())))))
}

#[test]
fn library_catalog_overrides_copy() {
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
