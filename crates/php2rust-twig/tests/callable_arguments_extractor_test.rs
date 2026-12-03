//! `Twig\Tests\Util\CallableArgumentsExtractorTest`.
//!
//! PHP reads the parameters of the callable by reflection; the port takes
//! them as [`Parameter`] values, so each test gives the parameters of the
//! PHP callable it names. The callable's name stands for the PHP callable
//! in the messages (`ReflectionCallable::getName()`).
//!
//! Upstream: twig/twig tests/Util/CallableArgumentsExtractorTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the template Source is shared by its nodes and errors, like the PHP object"
)]

use std::rc::Rc;
use std::sync::Arc;

use serde_json::Value as Json;
use twig::compiler::Compiler;
use twig::extension::Extension;
use twig::node::expression::{array_of_class, constant, function};
use twig::util::callable_arguments::{Parameter, extract_arguments};
use twig::{Attr, Environment, Error, ErrorKind, Key, Node, NodeClass, Source, TwigCallable};

use crate::php_equals::assert_php_equals;

/// An argument of `getArguments()`: a positional or a named value.
enum Arg<'a> {
    At(Attr),
    Named(&'a str, Attr),
}
use Arg::{At, Named};

fn s(value: &str) -> Attr {
    Attr::Str(value.as_bytes().to_vec())
}

/// `getArguments($name, $callable, $args, $isVariadic)`: the extracted
/// argument nodes.
fn extract(
    name: &str,
    callable: &str,
    params: &[Parameter],
    args: Vec<Arg<'_>>,
    is_variadic: bool,
) -> Result<Vec<Node>, Error> {
    let mut function_callable = TwigCallable::function(name, Some(callable));
    if is_variadic {
        function_callable = function_callable.variadic();
    }
    let function_callable = Rc::new(function_callable);
    let node = function(
        NodeClass::FunctionExpression,
        Rc::clone(&function_callable),
        Node::empty(0),
        2,
    );
    node.set_source_context(&Arc::new(Source::new("", "test.twig")));
    let mut position = 0;
    let children: Vec<(Key, Node)> = args
        .into_iter()
        .map(|arg| match arg {
            At(value) => {
                position += 1;
                (Key::Int(position - 1), constant(value, 0))
            }
            Named(name, value) => (Key::from(name), constant(value, 0)),
        })
        .collect();
    extract_arguments(&node, &function_callable, params, &Node::nodes(children, 0))
}

/// The `value` attributes of the extracted constants.
fn get_arguments(
    name: &str,
    callable: &str,
    params: &[Parameter],
    args: Vec<Arg<'_>>,
) -> Result<Vec<Attr>, Error> {
    Ok(extract(name, callable, params, args, false)?
        .iter()
        .map(|n| n.attr("value").unwrap_or(Attr::Null))
        .collect())
}

fn message(error: &Error) -> String {
    String::from_utf8_lossy(error.message()).into_owned()
}

/// `expectException(SyntaxError::class)` and `expectExceptionMessage()`,
/// which PHPUnit checks as a substring.
fn expect_syntax_error(result: Result<Vec<Attr>, Error>, expected: &str) {
    let error = result.expect_err("a SyntaxError");
    assert_eq!(error.kind(), ErrorKind::Syntax);
    let got = message(&error);
    assert!(got.contains(expected), "{got}");
}

/// PHP's `date(string $format, ?int $timestamp = null)`.
fn date() -> Vec<Parameter> {
    vec![
        Parameter::required("format"),
        Parameter::optional_null("timestamp"),
    ]
}

/// `customFunction($arg1, $arg2 = 'default', $arg3 = [])`, and the static
/// one.
fn custom_function() -> Vec<Parameter> {
    vec![
        Parameter::required("arg1"),
        Parameter::with_default("arg2", s("default")),
        Parameter::array_default("arg3"),
    ]
}

