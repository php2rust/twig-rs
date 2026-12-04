//! An extension's own expression node class (`CacheNode` of cache-extra):
//! its token parser makes the node, and the extension compiles it
//! (`Extension::compile_node`), as a PHP node class's `compile()` does.
//!
//! Upstream: none

use std::rc::Rc;

use twig::compiler::{self, Compiler};
use twig::extension::Extension;
use twig::node::expression::extension_expression;
use twig::node::statement::print;
use twig::parser::Parser;
use twig::token::{Token, TokenType};
use twig::token_parser::{TokenParser, line_of};
use twig::{Environment, Error, Node};

/// `{% shout expr %}`: prints an `ShoutNode` of the expression.
struct ShoutTokenParser(&'static str);

impl TokenParser for ShoutTokenParser {
    fn parse(&self, parser: &mut Parser<'_>, token: &Token) -> Result<Node, Error> {
        let value = parser.parse_expression(0)?;
        parser.stream_mut().expect(TokenType::BlockEnd)?;
        let line = line_of(token);
        Ok(print(
            extension_expression(self.0, "Test\\ShoutNode", vec![("value", value)], line),
            line,
        ))
    }

    fn tag(&self) -> &'static str {
        "shout"
    }
}

/// Compiles `ShoutNode` to a call of its own runtime function.
struct ShoutExtension;

impl Extension for ShoutExtension {
    fn name(&self) -> &'static str {
        "Test\\ShoutExtension"
    }

    fn token_parsers(&self) -> Vec<Rc<dyn TokenParser>> {
        vec![Rc::new(ShoutTokenParser("Test\\ShoutExtension"))]
    }

    fn compile_node(&self, compiler: &mut Compiler<'_>, node: &Node) -> Result<String, Error> {
        let value = compiler.expr(&node.get_node("value")?)?;
        Ok(format!("::shout::upper(&{value})"))
    }
}

/// An extension whose tag makes a node it does not compile.
struct SilentExtension;

impl Extension for SilentExtension {
    fn name(&self) -> &'static str {
        "Test\\SilentExtension"
    }

    fn token_parsers(&self) -> Vec<Rc<dyn TokenParser>> {
        vec![Rc::new(ShoutTokenParser("Test\\SilentExtension"))]
    }
}

fn compile(extension: Rc<dyn Extension>) -> Result<String, Error> {
    let env = Environment::new(vec![extension]).unwrap();
    compiler::compile_set(&env, &[(b"index".to_vec(), b"{% shout 'hi' %}".to_vec())])
}

#[test]
fn the_extension_compiles_its_node() {
    let code = compile(Rc::new(ShoutExtension)).unwrap();
    assert!(code.contains("::shout::upper(&"), "{code}");
}

#[test]
fn a_node_its_extension_does_not_compile_is_a_logic_error() {
    let error = compile(Rc::new(SilentExtension)).unwrap_err();
    assert_eq!(error.class(), "LogicException");
    assert_eq!(
        String::from_utf8_lossy(error.message()),
        "The extension \"Test\\SilentExtension\" does not compile the node \"Test\\ShoutNode\"."
    );
}
