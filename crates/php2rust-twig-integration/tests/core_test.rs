//! `Twig\Tests\Extension\CoreTest`: the sandboxed `include()` tests
//! (T003). The templates are the `core_sandboxed_include*` sets of
//! `tests/data/findings_templates.json`, recorded from PHP. Templates are
//! compiled ahead of time, so the security check of a sandboxed include
//! runs when it renders, whether or not the template was loaded before.
//!
//! `core_extension_keeps_the_default_timezone_of_its_first_use` checks
//! T048 against PHP (`getTimezone()` caches the default zone).
//!
//! Upstream: twig/twig tests/Extension/CoreTest.php

use std::rc::Rc;

use php_value::{PhpArray, Value};
use twig::Environment;
use twig::extension::sandbox::SandboxExtension;
use twig::sandbox::SecurityPolicy;

use crate::findings_test::{environment_with, recorded, sets};

/// The environment of `set` with a sandbox extension (not sandboxed
/// globally) and this policy.
fn environment(set: &str, policy: SecurityPolicy) -> Environment {
    let set = sets()
        .into_iter()
        .find(|s| s["name"] == set)
        .unwrap_or_else(|| panic!("the {set} set"));
    environment_with(
        &set,
        vec![Rc::new(SandboxExtension::new(Rc::new(policy), false, None))],
    )
}

/// `new SecurityPolicy(allowedFunctions: ['include'])`.
fn include_only() -> SecurityPolicy {
    SecurityPolicy::new(&[], &[], &[], &[], &["include"], &[])
}

#[test]
fn testSandboxedInclude() {
    let twig = environment("core_sandboxed_include", include_only());

    let error = twig.render(b"index", PhpArray::new()).unwrap_err();
    assert!(error.kind().is_security_error(), "{error}");
}

#[test]
fn testSandboxedIncludeWithPreloadedTemplate() {
    let twig = environment("core_sandboxed_include", include_only());

    twig.load(b"included").unwrap();

    let error = twig.render(b"index", PhpArray::new()).unwrap_err();
    assert!(error.kind().is_security_error(), "{error}");
}

#[test]
fn testSandboxedIncludeResultStaysEscapedWhenAssigned() {
    let twig = environment(
        "core_sandboxed_include_assigned",
        SecurityPolicy::new(&[], &["escape"], &[], &[], &["include"], &[]),
    );
    let mut context = PhpArray::new();
    context.insert("evil", Value::from("<script>"));

    assert_eq!(twig.render(b"index", context).unwrap(), b"[&lt;script&gt;]");
}

/// T048: `CoreExtension::getTimezone()` keeps the default timezone of its
/// first use; a new environment reads the new default (recorded from PHP).
#[test]
fn core_extension_keeps_the_default_timezone_of_its_first_use() {
    let expected = &recorded()["T048"];
    let set = sets()
        .into_iter()
        .find(|s| s["name"] == "timezone_cache")
        .expect("the timezone_cache set");
    let render = |twig: &Environment| {
        String::from_utf8(twig.render(b"t", PhpArray::new()).unwrap()).unwrap()
    };
    let twig = environment_with(&set, Vec::new());
    let first = render(&twig);
    php_date::date_default_timezone_set("Asia/Tokyo");
    let second = render(&twig);
    let other = render(&environment_with(&set, Vec::new()));
    php_date::date_default_timezone_set("UTC");

    assert_eq!(
        [first, second, other],
        [
            expected[0].as_str().unwrap(),
            expected[1].as_str().unwrap(),
            expected[2].as_str().unwrap()
        ]
    );
}
