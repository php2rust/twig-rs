//! EnvironmentTest.php at twig/twig 8c737079b726af72ff8ef3c595be9f6a810ea1ef:
//! the methods that need compiled templates (the `environment_*` sets of
//! `tests/data/findings_templates.json`, which real Twig renders into
//! `tests/data/findings.json`). PHPUnit's mock loader, which gives an
//! empty source for any name, is the `index` template of the set. Names
//! and assertions are PHPUnit's.
//!
//! Upstream: twig/twig tests/EnvironmentTest.php

use std::cell::Cell;
use std::rc::Rc;

use php_value::{Key, PhpArray, Value};
use twig::extension::Extension;
use twig::{Environment, ErrorKind};

use crate::findings_test::{environment_with, sets};

fn twig(extensions: Vec<Rc<dyn Extension>>) -> Environment {
    let set = sets()
        .into_iter()
        .find(|s| s["name"] == "environment_globals")
        .expect("the environment_globals set");
    environment_with(&set, extensions)
}

fn new_twig() -> Environment {
    twig(Vec::new())
}

fn global(twig: &Environment, name: &str) -> Option<Value> {
    twig.globals()
        .get(&Key::from_bytes(name.as_bytes()))
        .cloned()
}

/// `addGlobal('bar', 'bar')` fails with a `LogicException`, and `bar` is
/// not a global.
fn assert_cannot_add_bar(twig: &Environment) {
    let error = twig
        .add_global("bar", Value::from("bar"))
        .expect_err("a LogicException");
    assert_eq!(error.kind(), ErrorKind::Logic);
    assert_eq!(global(twig, "bar"), None);
}

#[test]
fn testGlobals() {
    // globals can be added after calling getGlobals
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.add_global("foo", Value::from("bar")).unwrap();
    assert_eq!(global(&twig, "foo"), Some(Value::from("bar")));

    // globals can be modified after a template has been loaded
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.load(b"index").unwrap();
    twig.add_global("foo", Value::from("bar")).unwrap();
    assert_eq!(global(&twig, "foo"), Some(Value::from("bar")));

    // globals can be modified after extensions init
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.function_names();
    twig.add_global("foo", Value::from("bar")).unwrap();
    assert_eq!(global(&twig, "foo"), Some(Value::from("bar")));

    // globals can be modified after extensions and a template has been loaded
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.function_names();
    twig.load(b"index").unwrap();
    twig.add_global("foo", Value::from("bar")).unwrap();
    assert_eq!(global(&twig, "foo"), Some(Value::from("bar")));

    let twig = new_twig();
    twig.globals();
    twig.add_global("foo", Value::from("bar")).unwrap();
    let template = twig.load(b"index").unwrap();
    assert_eq!(template.render(&twig, PhpArray::new()).unwrap(), b"bar");

    // globals cannot be added after a template has been loaded
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.load(b"index").unwrap();
    assert_cannot_add_bar(&twig);

    // globals cannot be added after extensions init
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.function_names();
    assert_cannot_add_bar(&twig);

    // globals cannot be added after extensions and a template has been loaded
    let twig = new_twig();
    twig.add_global("foo", Value::from("foo")).unwrap();
    twig.globals();
    twig.function_names();
    twig.load(b"index").unwrap();
    assert_cannot_add_bar(&twig);

    // test adding globals after a template has been loaded without call to getGlobals
    let twig = new_twig();
    twig.load(b"index").unwrap();
    assert_cannot_add_bar(&twig);
}

/// An extension whose `getGlobals()` gives a new `global_ext` at each
/// call (upstream: `bin2hex(random_bytes(16))`).
struct ChangingGlobals {
    calls: Cell<i64>,
}

impl Extension for ChangingGlobals {
    fn name(&self) -> &'static str {
        "ChangingGlobals"
    }

    fn globals(&self) -> PhpArray {
        self.calls.set(self.calls.get() + 1);
        let mut globals = PhpArray::new();
        globals.insert("global_ext", Value::Int(self.calls.get()));
        globals
    }
}

#[test]
fn testResettingGlobals() {
    let twig = twig(vec![Rc::new(ChangingGlobals {
        calls: Cell::new(0),
    })]);

    // Force extensions initialization
    twig.load(b"index").unwrap();

    // Simulate request
    let g1 = global(&twig, "global_ext");
    // Simulate another call from request 1 (the globals are cached)
    let g2 = global(&twig, "global_ext");
    assert_eq!(g1, g2);

    // Simulate request 2
    twig.reset_globals();
    let g3 = global(&twig, "global_ext");
    assert_ne!(g3, g2);
}
