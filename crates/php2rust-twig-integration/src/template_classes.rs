//! Port of the test classes of tests/TemplateTest.php, as `php_value`
//! objects.
//!
//! They serve `tests/template_attribute_test.rs`. A class's public properties are
//! its [`PhpObject::properties`]; protected and private members are left
//! out, as they are invisible to `getAttribute()`. PHP's magic
//! `__isset()`/`__get()` are [`PhpObject::property`].
//!
//! Upstream: twig/twig tests/TemplateTest.php

#[expect(
    clippy::disallowed_types,
    reason = "php-value's Object is Arc<dyn PhpObject>: PHP object handles are shared"
)]
use std::sync::Arc;

use php_value::object::ArrayIterator;
use php_value::value::{PhpObject, Thrown, Value};
use php_value::{Key, PhpArray, PhpString};

fn s(text: &str) -> Value {
    Value::String(PhpString::from(text.as_bytes().to_vec()))
}

fn array(entries: &[(&str, Value)]) -> PhpArray {
    let mut array = PhpArray::new();
    for (key, value) in entries {
        array.insert(
            Key::from_value(&s(key)).unwrap_or(Key::Int(0)),
            value.clone(),
        );
    }
    array
}

/// `array_key_exists($offset, $array)`; an object or array offset is no
/// key.
fn key_of(offset: &Value) -> Option<Key> {
    Key::from_value(offset)
}

fn is(class: &str, names: &[&str]) -> bool {
    names.contains(&class.trim_start_matches('\\'))
}

fn methods(names: &[&str]) -> Vec<String> {
    names.iter().map(|&n| n.to_owned()).collect()
}

/// The `$attributes` of `TemplateArrayAccessObject`: `'defined' =>
/// 'defined', 'zero' => 0, 'null' => null, '1' => 1, 'bar' => true, ...`.
fn attributes(with_defined: bool) -> PhpArray {
    let mut entries = Vec::new();
    if with_defined {
        entries.push(("defined", s("defined")));
    }
    entries.extend([
        ("zero", Value::Int(0)),
        ("null", Value::Null),
        ("1", Value::Int(1)),
        ("bar", Value::Bool(true)),
        ("foo", Value::Bool(true)),
        ("baz", s("baz")),
        ("baf", s("baf")),
        ("09", s("09")),
        ("+4", s("+4")),
    ]);
    array(&entries)
}

/// `Twig\Tests\TemplateArrayAccessObject`: `ArrayAccess` over its public
/// `$attributes` (`offsetGet()` gives null for a missing key).
#[derive(Debug, Clone)]
pub struct TemplateArrayAccessObject {
    attributes: PhpArray,
}

impl Default for TemplateArrayAccessObject {
    fn default() -> Self {
        Self {
            attributes: attributes(true),
        }
    }
}

impl PhpObject for TemplateArrayAccessObject {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateArrayAccessObject"
    }

    fn properties(&self) -> PhpArray {
        array(&[("attributes", Value::Array(self.attributes.clone()))])
    }

    fn instance_of(&self, class: &str) -> bool {
        is(class, &["ArrayAccess"])
    }

    fn methods(&self) -> Vec<String> {
        methods(&["offsetExists", "offsetGet", "offsetSet", "offsetUnset"])
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(key_of(offset)
            .and_then(|k| self.attributes.get(&k).cloned())
            .unwrap_or(Value::Null)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(
            key_of(offset).is_some_and(|k| self.attributes.contains_key(&k))
        ))
    }
}

/// `Twig\Tests\TemplateMagicPropertyObject`: the public `$defined`, and
/// `__isset()`/`__get()` over `$attributes`.
#[derive(Debug, Clone)]
pub struct TemplateMagicPropertyObject {
    attributes: PhpArray,
}

impl Default for TemplateMagicPropertyObject {
    fn default() -> Self {
        Self {
            attributes: attributes(false),
        }
    }
}

impl PhpObject for TemplateMagicPropertyObject {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateMagicPropertyObject"
    }

    fn properties(&self) -> PhpArray {
        array(&[
            ("defined", s("defined")),
            ("attributes", Value::Array(self.attributes.clone())),
        ])
    }

    fn methods(&self) -> Vec<String> {
        methods(&["__isset", "__get"])
    }

    fn property(&self, name: &[u8]) -> Option<Value> {
        let key = Key::from_bytes(name);
        self.properties()
            .get(&key)
            .or_else(|| self.attributes.get(&key))
            .cloned()
    }
}

