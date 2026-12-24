//! Decimal digit algorithms used to test divisibility by seven.
//!
//! Input is a non-empty ASCII decimal string. Leading zeroes are accepted.
//! The digit transforms preserve the input width; integer interpretation
//! naturally ignores leading zeroes.

use std::fmt;

pub const USER_MAP: [u8; 10] = [7, 6, 5, 4, 3, 2, 1, 0, 6, 5];
pub const LEAST_RESIDUE_MAP: [u8; 10] = [0, 6, 5, 4, 3, 2, 1, 0, 6, 5];
pub const TEST_SEED: u64 = 0x7d1_715_7e57;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MapConvention {
    /// Maps input zero to 7, matching the paper's original convention.
    UserZeroToSeven,
    /// Maps each digit to the least non-negative representative modulo 7.
    LeastResidue,
}

impl MapConvention {
    fn table(self) -> &'static [u8; 10] {
        match self {
            Self::UserZeroToSeven => &USER_MAP,
            Self::LeastResidue => &LEAST_RESIDUE_MAP,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DigitError {
    pub position: usize,
    pub byte: u8,
}

impl fmt::Display for DigitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid decimal byte {:?} at byte position {}",
            self.byte, self.position
        )
    }
}

impl std::error::Error for DigitError {}

fn checked_digits(text: &str) -> Result<&[u8], DigitError> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err(DigitError {
            position: 0,
            byte: 0,
        });
    }
    for (position, &byte) in bytes.iter().enumerate() {
        if !byte.is_ascii_digit() {
            return Err(DigitError { position, byte });
        }
    }
    Ok(bytes)
}

fn normalized(text: &str) -> Result<String, DigitError> {
    let bytes = checked_digits(text)?;
    let first = bytes.iter().position(|&digit| digit != b'0');
    Ok(match first {
        Some(index) => text[index..].to_owned(),
        None => "0".to_owned(),
    })
}

pub fn transform(text: &str, convention: MapConvention) -> Result<String, DigitError> {
    let bytes = checked_digits(text)?;
    let table = convention.table();
    let output: Vec<u8> = bytes
        .iter()
        .map(|digit| b'0' + table[(digit - b'0') as usize])
        .collect();
    // Every table entry is an ASCII decimal digit by construction.
    Ok(String::from_utf8(output).expect("digit maps produce valid ASCII"))
}

pub fn transformed_remainder(text: &str, convention: MapConvention) -> Result<u8, DigitError> {
    let transformed = transform(text, convention)?;
    streaming_remainder(&transformed)
}

pub fn transformed_divisible(text: &str, convention: MapConvention) -> Result<bool, DigitError> {
    Ok(transformed_remainder(text, convention)? == 0)
}

pub fn streaming_remainder(text: &str) -> Result<u8, DigitError> {
    let bytes = checked_digits(text)?;
    let mut remainder = 0u16;
    for &byte in bytes {
        remainder = (remainder * 10 + u16::from(byte - b'0')) % 7;
    }
    Ok(remainder as u8)
}

/// Performs the long-division step, including the discarded quotient digit.
pub fn long_division_remainder(text: &str) -> Result<u8, DigitError> {
    let bytes = checked_digits(text)?;
    let mut remainder = 0u16;
    let mut quotient_digit_sum = 0u64;
    for &byte in bytes {
        let partial = remainder * 10 + u16::from(byte - b'0');
        let quotient_digit = partial / 7;
        quotient_digit_sum += u64::from(quotient_digit);
        remainder = partial % 7;
    }
    std::hint::black_box(quotient_digit_sum);
    Ok(remainder as u8)
}

/// Fused digit mapping and Horner remainder; does not allocate a transformed string.
pub fn fused_map_remainder(text: &str, convention: MapConvention) -> Result<u8, DigitError> {
    let bytes = checked_digits(text)?;
    let table = convention.table();
    let mut remainder = 0u16;
    for &byte in bytes {
        let mapped = table[(byte - b'0') as usize];
        remainder = (remainder * 10 + u16::from(mapped)) % 7;
    }
    Ok(remainder as u8)
}

