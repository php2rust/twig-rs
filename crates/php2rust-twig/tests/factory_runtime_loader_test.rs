//! FactoryRuntimeLoaderTest.php at twig/twig 8c737079b726af72ff8ef3c595be9f6a810ea1ef.
//! Names and assertions are PHPUnit's. `\Twig\Tests\getRuntime()` is a
//! factory that gives a `stdClass`; `assertInstanceOf('stdClass')`
//! checks the runtime is a PHP value of that class.
//!
//! Upstream: twig/twig tests/FactoryRuntimeLoaderTest.php

use std::rc::Rc;

use php_value::object::StdClass;
use php_value::{PhpArray, Value};
use twig::runtime_loader::{FactoryRuntimeLoader, Runtime, RuntimeLoaderInterface};

/// `\Twig\Tests\getRuntime()`.
fn get_runtime() -> Runtime {
    Rc::new(StdClass::object(PhpArray::new()))
}

/// `assertInstanceOf('stdClass', $runtime)`.
pub fn assert_std_class(runtime: Option<&Runtime>) {
    let value = runtime
        .and_then(|r| r.downcast_ref::<Value>())
        .expect("a PHP value");
    let Value::Object(object) = value else {
        panic!("not an object: {value:?}");
    };
    assert_eq!("stdClass", object.class());
}

#[test]
fn testLoad() {
    let loader = FactoryRuntimeLoader::default().with("stdClass", || Ok(get_runtime()));

    assert_std_class(loader.load("stdClass").unwrap().as_ref());
}

#[test]
fn testLoadReturnsNullForUnmappedRuntime() {
    let loader = FactoryRuntimeLoader::default();

    assert!(loader.load("stdClass").unwrap().is_none());
}