fn debug_attrs(attrs: &[Attr]) -> Vec<String> {
    attrs.iter().map(|a| format!("{a:?}")).collect()
}

#[test]
fn testGetArguments() {
    let got = get_arguments(
        "date",
        "date",
        &date(),
        vec![Named("format", s("U")), Named("timestamp", Attr::Null)],
    )
    .unwrap();
    assert_eq!(debug_attrs(&got), debug_attrs(&[s("U"), Attr::Null]));
}

#[test]
fn testGetArgumentsWhenPositionalArgumentsAfterNamedArguments() {
    expect_syntax_error(
        get_arguments(
            "date",
            "date",
            &date(),
            vec![Named("timestamp", Attr::Int(123_456)), At(s("Y-m-d"))],
        ),
        "Positional arguments cannot be used after named arguments for function \"date\" in \"test.twig\" at line 2.",
    );
}

#[test]
fn testGetArgumentsWhenArgumentIsDefinedTwice() {
    expect_syntax_error(
        get_arguments(
            "date",
            "date",
            &date(),
            vec![At(s("Y-m-d")), Named("format", s("U"))],
        ),
        "Argument \"format\" is defined twice for function \"date\" in \"test.twig\" at line 2.",
    );
}

#[test]
fn testGetArgumentsWithWrongNamedArgumentName() {
    expect_syntax_error(
        get_arguments(
            "date",
            "date",
            &date(),
            vec![
                At(s("Y-m-d")),
                Named("timestamp", Attr::Null),
                Named("unknown", s("")),
            ],
        ),
        "Unknown argument \"unknown\" for function \"date(format, timestamp)\".",
    );
}

#[test]
fn testGetArgumentsWithWrongNamedArgumentNames() {
    expect_syntax_error(
        get_arguments(
            "date",
            "date",
            &date(),
            vec![
                At(s("Y-m-d")),
                Named("timestamp", Attr::Null),
                Named("unknown1", s("")),
                Named("unknown2", s("")),
            ],
        ),
        "Unknown arguments \"unknown1\", \"unknown2\" for function \"date(format, timestamp)\".",
    );
}

/// PHP skips this test from PHP 8.0 (`substr_compare()` got a default for
/// `length`); the port keeps the PHP 7 case with a parameter that is
/// optional without a default, the shape the message is about. The
/// expected text has the location that `SyntaxError` adds before the final
/// period; upstream's text, unchecked since PHP 8.0, still ends with it.
#[test]
fn testResolveArgumentsWithMissingValueForOptionalArgument() {
    let mut length = Parameter::required("length");
    length.optional_without_default = true;
    let params = vec![
        Parameter::required("main_str"),
        Parameter::required("str"),
        Parameter::required("offset"),
        length,
        Parameter::with_default("case_sensitivity", Attr::Bool(false)),
    ];
    expect_syntax_error(
        get_arguments(
            "substr_compare",
            "substr_compare",
            &params,
            vec![
                At(s("abcd")),
                At(s("bc")),
                Named("offset", Attr::Int(1)),
                Named("case_sensitivity", Attr::Bool(true)),
            ],
        ),
        "Argument \"case_sensitivity\" could not be assigned for function \"substr_compare(main_str, str, offset, length, case_sensitivity)\" because it is mapped to an internal PHP function which cannot determine default value for optional argument \"length\" in \"test.twig\" at line 2.",
    );
}

#[test]
fn testResolveArgumentsOnlyNecessaryArgumentsForCustomFunction() {
    let got = get_arguments(
        "custom_function",
        "Twig\\Tests\\Util\\CallableArgumentsExtractorTest::customFunction",
        &custom_function(),
        vec![Named("arg1", s("arg1"))],
    )
    .unwrap();
    assert_eq!(debug_attrs(&got), debug_attrs(&[s("arg1")]));
}