/// Weighted digit sum using 10^i mod 7, reading positions from the right.
pub fn weighted_remainder(text: &str) -> Result<u8, DigitError> {
    let bytes = checked_digits(text)?;
    let mut weight = 1u16;
    let mut sum = 0u16;
    for &byte in bytes.iter().rev() {
        sum = (sum + u16::from(byte - b'0') * weight) % 7;
        weight = (weight * 10) % 7;
    }
    Ok(sum as u8)
}

/// Alternating three-digit blocks, summed from the least-significant end.
pub fn alternating_three_digit_remainder(text: &str) -> Result<u8, DigitError> {
    let bytes = checked_digits(text)?;
    let mut end = bytes.len();
    let mut block_index = 0usize;
    let mut sum = 0i32;
    while end > 0 {
        let start = end.saturating_sub(3);
        let mut block = 0i32;
        for &byte in &bytes[start..end] {
            block = block * 10 + i32::from(byte - b'0');
        }
        if block_index % 2 == 0 {
            sum += block;
        } else {
            sum -= block;
        }
        sum %= 7;
        end = start;
        block_index += 1;
    }
    Ok(sum.rem_euclid(7) as u8)
}

/// Repeated q - 2r reduction. Only divisibility, not the exact remainder, is preserved.
pub fn repeated_reduction_divisible(text: &str) -> Result<bool, DigitError> {
    let mut value = normalized(text)?;
    while value.len() > 1 {
        let split = value.len() - 1;
        let prefix = &value[..split];
        let last = u32::from(value.as_bytes()[split] - b'0');
        value = subtract_small_magnitude(prefix, 2 * last);
    }
    Ok((value.as_bytes()[0] - b'0') % 7 == 0)
}

fn subtract_small_magnitude(prefix: &str, amount: u32) -> String {
    let prefix = prefix.trim_start_matches('0');
    let prefix = if prefix.is_empty() { "0" } else { prefix };
    let amount_text = amount.to_string();
    let prefix_ge_amount = prefix.len() > amount_text.len()
        || (prefix.len() == amount_text.len() && prefix.as_bytes() >= amount_text.as_bytes());
    if !prefix_ge_amount {
        let small_prefix = prefix
            .parse::<u32>()
            .expect("short prefix is bounded by 18");
        return (amount - small_prefix).to_string();
    }

    let mut digits = prefix.as_bytes().to_vec();
    let mut borrow = amount;
    let mut index = digits.len();
    while borrow > 0 {
        index -= 1;
        let take = (borrow % 10) as u8;
        borrow /= 10;
        let current = digits[index] - b'0';
        if current < take {
            digits[index] = current + 10 - take + b'0';
            borrow += 1;
        } else {
            digits[index] = current - take + b'0';
        }
    }
    let result = String::from_utf8(digits).expect("decimal subtraction remains ASCII");
    let first = result.bytes().position(|byte| byte != b'0');
    match first {
        Some(index) => result[index..].to_owned(),
        None => "0".to_owned(),
    }
}

/// General unit-multiplier transform, using least non-negative residues.
/// The condition modulus <= base keeps every output representative a base digit.
pub fn transform_radix(
    text: &str,
    base: u32,
    modulus: u32,
    multiplier: i64,
) -> Result<String, String> {
    if !(2..=36).contains(&base) || modulus < 2 || modulus > base {
        return Err("require 2 <= modulus <= base <= 36".to_owned());
    }
    let unit = multiplier.rem_euclid(i64::from(modulus)) as u32;
    if gcd(unit, modulus) != 1 {
        return Err("multiplier must be relatively prime to modulus".to_owned());
    }
    let mut output = String::with_capacity(text.len());
    let mut saw_digit = false;
    for (position, byte) in text.bytes().enumerate() {
        let digit = decode_digit(byte)
            .ok_or_else(|| format!("invalid radix digit byte {byte:?} at position {position}"))?;
        if digit >= base {
            return Err(format!("digit {digit} is not valid in base {base}"));
        }
        saw_digit = true;
        output.push(encode_digit((unit * digit) % modulus));
    }
    if !saw_digit {
        return Err("input must contain at least one digit".to_owned());
    }
    Ok(output)
}

