//! Port of `CacheTokenParser`: `{% cache key [ttl(expr)] [tags(expr)] %}
//! ... {% endcache %}`, each modifier with exactly one argument (a later
//! one replaces an earlier one); the cached output is printed raw.
//!
//! Upstream: twig/cache-extra extra/cache-extra/TokenParser/CacheTokenParser.php

use twig::node::expression::raw_filter;
use twig::node::statement::print;
use twig::parser::{EndTest, Parser};
use twig::token::{Token, TokenType};
use twig::token_parser::{TokenParser, line_of};
use twig::{Error, Node};

use crate::node::cache_node;

/// `CacheTokenParser`.
#[derive(Debug, Default)]
pub struct CacheTokenParser;

/// A `SyntaxError` at this line of the template being parsed.
fn syntax(parser: &Parser<'_>, message: String, line: i64) -> Error {
    Error::syntax(
        message,
        line,
        Some(parser.stream().source_context().clone()),
    )
}

/// `decideCacheEnd()`.
fn decide_cache_end(token: &Token) -> bool {
    token.test_name(b"endcache")
}

impl TokenParser for CacheTokenParser {
    fn parse(&self, parser: &mut Parser<'_>, token: &Token) -> Result<Node, Error> {
        let key = parser.parse_expression(0)?;
        let mut ttl = None;
        let mut tags = None;
        while parser.stream().test(TokenType::Name) {
            let current = parser.current_token();
            let name = current.value_bytes();
            if name != b"ttl" && name != b"tags" {
                let message = format!(
                    "Unknown \"{}\" configuration.",
                    String::from_utf8_lossy(&name)
                );
                return Err(syntax(parser, message, line_of(current)));
            }
            let name = String::from_utf8_lossy(&name).into_owned();
            parser.stream_mut().next()?;
            parser
                .stream_mut()
                .expect_value(TokenType::Operator, b"(")?;
            let line = line_of(parser.current_token());
            if parser.stream().test_value(TokenType::Punctuation, b")") {
                let message =
                    format!("The \"{name}\" modifier takes exactly one argument (0 given).");
                return Err(syntax(parser, message, line));
            }
            let argument = parser.parse_expression(0)?;
            if parser.stream().test_value(TokenType::Punctuation, b",") {
                let message =
                    format!("The \"{name}\" modifier takes exactly one argument (2 given).");
                return Err(syntax(parser, message, line));
            }
            parser
                .stream_mut()
                .expect_value(TokenType::Punctuation, b")")?;
            if name == "ttl" {
                ttl = Some(argument);
            } else {
                tags = Some(argument);
            }
        }
        parser.stream_mut().expect(TokenType::BlockEnd)?;
        let body = parser.subparse(Some(EndTest::new("cache", decide_cache_end)), true)?;
        parser.stream_mut().expect(TokenType::BlockEnd)?;
        let line = line_of(token);
        let node = cache_node(key, ttl, tags, body, line);
        Ok(print(raw_filter(node), line))
    }

    /// `getTag()`.
    fn tag(&self) -> &'static str {
        "cache"
    }
}