#[test]
fn testGetArgumentsForStaticMethod() {
    let got = get_arguments(
        "custom_static_function",
        "Twig\\Tests\\Util\\CallableArgumentsExtractorTest::customStaticFunction",
        &custom_function(),
        vec![Named("arg1", s("arg1"))],
    )
    .unwrap();
    assert_eq!(debug_attrs(&got), debug_attrs(&[s("arg1")]));
}

#[test]
fn testGetArgumentsConversion() {
    let data = [
        ("some_name", "some_name"),
        ("someName", "some_name"),
        ("no_svg", "noSVG"),
        ("error_404", "error404"),
        ("errCode_404", "err_code_404"),
        ("errCode404", "err_code_404"),
        ("aBc", "a_b_c"),
        ("aBC", "a_b_c"),
    ];
    for (arg1, arg2) in data {
        // `fn ($param) => ''` called with `[$named => null]`
        for (param, named) in [(arg1, arg1), (arg2, arg2), (arg1, arg2), (arg2, arg1)] {
            let got = get_arguments(
                "custom",
                "Closure",
                &[Parameter::required(param)],
                vec![Named(named, Attr::Null)],
            )
            .unwrap_or_else(|e| panic!("{param} {named}: {}", message(&e)));
            assert_eq!(
                debug_attrs(&got),
                debug_attrs(&[Attr::Null]),
                "{param} {named}"
            );
        }
    }
}

#[test]
fn testGetArgumentsConversionForVariadics() {
    // `fn (string $someText, int $some_number, ...$args) => ''`
    let params = [
        Parameter::required("someText"),
        Parameter::required("some_number"),
        Parameter::variadic("args"),
    ];
    let (result, deprecations) = symfony_deprecation_contracts::collect(|| {
        extract(
            "custom",
            "Closure",
            &params,
            vec![
                Named("some_text", s("a")),
                Named("someNumber", Attr::Int(12)),
                Named("some_text_variadic", s("a")),
                Named("someNumberVariadic", Attr::Int(12)),
            ],
            true,
        )
    });
    let messages: Vec<String> = deprecations
        .iter()
        .map(|d| String::from_utf8_lossy(&d.message).into_owned())
        .collect();
    assert_eq!(
        messages,
        [
            "Since twig/twig 3.15: Using \"snake_case\" for variadic arguments is required for a smooth upgrade with Twig 4.0; rename \"someNumberVariadic\" to \"some_number_variadic\" in \"test.twig\" at line 2."
        ]
    );
    let variadic = array_of_class(NodeClass::VariadicExpression, Vec::new(), 2);
    variadic.add_element(
        constant(s("a"), 0),
        Some(constant(s("some_text_variadic"), 2)),
    );
    variadic.add_element(
        constant(Attr::Int(12), 0),
        Some(constant(s("some_number_variadic"), 2)),
    );
    let expected = [constant(s("a"), 0), constant(Attr::Int(12), 0), variadic];
    let got = result.unwrap();
    assert_eq!(got.len(), expected.len());
    for (expected, got) in expected.iter().zip(&got) {
        assert_php_equals(expected, got, "variadic arguments");
    }
}

#[test]
fn testGetArgumentsError() {
    // `customFunctionSnakeCamel($someName, $some_city)`
    expect_syntax_error(
        get_arguments(
            "custom_static_function",
            "Twig\\Tests\\Util\\CallableArgumentsExtractorTest::customFunctionSnakeCamel",
            &[
                Parameter::required("someName"),
                Parameter::required("some_city"),
            ],
            vec![Named("someCity", s("Paris"))],
        ),
        "Value for argument \"some_name\" is required for function \"custom_static_function\" in \"test.twig\" at line 2.",
    );
}

fn expect_arbitrary_arguments_error(callable: &str, params: &[Parameter]) {
    let error = extract("foo", callable, params, Vec::new(), true).expect_err("a SyntaxError");
    assert_eq!(error.kind(), ErrorKind::Syntax);
    assert_eq!(
        message(&error),
        format!(
            "The last parameter of \"{callable}\" for function \"foo\" must be an array with default value, eg. \"array $arg = []\"."
        )
    );
}