pub fn radix_remainder(text: &str, base: u32, modulus: u32) -> Result<u32, String> {
    if !(2..=36).contains(&base) || modulus < 2 {
        return Err("require base in 2..=36 and modulus >= 2".to_owned());
    }
    let mut remainder = 0u64;
    let mut saw_digit = false;
    for (position, byte) in text.bytes().enumerate() {
        let digit = decode_digit(byte)
            .ok_or_else(|| format!("invalid radix digit byte {byte:?} at position {position}"))?;
        if digit >= base {
            return Err(format!("digit {digit} is not valid in base {base}"));
        }
        saw_digit = true;
        remainder = (remainder * u64::from(base) + u64::from(digit)) % u64::from(modulus);
    }
    if !saw_digit {
        return Err("input must contain at least one digit".to_owned());
    }
    Ok(remainder as u32)
}

pub fn native_remainder_u128(text: &str) -> Result<Option<u8>, DigitError> {
    checked_digits(text)?;
    Ok(text.parse::<u128>().ok().map(|value| (value % 7) as u8))
}

pub fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

fn decode_digit(byte: u8) -> Option<u32> {
    match byte {
        b'0'..=b'9' => Some(u32::from(byte - b'0')),
        b'A'..=b'Z' => Some(u32::from(byte - b'A' + 10)),
        b'a'..=b'z' => Some(u32::from(byte - b'a' + 10)),
        _ => None,
    }
}

