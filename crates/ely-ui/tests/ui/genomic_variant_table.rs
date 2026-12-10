//! 0890 GenomicVariantTable: generated from compose; renders and answers its checks.

use ely_medical::{genomic_variant_table};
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
