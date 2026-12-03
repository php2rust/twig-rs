//! The Rust functions of [`crate::findings_extension`].
//!
//! Upstream: none

use std::cell::Cell;

use php_value::value::Value;
use twig::Error;
use twig::runtime::{Call, R};

thread_local! {
    static CALLS: Cell<i64> = const { Cell::new(0) };
    static EVIL_CALLS: Cell<i64> = const { Cell::new(0) };
}

/// How many times `evil` ran since [`reset_evil_calls`].
pub fn evil_calls() -> i64 {
    EVIL_CALLS.with(Cell::get)
}

/// Resets the `evil` counter.
pub fn reset_evil_calls() {
    EVIL_CALLS.with(|c| c.set(0));
}

/// The class of [`EnvironmentTestRuntime`], for the runtime loaders.
pub const ENVIRONMENT_TEST_RUNTIME: &str = "Twig\\Tests\\EnvironmentTest_Runtime";

/// `EnvironmentTest_Runtime`.
#[derive(Debug, Default)]
pub struct EnvironmentTestRuntime;

impl EnvironmentTestRuntime {
    /// `fromRuntime($name = 'bar')`.
    #[must_use]
    #[expect(
        clippy::wrong_self_convention,
        clippy::unused_self,
        reason = "upstream's instance method, called on the loaded runtime"
    )]
    pub fn from_runtime(&self, name: Option<Value>) -> Value {
        name.unwrap_or_else(|| Value::from("bar"))
    }
}

/// `[EnvironmentTest_Runtime::class, 'fromRuntime']`, on the runtime that
/// the environment's runtime loaders give.
pub fn from_runtime(call: &Call<'_>, arguments: Vec<Value>) -> R {
    let runtime = call
        .env
        .runtime_of::<EnvironmentTestRuntime>(ENVIRONMENT_TEST_RUNTIME)?;
    Ok(runtime.from_runtime(arguments.into_iter().next()))
}

/// `static function ($v) use (&$evilCalls) { ++$evilCalls; return $v; }`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a template callable: the runtime calls it through a fixed signature"
)]
pub fn evil(_call: &Call<'_>, arguments: Vec<Value>) -> R {
    EVIL_CALLS.with(|c| c.set(c.get() + 1));
    Ok(arguments.into_iter().next().unwrap_or(Value::Null))
}

/// Resets the `calls()` counter.
pub fn reset_calls() {
    CALLS.with(|c| c.set(0));
}

/// `static fn () => ++$calls`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "a template callable: the runtime calls it through a fixed signature"
)]
pub fn calls(_call: &Call<'_>, _arguments: Vec<Value>) -> R {
    Ok(Value::Int(CALLS.with(|c| {
        c.set(c.get() + 1);
        c.get()
    })))
}

/// `static function (): never { throw new \DomainException('kaboom'); }`.
pub fn boom(_call: &Call<'_>, _arguments: Vec<Value>) -> R {
    Err(Error::exception("DomainException", "kaboom"))
}
