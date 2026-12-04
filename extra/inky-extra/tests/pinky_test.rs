//! lorenzo/pinky's tests (`ComponentsTest`, `GridTest`, `EncodingTest`)
//! and edge inputs, against what PHP produced: `loadTemplateString()` then `saveHTML()`
//! ("parsed"), and `transformString()` then `saveHTML()` ("output").
//!
//! Upstream: lorenzo/pinky tests/ComponentsTest.php tests/GridTest.php tests/EncodingTest.php

use php_dom_html as html;
use serde_json::Value as Json;
use twig_inky_extra::pinky;

use crate::{bytes, data};

fn show(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Each case's differences from PHP.
fn differences(cases: &[Json], id: impl Fn(usize, &Json) -> String) -> Vec<String> {
    let mut failures = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        let source = bytes(&case["source"]);
        let (parsed, output) = match pinky::load_template_string(&source) {
            Ok(doc) => (
                html::save_html(&doc, true).unwrap(),
                html::save_html(&pinky::transform_dom(&doc), false).unwrap(),
            ),
            Err(_) => (b"error".to_vec(), b"error".to_vec()),
        };
        for (what, got) in [("parsed", parsed), ("output", output)] {
            let Some(expected) = case.get(what) else {
                continue;
            };
            let expected = bytes(expected);
            if got != expected {
                failures.push(format!(
                    "{} {what}
  source:   {:?}
  expected: {:?}
  got:      {:?}",
                    id(i, case),
                    show(&source),
                    show(&expected),
                    show(&got)
                ));
            }
        }
    }
    failures
}

#[test]
fn pinky_tests() {
    let data = data();
    let failures = differences(data["pinky"].as_array().unwrap(), |_, c| {
        c["test"].as_str().unwrap().to_owned()
    });
    assert!(
        failures.is_empty(),
        "{} failures:
{}",
        failures.len(),
        failures.join(
            "
"
        )
    );
}

#[test]
fn edge_inputs() {
    let data = data();
    let failures = differences(data["inputs"].as_array().unwrap(), |i, _| {
        format!("input #{i}")
    });
    assert!(
        failures.is_empty(),
        "{} failures:
{}",
        failures.len(),
        failures.join(
            "
"
        )
    );
}