/// The public properties of `Twig\Tests\TemplatePropertyObject`.
fn property_object_properties() -> PhpArray {
    array(&[
        ("defined", s("defined")),
        ("zero", Value::Int(0)),
        ("null", Value::Null),
        ("bar", Value::Bool(true)),
        ("foo", Value::Bool(true)),
        ("baz", s("baz")),
        ("baf", s("baf")),
    ])
}

/// `Twig\Tests\TemplatePropertyObject`.
#[derive(Debug, Clone, Default)]
pub struct TemplatePropertyObject;

impl TemplatePropertyObject {
    pub const CLASS: &'static str = "Twig\\Tests\\TemplatePropertyObject";
}

impl PhpObject for TemplatePropertyObject {
    fn class(&self) -> &'static str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        property_object_properties()
    }
}

/// `Twig\Tests\TemplatePropertyObjectAndIterator`: a
/// `TemplatePropertyObject` and an `IteratorAggregate` of `['foo', 'bar']`.
#[derive(Debug, Clone, Default)]
pub struct TemplatePropertyObjectAndIterator;

impl PhpObject for TemplatePropertyObjectAndIterator {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplatePropertyObjectAndIterator"
    }

    fn properties(&self) -> PhpArray {
        property_object_properties()
    }

    fn instance_of(&self, class: &str) -> bool {
        is(
            class,
            &[
                TemplatePropertyObject::CLASS,
                "IteratorAggregate",
                "Traversable",
            ],
        )
    }

    fn methods(&self) -> Vec<String> {
        methods(&["getIterator"])
    }

    #[expect(
        clippy::disallowed_types,
        reason = "php-value's Object is Arc<dyn PhpObject>: PHP object handles are shared"
    )]
    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        name.eq_ignore_ascii_case("getIterator").then(|| {
            Ok(Value::Object(Arc::new(ArrayIterator::new(array(&[
                ("0", s("foo")),
                ("1", s("bar")),
            ])))))
        })
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(Ok(vec![
            (Value::Int(0), s("foo")),
            (Value::Int(1), s("bar")),
        ]))
    }
}

/// `Twig\Tests\TemplatePropertyObjectAndArrayAccess`: a
/// `TemplatePropertyObject` and an `ArrayAccess` over its private `$data`
/// (`offsetGet()` gives `'n/a'` for a missing key).
#[derive(Debug, Clone)]
pub struct TemplatePropertyObjectAndArrayAccess {
    data: PhpArray,
}

impl Default for TemplatePropertyObjectAndArrayAccess {
    fn default() -> Self {
        Self {
            data: property_object_properties(),
        }
    }
}

impl PhpObject for TemplatePropertyObjectAndArrayAccess {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplatePropertyObjectAndArrayAccess"
    }

    fn properties(&self) -> PhpArray {
        property_object_properties()
    }

    fn instance_of(&self, class: &str) -> bool {
        is(class, &[TemplatePropertyObject::CLASS, "ArrayAccess"])
    }

    fn methods(&self) -> Vec<String> {
        methods(&["offsetExists", "offsetGet", "offsetSet", "offsetUnset"])
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(key_of(offset)
            .and_then(|k| self.data.get(&k).cloned())
            .unwrap_or_else(|| s("n/a"))))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(
            key_of(offset).is_some_and(|k| self.data.contains_key(&k))
        ))
    }
}

/// `Twig\Tests\TemplatePropertyObjectDefinedWithUndefinedValue`: the
/// public `$foo` is null.
#[derive(Debug, Clone, Default)]
pub struct TemplatePropertyObjectDefinedWithUndefinedValue;

impl PhpObject for TemplatePropertyObjectDefinedWithUndefinedValue {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplatePropertyObjectDefinedWithUndefinedValue"
    }

    fn properties(&self) -> PhpArray {
        array(&[("foo", Value::Null)])
    }
}

/// `Twig\Tests\TemplateMethodObject` (the protected `getProtected()` is
/// not callable from outside).
#[derive(Debug, Clone, Default)]
pub struct TemplateMethodObject;

