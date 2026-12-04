# php2rust-ext-intl

PHP 8.4's `IntlDateFormatter` as it formats on ICU 78.3, for intl-extra's
`format_date`, `format_time` and `format_datetime`. Written from answers
recorded from PHP (`oracle/icu78.Dockerfile`, the compose service
`php-icu78`); no PHP or ICU source code is used. BSD-3-Clause
([LICENSE](LICENSE)).

It is in `ext/` beside `ext/dom` and `ext/iconv`, as PHP's intl extension:
only this repository uses it.

How it works:

- the style patterns (`FULL` ... `SHORT`, date type x time type) are ICU's,
  recorded per locale (`data/date_patterns.tsv`);
- the names in a pattern (months, weekdays, eras, AM/PM, noon, time
  zones) are ICU4X 2.3's, which ships CLDR 48.2, the CLDR of ICU 78.3;
  numbers use ICU4X's digits for the locale;
- the names ICU4X has none for are ICU's, recorded per locale
  (`data/date_names.tsv`: flexible day periods, quarters), and so are the
  pieces of the localized GMT format (`data/date_gmt.tsv`);
- the week rules (`w`, `W`, `Y`, `e`, `c`) are ICU4X's first day of the
  week with CLDR's minimum days (`src/week.rs`);
- the local time of an instant comes from jiff's copy of the IANA time
  zone database, the copy php2rust-date reads.

`scripts/record.sh intl-date` records `tests/data/date.json`;
`scripts/intl_date_patterns.py` writes the three tables from it.

| Contract | Evidence |
|---|---|
| `new IntlDateFormatter($locale, $dateType, $timeType, $timezone, $calendar, $pattern)`: the locale ICU picks for a locale string (aliases, likely scripts, truncation, `@numbers=`), `Locale::getDefault()` and `date_default_timezone_get()` for `null`, the style pattern for an empty pattern, `ValueError` for a locale ICU has no data for, `IntlException` with PHP's messages for a bad date or time type, calendar, time zone or locale length | `probes` (28 locale strings), `errors` (10 calls) |
| `getPattern()`, `getLocale()` (the ICU locale), `getDateType()`, `getTimeType()`, `getCalendar()`, `getTimeZoneId()` | `styles`, `probes` |
| The 25 style patterns of each of ICU's 906 locales | `styles`: 15,800 equal, the refused locales below aside |
| `format()` with an int, a float (`NAN` is `""`) or a `DateTimeInterface` (its instant, in the formatter's zone) | `inputs` (6) |
| Every field ICU knows in every width: eras, years (`y`, `Y`, `u`, `r`), quarters, months, weeks, days, weekdays (`E`, `e`, `c`), AM/PM (`a`), noon (`b`), flexible day periods (`B`), hours (`h`, `H`, `k`, `K`), minutes, seconds, fractions, milliseconds in the day (`A`), Julian days (`g`); `j`, `J`, `C` write nothing; quoting | `corpus`: 110 patterns x 30 locales x 7 instants (1653 to 9999), all 22,680 equal; `periods`: 8 patterns x 10 locales x 11 times around noon and midnight, all equal |
| Time zones: `z`...`zzzz` (with ICU's fallback to the GMT format where a locale has no name, and before 1970), `Z`...`ZZZZZ`, `O`, `OOOO`, `V`, `VV`, `VVV`, `X`...`XXXXX`, `x`...`xxxxx`; IANA zones, their aliases, `GMT+hh:mm` zones | `zones`: 27 fields x 10 locales x 19 zones, winter and summer: all 9,120 of the supported fields equal |
| `TRADITIONAL` for a locale whose calendar is the Gregorian one | `traditional`: 624 equal |

## Differences

These are refused (`Error::Unsupported`), never formatted differently:

- 113 locales (and the locales under them) whose names, day periods or
  digits in ICU4X 2.3's data are not ICU 78.3's, such as `ff`, `gsw`,
  `haw`, `ckb`, `mt`, `yi` (`ICU4X_GAPS` in `src/date_patterns.rs`):
  ICU4X falls back to the root locale's (`PM`, `New York (+0)` where ICU
  writes the locale's words and `GMT-05:00`);
- the `v`, `vvvv` and `VVVV` fields (generic zone names): where ICU names
  the country (`United Kingdom Time`, `Ukraine Time`) ICU4X names a
  short country name or the city (`UK Time`, `Kyiv Time`);
- the `RELATIVE_*` date types (ICU's "today", "yesterday");
- `TRADITIONAL` where the locale's calendar is not the Gregorian one
  (Buddhist for `th`, Persian for `fa` and `ps`, and others);
- locale keywords other than `numbers` (`@calendar=`, `@hours=`, ...),
  the POSIX locales (`C`, `POSIX`), grandfathered tags and `iw` (whose
  ICU patterns are not `he`'s);
- dates before 1582-10-15 (ICU's calendar is Julian before) and after the
  year 9999;
- `IntlCalendar` objects as the calendar, `setPattern()`, `setTimeZone()`,
  `parse()` and the other methods: not written yet (intl-extra does not
  call them).

Dependencies: `icu_calendar`, `icu_datetime`, `icu_decimal`,
`icu_locale`, `icu_locale_core`, `icu_time` (all `~2.3`, kept below 2.4,
which moves to CLDR 49), `fixed_decimal`, `writeable`, `jiff`, and
php2rust/compatibility-tools' php2rust-intl (`Locale::getDefault()`,
`locale_parse()`) and php2rust-date (`DateTimeImmutable`, the default
time zone).
