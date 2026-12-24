//! Converts Python integer literals too large for a `u64` to decimal.
//!
//! The bit packing and decimal conversion routines are vendored from
//! [`num-bigint` 0.4.8] under the MIT license (see `src/biguint/convert.rs` and
//! `src/biguint/division.rs`).
//!
//! `num-bigint` parses integers into binary words, even for decimal input.
//! ty interns the decimal spelling, so we can use decimal input directly.
//! For other bases we pack the digits into a temporary vector of binary words
//! and divide it in place to extract decimal digits.
//!
//! Conversion by repeated single-word division takes quadratic time in the
//! number of digits. At 32 words, `num-bigint` switches to divide-and-conquer.
//! We use repeated division for all supported sizes. To keep large literals
//! from making type checking prohibitively slow, we limit the number of
//! significant digits we pass to the conversion routine.
//!
//! [`num-bigint` 0.4.8]: https://github.com/rust-num/num-bigint/tree/65330056d6c00def4c6cda78c87453f4c2a76913/src/biguint

// Copyright (c) 2014 The Rust Project Developers
//
// Permission is hereby granted, free of charge, to any
// person obtaining a copy of this software and associated
// documentation files (the "Software"), to deal in the
// Software without restriction, including without
// limitation the rights to use, copy, modify, merge,
// publish, distribute, sublicense, and/or sell copies of
// the Software, and to permit persons to whom the Software
// is furnished to do so, subject to the following
// conditions:
//
// The above copyright notice and this permission notice
// shall be included in all copies or substantial portions
// of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
// TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
// SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
// IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
// DEALINGS IN THE SOFTWARE.

use compact_str::CompactString;

/// We infer `int` when the magnitude exceeds this many decimal digits, regardless
/// of the source base. This bounds the quadratic cost of decimal conversion and
/// keeps generated literals within CPython's default decimal digit limit.
const MAX_DECIMAL_DIGITS: usize = 4_300;

/// Returns the decimal spelling of an unsigned integer too large for a `u64`,
/// or `None` if the value is too large to infer a literal type. The input must
/// be a validated token from `Int::as_big_literal`.
pub(super) fn decimal(text: &str) -> Option<CompactString> {
    let bits = match text.as_bytes() {
        [b'0', b'x' | b'X', ..] => 4,
        [b'0', b'o' | b'O', ..] => 3,
        [b'0', b'b' | b'B', ..] => 1,
        // The parser already stripped underscores from decimal literals.
        _ => return (text.len() <= MAX_DECIMAL_DIGITS).then(|| CompactString::new(text)),
    };

    // The lexer has already validated the digits against the base, including
    // Python's optional underscore after the prefix. Strip leading zeros before
    // packing so they don't count against the limit.
    let text = text[2..].trim_start_matches(['0', '_']);
    // A value with n decimal digits fits in 4n bits because 10 < 16. Use this
    // upper bound to limit allocation and conversion work.
    let max_digits = (4 * MAX_DECIMAL_DIGITS).div_ceil(bits as usize);
    let mut digits = Vec::with_capacity(text.len().min(max_digits));
    for byte in text.bytes() {
        let digit = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            b'_' => continue,
            _ => return None,
        };
        if digits.len() == max_digits {
            return None;
        }
        digits.push(digit);
    }
    // Both packing routines consume the least significant digit first.
    digits.reverse();
    let words = if BITS.is_multiple_of(bits) {
        from_bitwise_digits_le(&digits, bits)
    } else {
        from_inexact_bitwise_digits_le(&digits, bits)
    };

    // The bit bound is conservative. Check the exact length in decimal.
    let mut decimal = to_radix_digits_le_small(words);
    if decimal.len() > MAX_DECIMAL_DIGITS {
        return None;
    }
    for digit in &mut decimal {
        *digit += b'0';
    }
    decimal.reverse();
    CompactString::from_utf8(decimal).ok()
}

// As in num-bigint, one digit of the magnitude occupies a machine word.
#[cfg(target_pointer_width = "64")]
type BigDigit = u64;
#[cfg(not(target_pointer_width = "64"))]
type BigDigit = u32;