impl PhpObject for TemplateMethodObject {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateMethodObject"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn methods(&self) -> Vec<String> {
        methods(&[
            "getDefined",
            "get1",
            "get09",
            "getZero",
            "getNull",
            "isBar",
            "hasFoo",
            "hasBaz",
            "isBaz",
            "getBaz",
            "baz",
            "hasBaf",
            "isBaf",
            "getStatic",
        ])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let value = match name.to_ascii_lowercase().as_str() {
            "getdefined" => s("defined"),
            "get1" => Value::Int(1),
            "get09" => s("09"),
            "getzero" => Value::Int(0),
            "getnull" => Value::Null,
            "isbar" | "hasfoo" => Value::Bool(true),
            "hasbaz" | "hasbaf" => s("should never be returned (has)"),
            "isbaz" => s("should never be returned (is)"),
            "getbaz" => s("Baz"),
            "baz" => s("baz"),
            "isbaf" => s("baf"),
            "getstatic" => s("static"),
            _ => return None,
        };
        Some(Ok(value))
    }
}

/// `Twig\Tests\TemplateGetIsMethods`: `get()` and `is()` return nothing.
#[derive(Debug, Clone, Default)]
pub struct TemplateGetIsMethods;

impl PhpObject for TemplateGetIsMethods {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateGetIsMethods"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn methods(&self) -> Vec<String> {
        methods(&["get", "is"])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        matches!(name.to_ascii_lowercase().as_str(), "get" | "is").then_some(Ok(Value::Null))
    }
}

/// `Twig\Tests\TemplateMethodAndPropObject`: the private `$a`, `$c` and
/// `getC()` are invisible.
#[derive(Debug, Clone, Default)]
pub struct TemplateMethodAndPropObject;

impl PhpObject for TemplateMethodAndPropObject {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateMethodAndPropObject"
    }

    fn properties(&self) -> PhpArray {
        array(&[("b", s("b_prop"))])
    }

    fn methods(&self) -> Vec<String> {
        methods(&["getA", "getB"])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        match name.to_ascii_lowercase().as_str() {
            "geta" => Some(Ok(s("a"))),
            "getb" => Some(Ok(s("b"))),
            _ => None,
        }
    }
}

/// `Twig\Tests\TemplateArrayAccess`: the public `$vars`, and an
/// `ArrayAccess` over its private `$children` (empty: the tests never
/// set an offset).
#[derive(Debug, Clone, Default)]
pub struct TemplateArrayAccess {
    children: PhpArray,
}

impl PhpObject for TemplateArrayAccess {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateArrayAccess"
    }

    fn properties(&self) -> PhpArray {
        array(&[("vars", Value::Array(array(&[("foo", s("bar"))])))])
    }

    fn instance_of(&self, class: &str) -> bool {
        is(class, &["ArrayAccess"])
    }

    fn methods(&self) -> Vec<String> {
        methods(&["offsetExists", "offsetGet", "offsetSet", "offsetUnset"])
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(key_of(offset)
            .and_then(|k| self.children.get(&k).cloned())
            .unwrap_or(Value::Null)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(
            key_of(offset).is_some_and(|k| self.children.contains_key(&k))
        ))
    }
}

/// `Twig\Tests\TemplateMagicMethodObject`: `__call()` gives
/// `'__call_'.$method`.
#[derive(Debug, Clone, Default)]
pub struct TemplateMagicMethodObject;

impl PhpObject for TemplateMagicMethodObject {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateMagicMethodObject"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn methods(&self) -> Vec<String> {
        methods(&["__call"])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(s(&format!("__call_{name}"))))
    }
}

/// `Twig\Tests\TemplateMagicMethodExceptionObject`: `__call()` throws a
/// `BadMethodCallException`.
#[derive(Debug, Clone, Default)]
pub struct TemplateMagicMethodExceptionObject;

impl PhpObject for TemplateMagicMethodExceptionObject {
    fn class(&self) -> &'static str {
        "Twig\\Tests\\TemplateMagicMethodExceptionObject"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn methods(&self) -> Vec<String> {
        methods(&["__call"])
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Err(Thrown::new(
            "BadMethodCallException",
            PhpString::from(format!("Unknown method \"{name}\".").into_bytes()),
            0,
        )))
    }
}
