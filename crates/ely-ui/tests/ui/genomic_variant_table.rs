//! 0890 GenomicVariantTable: generated from compose; renders and answers its checks.

use ely_nsh_medical::{genomic_variant_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(genomic_variant_table().rows(vec![vec!["BRCA2".into(), "c.5946delT".into(), "Het".into(), "Pathogenic".into()]])))
}

#[test]
fn genomic_variant_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:c.5946delT").unwrap(), "missing {}; on screen: {:?}", "text:c.5946delT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GV_CLASS".into(), "QV0S0".into()), ("GV_CLASSES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("GV_CLEAR".into(), "QV2S0".into()), ("GV_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("GV_EMPTY".into(), "QV4S0".into()), ("GV_GENE".into(), "QV5S0".into()), ("GV_LABEL".into(), "QV6S0".into()), ("GV_PLACEHOLDER".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(genomic_variant_table().rows(vec![vec!["BRCA2".into(), "c.5946delT".into(), "Het".into(), "Pathogenic".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(genomic_variant_table().rows(vec![vec!["BRCA2".into(), "c.5946delT".into(), "Het".into(), "Pathogenic".into()]])))
}

#[test]
fn genomic_variant_table_overrides_copy() {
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