const BITS: u32 = BigDigit::BITS;
const HALF_BITS: u32 = BITS / 2;
const HALF: BigDigit = (1 << HALF_BITS) - 1;

/// Packs binary or hexadecimal digits that divide evenly into machine words.
fn from_bitwise_digits_le(v: &[u8], bits: u32) -> Vec<BigDigit> {
    debug_assert!(!v.is_empty() && BITS.is_multiple_of(bits));
    let digits_per_big_digit = BITS / bits;
    v.chunks(digits_per_big_digit as usize)
        .map(|chunk| {
            chunk
                .iter()
                .rev()
                .fold(0, |acc, &c| (acc << bits) | BigDigit::from(c))
        })
        .collect()
}

/// Packs octal digits, which can straddle two machine words.
fn from_inexact_bitwise_digits_le(v: &[u8], bits: u32) -> Vec<BigDigit> {
    debug_assert!(!v.is_empty() && !BITS.is_multiple_of(bits));
    let total_bits = v.len() * bits as usize;
    let mut data = Vec::with_capacity(total_bits.div_ceil(BITS as usize));
    let mut d = 0;
    let mut dbits = 0;

    for &c in v {
        d |= BigDigit::from(c) << dbits;
        dbits += bits;

        if dbits >= BITS {
            data.push(d);
            dbits -= BITS;
            // Carry any high bits of the octal digit into the next word.
            d = BigDigit::from(c) >> (bits - dbits);
        }
    }

    // `num-bigint` appends any partial word and then strips high zero words.
    // We already skipped leading zeros, so only the bits carried over from
    // the most significant octal digit can leave us with a high zero word.
    if d != 0 {
        data.push(d);
    }
    data
}

/// Extracts decimal digits from a nonzero magnitude, least significant first.
fn to_radix_digits_le_small(mut digits: Vec<BigDigit>) -> Vec<u8> {
    // We use the portable half-word division routine on every target, including
    // x86 and x86_64 where `num-bigint` uses a full-word divisor and inline
    // assembly. Choose the largest power of ten that fits in half a word so
    // each division extracts as many decimal digits as possible.
    const BASE: BigDigit = BigDigit::pow(10, HALF.ilog10());
    const POWER: u32 = HALF.ilog10();

    let mut res = Vec::with_capacity(digits.len() * BITS as usize / 3 + 1);
    while digits.len() > 1 {
        let mut r = div_rem_digit(&mut digits, BASE);
        for _ in 0..POWER {
            res.push((r % 10) as u8);
            r /= 10;
        }
    }

    let mut r = digits[0];
    while r != 0 {
        res.push((r % 10) as u8);
        r /= 10;
    }
    res
}

/// Divides the magnitude in place by a half-word divisor and returns the remainder.
fn div_rem_digit(digits: &mut Vec<BigDigit>, divisor: BigDigit) -> BigDigit {
    let mut rem = 0;
    for d in digits.iter_mut().rev() {
        (*d, rem) = div_half(rem, *d, divisor);
    }
    // `num-bigint` normalizes the quotient by removing all high zero words.
    // We start with a nonzero high word and divide by a single word, so
    // the quotient can be at most one word shorter.
    if digits.last() == Some(&0) {
        digits.pop();
    }
    rem
}

/// Divides the incoming remainder and the next word in two half-word steps.
/// The remainder is smaller than the half-word divisor, so appending half a
/// word to it keeps each intermediate within one word.
#[inline]
fn div_half(rem: BigDigit, digit: BigDigit, divisor: BigDigit) -> (BigDigit, BigDigit) {
    debug_assert!(rem < divisor && divisor <= HALF);
    let high = (rem << HALF_BITS) | (digit >> HALF_BITS);
    let (hi, rem) = (high / divisor, high % divisor);
    let low = (rem << HALF_BITS) | (digit & HALF);
    let (lo, rem) = (low / divisor, low % divisor);
    ((hi << HALF_BITS) | lo, rem)
}
