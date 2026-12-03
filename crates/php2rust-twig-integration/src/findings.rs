//! The Rust functions of [`crate::findings_extension`].
//!
//! Upstream: none

use std::cell::Cell;

use php_value::PhpArray;
use php_value::value::{PhpObject, Thrown, Value};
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

/// `Twig\Tests\FindingsArrayAccess`: an `ArrayAccess` over `['a', 'b',
/// 'c']` that is not `Traversable`; `FindingsCountableArrayAccess` adds
/// `Countable` (`count()` is 3).
#[derive(Debug)]
pub struct FindingsArrayAccess {
    countable: bool,
}

impl PhpObject for FindingsArrayAccess {
    fn class(&self) -> &'static str {
        if self.countable {
            "Twig\\Tests\\FindingsCountableArrayAccess"
        } else {
            "Twig\\Tests\\FindingsArrayAccess"
        }
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        let is = |name: &str| class.eq_ignore_ascii_case(name);
        is("ArrayAccess")
            || (self.countable && (is("Countable") || is("Twig\\Tests\\FindingsArrayAccess")))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(Ok(letter(offset).map_or(Value::Null, Value::from)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(Ok(letter(offset).is_some()))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        self.countable.then_some(Ok(3))
    }
}

fn letter(offset: &Value) -> Option<&'static str> {
    match offset {
        Value::Int(i) => ["a", "b", "c"].get(usize::try_from(*i).ok()?).copied(),
        _ => None,
    }
}

/// `array_access()`: a new `FindingsArrayAccess`.
#[expect(clippy::unnecessary_wraps, reason = "a template function returns `R`")]
pub fn array_access(_call: &Call<'_>, _arguments: Vec<Value>) -> R {
    Ok(Value::new_object(FindingsArrayAccess { countable: false }))
}

/// `countable_array_access()`: a new `FindingsCountableArrayAccess`.
#[expect(clippy::unnecessary_wraps, reason = "a template function returns `R`")]
pub fn countable_array_access(_call: &Call<'_>, _arguments: Vec<Value>) -> R {
    Ok(Value::new_object(FindingsArrayAccess { countable: true }))
}
