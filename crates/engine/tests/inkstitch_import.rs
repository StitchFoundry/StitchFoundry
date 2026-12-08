//! S1 (issue 292): Ink/Stitch designs import with their stitching as the public docs describe.
//! The samples are original test data in `crates/embroidery/tests/data/inkstitch/`. Counts have a
//! 3 percent tolerance; thread colours and sewing order are exact.
// Integration tests: unwrapping and panicking on failure is fine here (AGENTS.md › Robustness).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use serde_json::json;
use vectorcraft_engine::Session;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../embroidery/tests/data/inkstitch");

/// What a design sews: stitch count, thread colours, and the names of its objects in sewing order.
fn sewn(s: &mut Session) -> (usize, Vec<String>, Vec<String>) {
    let plan = s.embroidery_plan().expect("a stitch plan");
    let mut names = Vec::new();
    for id in &plan.nodes {
        names.push(s.doc().unwrap().doc.node(*id).and_then(|n| n.name.clone()).unwrap_or_default());
    }
    let colours = plan.pattern().threads.iter().map(|t| format!("{t:?}")).collect();
    (plan.pattern().stitch_count(), colours, names)
}

fn open_text(s: &mut Session, name: &str, svg: &str) {
    let path = std::env::temp_dir().join(format!("inkstitch-s1-{}-{name}", std::process::id()));
    std::fs::write(&path, svg).unwrap();
    let r = s.execute("document.open", &json!({"path": path.to_string_lossy()}));
    let _ = std::fs::remove_file(&path);
    r.unwrap();
}

fn check(file: &str, count: usize, colours: usize, order: &[&str]) {
    let svg = std::fs::read_to_string(format!("{DIR}/{file}")).unwrap();
    let mut s = Session::new();
    open_text(&mut s, file, &svg);
    let (n, threads, names) = sewn(&mut s);
    eprintln!("{file}: {n} {} {names:?}", threads.len());
    let slack = (count as f64 * 0.03).ceil() as usize;
    assert!(n.abs_diff(count) <= slack, "{file}: {n} stitches, expected {count} ± {slack}");
    assert_eq!(threads.len(), colours, "{file}: colours");
    assert_eq!(names, order, "{file}: sewing order");
}

#[test]
fn satin_columns() {
    check("satin_columns.svg", 481, 1, &["col1", "col2", "col3"]);
}

#[test]
fn fill_with_underlay() {
    check("fill_underlay.svg", 993, 1, &["block"]);
}

#[test]
fn running_outline() {
    check("running_outline.svg", 61, 1, &["outline"]);
}

#[test]
fn mixed_groups() {
    // `stop_after` is not read yet (S3), so the design has no stop
    check("mixed_groups.svg", 1700, 2, &["red-fill", "red-run", "blue-fill", "blue-satin"]);
}

#[test]
fn strange_inkstitch_attributes_do_not_panic() {
    let ns = r#"xmlns:inkstitch="http://inkstitch.org/namespace""#;
    let cases = [
        // unknown, extra, empty and garbage attributes
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" {ns} viewBox="0 0 50 50" width="50mm" height="50mm"><path d="M5 5 H45 V45 H5 Z" style="fill:#000" inkstitch:angle="banana" inkstitch:row_spacing_mm="1e999" inkstitch:max_stitch_length_mm="-5" inkstitch:staggers="NaN" inkstitch:made_up="x" inkstitch:="" inkstitch:fill_method="???" inkstitch:repeats="99999999999"/><path d="M5 5 L45 45" style="fill:none;stroke:#000;stroke-dasharray:1,1" inkstitch:running_stitch_length_mm="0" inkstitch:bean_stitch_repeats="-1" inkstitch:satin_column="true" inkstitch:pull_compensation_mm="x y"/></svg>"##),
        // the namespace is never declared
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 50 50" width="50mm" height="50mm"><path d="M5 5 H45 V45 H5 Z" style="fill:#000" inkstitch:angle="30" inkstitch:satin_column="true"/></svg>"##.to_string(),
    ];
    for (i, svg) in cases.iter().enumerate() {
        let mut s = Session::new();
        let path = std::env::temp_dir().join(format!("inkstitch-s1-odd-{}-{i}.svg", std::process::id()));
        std::fs::write(&path, svg).unwrap();
        // a file may be refused with an error, but never aborts
        let _ = s.execute("document.open", &json!({"path": path.to_string_lossy()}));
        let _ = std::fs::remove_file(&path);
        if let Some(plan) = s.embroidery_plan() {
            let _ = plan.pattern().stitch_count();
        }
    }
}