#[test]
fn testResolveArgumentsWithMissingParameterForArbitraryArguments() {
    // `customFunctionWithArbitraryArguments()`
    expect_arbitrary_arguments_error(
        "Twig\\Tests\\Util\\CallableArgumentsExtractorTest::customFunctionWithArbitraryArguments",
        &[],
    );
}

/// The port has no reflection: a callable is callable when it has a Rust
/// implementation, so the check is the compiler's, on a template that
/// calls the function.
#[test]
fn testGetArgumentsWithInvalidCallable() {
    struct InvalidCallableExtension;
    impl Extension for InvalidCallableExtension {
        fn name(&self) -> &'static str {
            "InvalidCallableExtension"
        }

        fn functions(&self) -> Vec<TwigCallable> {
            vec![TwigCallable::function("foo", Some("<not-a-callable>")).variadic()]
        }
    }
    let env = Environment::new(vec![Rc::new(InvalidCallableExtension)]).unwrap();
    let module = env
        .parse(env.tokenize(Source::new("{{ foo() }}", "index")).unwrap())
        .unwrap();
    let error = Compiler::new(&env)
        .compile(&module)
        .expect_err("a LogicException");
    assert_eq!(error.kind(), ErrorKind::Logic);
    assert_eq!(
        message(&error),
        "Callback for function \"foo\" is not callable in the current scope."
    );
}

#[test]
fn testResolveArgumentsWithMissingParameterForArbitraryArgumentsOnFunction() {
    // `function custom_call_test_function($required)`
    expect_arbitrary_arguments_error(
        "Twig\\Tests\\Util\\custom_call_test_function",
        &[Parameter::required("required")],
    );
}

#[test]
fn testResolveArgumentsWithMissingParameterForArbitraryArgumentsOnObject() {
    // `CallableTestClass::__invoke($required)`
    expect_arbitrary_arguments_error(
        "Twig\\Tests\\Util\\CallableTestClass::__invoke",
        &[Parameter::required("required")],
    );
}

/// T038: of two named arguments that normalize to the same name, the
/// value and the spelling are the last ones, recorded from PHP
/// (`T038` in the integration crate's findings.json).
#[test]
fn variadic_arguments_keep_the_last_spelling_of_a_name() {
    let recorded: Json = serde_json::from_str(include_str!(
        "../../php2rust-twig-integration/tests/data/findings.json"
    ))
    .unwrap();
    let cases = recorded["T038"].as_array().unwrap();
    assert_eq!(cases.len(), 2);
    for case in cases {
        let first = case[0][0].as_str().unwrap();
        let second = case[0][1].as_str().unwrap();
        let (result, deprecations) = symfony_deprecation_contracts::collect(|| {
            extract(
                "custom",
                "Closure",
                &[Parameter::variadic("args")],
                vec![Named(first, Attr::Int(1)), Named(second, Attr::Int(2))],
                true,
            )
        });
        let messages: Vec<Json> = deprecations
            .iter()
            .map(|d| Json::from(String::from_utf8_lossy(&d.message).into_owned()))
            .collect();
        assert_eq!(Json::from(messages), case[1], "{first} {second}");
        let got = result.unwrap();
        let pairs: Vec<Json> = got[0]
            .key_value_pairs()
            .iter()
            .map(|(k, v)| {
                let Some(Attr::Str(key)) = k.attr("value") else {
                    panic!("a string key")
                };
                let Some(Attr::Int(value)) = v.attr("value") else {
                    panic!("an int value")
                };
                serde_json::json!([String::from_utf8_lossy(&key), value])
            })
            .collect();
        assert_eq!(Json::from(pairs), case[2], "{first} {second}");
    }
}
