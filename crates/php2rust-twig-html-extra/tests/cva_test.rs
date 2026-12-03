//! Tests/CvaTest.php at twig/html-extra 7147611979df81edb78baf7d003860b72e335c3f.
//! Names and assertions are PHPUnit's. The data providers' cases come
//! from the recording (`data/html_extra.json`, "cva" and
//! `cva_additional`), with what `Cva::apply()` returned in PHP, which the
//! recorder checks against the case's expected value.
//!
//! Upstream: twig/html-extra Tests/CvaTest.php

use php_value::{Key, PhpArray, Value};
use twig_html_extra::{Cva, php};

use crate::{array_of, bytes, data, text, value};

fn array(value: Option<&Value>) -> PhpArray {
    value.cloned().map_or_else(PhpArray::new, array_of)
}

fn string(s: &str) -> Value {
    Value::from(s)
}

fn map(pairs: &[(&str, Value)]) -> Value {
    let mut array = PhpArray::new();
    for (k, v) in pairs {
        array.insert(*k, v.clone());
    }
    Value::Array(array)
}

fn list(values: &[&str]) -> Value {
    Value::Array(PhpArray::list(values.iter().map(|v| Value::from(*v))))
}

fn some(classes: &[Option<&str>]) -> Vec<Option<Vec<u8>>> {
    classes
        .iter()
        .map(|c| c.map(|c| c.as_bytes().to_vec()))
        .collect()
}

#[test]
fn testRecipes() {
    let data = data();
    let cases = data["cva"].as_array().unwrap();
    assert_eq!(25, cases.len());
    for case in cases {
        let recipe = array_of(value(&case["recipe"]));
        let recipes = array_of(value(&case["recipes"]));
        let expected = text(&case["expected"]);
        assert_eq!(expected, text(&case["output"]), "PHP passes its own test");

        let base = recipe
            .get(&Key::from("base"))
            .cloned()
            .unwrap_or_else(|| string(""));
        let recipe_class = Cva::new(
            &base,
            array(recipe.get(&Key::from("variants"))),
            array(recipe.get(&Key::from("compounds"))),
            array(recipe.get(&Key::from("defaultVariants"))),
        );

        assert_eq!(
            expected.as_bytes(),
            recipe_class.apply(&recipes, &[]).unwrap(),
            "{}",
            case["name"]
        );
    }
}

fn recipe() -> Cva {
    Cva::new(
        &string("font-semibold border rounded"),
        array_of(map(&[
            (
                "colors",
                map(&[
                    ("primary", string("text-primary")),
                    ("secondary", string("text-secondary")),
                ]),
            ),
            (
                "sizes",
                map(&[
                    ("sm", string("text-sm")),
                    ("md", string("text-md")),
                    ("lg", string("text-lg")),
                ]),
            ),
        ])),
        PhpArray::list([map(&[
            ("colors", list(&["primary"])),
            ("sizes", list(&["sm"])),
            ("class", string("text-red-500")),
        ])]),
        PhpArray::new(),
    )
}

fn recipes() -> PhpArray {
    array_of(map(&[
        ("colors", string("primary")),
        ("sizes", string("sm")),
    ]))
}

#[test]
fn testApply() {
    let recipe = recipe();

    assert_eq!(
        b"font-semibold border rounded text-primary text-sm text-red-500".to_vec(),
        recipe.apply(&recipes(), &[]).unwrap()
    );
}

#[test]
fn testApplyWithNullString() {
    let recipe = recipe();

    assert_eq!(
        b"font-semibold border rounded text-primary text-sm text-red-500 flex justify-center"
            .to_vec(),
        recipe
            .apply(
                &recipes(),
                &some(&[Some("flex"), None, Some("justify-center")])
            )
            .unwrap()
    );
}

#[test]
fn testAdditionalClasses() {
    let data = data();
    let cases = data["cva_additional"].as_array().unwrap();
    assert_eq!(5, cases.len());
    for case in cases {
        let base = value(&case["base"]);
        let additionals = value(&case["additionals"]);
        let expected = bytes(&case["expected"]);
        assert_eq!(expected, bytes(&case["output"]), "PHP passes its own test");

        let cva = Cva::new(&base, PhpArray::new(), PhpArray::new(), PhpArray::new());
        let output = if additionals.is_truthy() {
            let classes: Vec<Option<Vec<u8>>> = php::to_array(&additionals)
                .values()
                .map(|c| Some(php::string(c).unwrap()))
                .collect();
            cva.apply(&PhpArray::new(), &classes).unwrap()
        } else {
            cva.apply(&PhpArray::new(), &[]).unwrap()
        };

        assert_eq!(expected, output, "{}", case["name"]);
    }
}