fn encode_digit(digit: u32) -> char {
    match digit {
        0..=9 => char::from(b'0' + digit as u8),
        _ => char::from(b'A' + (digit - 10) as u8),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DigitRng {
    state: u64,
}

impl DigitRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn decimal_digit(&mut self) -> u8 {
        (self.next_u64() % 10) as u8
    }

    pub fn decimal_string(&mut self, length: usize) -> String {
        assert!(length > 0);
        let mut result = String::with_capacity(length);
        result.push(char::from(b'1' + (self.next_u64() % 9) as u8));
        for _ in 1..length {
            result.push(char::from(b'0' + self.decimal_digit()));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_fast_methods(input: &str, expected: u8) {
        assert_eq!(
            transformed_remainder(input, MapConvention::UserZeroToSeven).unwrap(),
            (7 - expected) % 7
        );
        assert_eq!(
            transformed_remainder(input, MapConvention::LeastResidue).unwrap(),
            (7 - expected) % 7
        );
        assert_eq!(
            fused_map_remainder(input, MapConvention::UserZeroToSeven).unwrap(),
            (7 - expected) % 7
        );
        assert_eq!(
            fused_map_remainder(input, MapConvention::LeastResidue).unwrap(),
            (7 - expected) % 7
        );
        assert_eq!(streaming_remainder(input).unwrap(), expected);
        assert_eq!(long_division_remainder(input).unwrap(), expected);
        assert_eq!(weighted_remainder(input).unwrap(), expected);
        assert_eq!(alternating_three_digit_remainder(input).unwrap(), expected);
    }

    #[test]
    fn maps_examples_zero_and_input_errors() {
        assert_eq!(DigitRng::new(TEST_SEED).decimal_string(8), "23265508");
        assert_eq!(DigitRng::new(0x5eed_0715).decimal_string(8), "79251934");
        assert_eq!(
            transform("63", MapConvention::UserZeroToSeven).unwrap(),
            "14"
        );
        assert_eq!(
            transform("91", MapConvention::UserZeroToSeven).unwrap(),
            "56"
        );
        assert_eq!(
            transform("168", MapConvention::UserZeroToSeven).unwrap(),
            "616"
        );
        assert_eq!(
            transform("700", MapConvention::UserZeroToSeven).unwrap(),
            "077"
        );
        assert_eq!(
            transform("700", MapConvention::LeastResidue).unwrap(),
            "000"
        );
        assert_eq!(
            transformed_divisible("0", MapConvention::UserZeroToSeven).unwrap(),
            true
        );
        assert!(transform("", MapConvention::LeastResidue).is_err());
        assert!(streaming_remainder("12x3").is_err());
    }

    #[test]
    fn radix_modulus_generalization_obeys_unit_congruence() {
        for (base, modulus, multiplier, input) in [
            (10, 7, -1, "1234567890"),
            (10, 3, -1, "987654321"),
            (16, 7, -1, "FEDCBA9876543210"),
            (12, 11, -1, "B0A987654321"),
        ] {
            let transformed = transform_radix(input, base, modulus, multiplier).unwrap();
            let n = radix_remainder(input, base, modulus).unwrap();
            let mapped = radix_remainder(&transformed, base, modulus).unwrap();
            let expected =
                ((i64::from(multiplier) * i64::from(n)).rem_euclid(i64::from(modulus))) as u32;
            assert_eq!(mapped, expected);
        }
        assert!(transform_radix("123", 10, 11, -1).is_err());
        assert!(transform_radix("12", 10, 7, 7).is_err());
    }

    #[test]
    fn exhaustive_zero_through_one_million_matches_native_remainder() {
        let mut checks = 0usize;
        for value in 0u32..=1_000_000 {
            let text = value.to_string();
            check_fast_methods(&text, (value % 7) as u8);
            assert_eq!(
                repeated_reduction_divisible(&text).unwrap(),
                value % 7 == 0,
                "{text}"
            );
            assert_eq!(
                native_remainder_u128(&text).unwrap(),
                Some((value % 7) as u8)
            );
            checks += 1;
        }
        assert_eq!(checks, 1_000_001);
    }

    #[test]
    fn seeded_random_and_structured_large_inputs_match() {
        let mut rng = DigitRng::new(TEST_SEED);
        for _ in 0..3_250 {
            let length = 1 + (rng.next_u64() % 2_000) as usize;
            let input = rng.decimal_string(length);
            let expected = streaming_remainder(&input).unwrap();
            check_fast_methods(&input, expected);
            assert_eq!(
                repeated_reduction_divisible(&input).unwrap(),
                expected == 0,
                "repeated q-2r: {} digits",
                input.len()
            );
        }
        let mut structured_count = 0usize;
        let lengths = [1usize, 2, 3, 8, 9, 10, 31, 100, 1_000, 5_000];
        for index in 0..45 {
            let length = lengths[index % lengths.len()];
            let digit = char::from(b'0' + (index % 10) as u8);
            let repeated = digit.to_string().repeat(length);
            check_fast_methods(&repeated, streaming_remainder(&repeated).unwrap());

            let leading_seven = format!("7{}", "0".repeat(length.saturating_sub(1)));
            check_fast_methods(&leading_seven, streaming_remainder(&leading_seven).unwrap());

            let pair = if index % 2 == 0 { "70" } else { "96" };
            let alternating: String = pair.chars().cycle().take(length).collect();
            check_fast_methods(&alternating, streaming_remainder(&alternating).unwrap());

            for text in [&repeated, &leading_seven, &alternating] {
                assert_eq!(
                    repeated_reduction_divisible(text).unwrap(),
                    streaming_remainder(text).unwrap() == 0
                );
                structured_count += 1;
            }
        }
        assert_eq!(structured_count, 135);
        assert_eq!(1_000_001 + 3_250 + structured_count, 1_003_386);
    }
}
