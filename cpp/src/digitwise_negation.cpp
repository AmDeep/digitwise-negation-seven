#include "digitwise_negation.hpp"

#include <algorithm>
#include <numeric>
#include <stdexcept>
#include <vector>

namespace digitwise_negation_seven {
namespace {

void validate_decimal(std::string_view text) {
    if (text.empty()) {
        throw std::invalid_argument("input must contain at least one decimal digit");
    }
    for (std::size_t i = 0; i < text.size(); ++i) {
        if (text[i] < '0' || text[i] > '9') {
            throw std::invalid_argument("invalid decimal character at byte position " + std::to_string(i));
        }
    }
}

int decode_digit(char ch) {
    if (ch >= '0' && ch <= '9') return ch - '0';
    if (ch >= 'A' && ch <= 'Z') return ch - 'A' + 10;
    if (ch >= 'a' && ch <= 'z') return ch - 'a' + 10;
    return -1;
}

char encode_digit(std::uint32_t digit) {
    return digit < 10 ? static_cast<char>('0' + digit) : static_cast<char>('A' + digit - 10);
}

std::string normalize(std::string_view text) {
    validate_decimal(text);
    const auto first = text.find_first_not_of('0');
    return first == std::string_view::npos ? "0" : std::string(text.substr(first));
}

std::string subtract_small_magnitude(std::string_view raw_prefix, std::uint32_t amount) {
    std::string prefix = normalize(raw_prefix);
    const std::string amount_text = std::to_string(amount);
    const bool prefix_ge_amount = prefix.size() > amount_text.size()
        || (prefix.size() == amount_text.size() && prefix >= amount_text);
    if (!prefix_ge_amount) {
        const auto small_prefix = static_cast<std::uint32_t>(std::stoul(prefix));
        return std::to_string(amount - small_prefix);
    }

    std::size_t index = prefix.size();
    std::uint32_t borrow = amount;
    while (borrow > 0) {
        --index;
        const std::uint8_t take = static_cast<std::uint8_t>(borrow % 10);
        borrow /= 10;
        const std::uint8_t digit = static_cast<std::uint8_t>(prefix[index] - '0');
        if (digit < take) {
            prefix[index] = static_cast<char>('0' + digit + 10 - take);
            ++borrow;
        } else {
            prefix[index] = static_cast<char>('0' + digit - take);
        }
    }
    const auto first = prefix.find_first_not_of('0');
    return first == std::string::npos ? "0" : prefix.substr(first);
}

}  // namespace

std::string transform(std::string_view text, Convention convention) {
    validate_decimal(text);
    const char* table = convention == Convention::UserZeroToSeven ? kUserMap : kLeastResidueMap;
    std::string result;
    result.reserve(text.size());
    for (char ch : text) result.push_back(table[ch - '0']);
    return result;
}

std::uint8_t transformed_remainder(std::string_view text, Convention convention) {
    return streaming_remainder(transform(text, convention));
}

bool transformed_divisible(std::string_view text, Convention convention) {
    return transformed_remainder(text, convention) == 0;
}

std::uint8_t streaming_remainder(std::string_view text) {
    validate_decimal(text);
    std::uint16_t remainder = 0;
    for (char ch : text) remainder = static_cast<std::uint16_t>((remainder * 10 + ch - '0') % 7);
    return static_cast<std::uint8_t>(remainder);
}

std::uint8_t long_division_remainder(std::string_view text) {
    validate_decimal(text);
    std::uint16_t remainder = 0;
    std::uint64_t quotient_digit_sum = 0;
    for (char ch : text) {
        const std::uint16_t partial = static_cast<std::uint16_t>(remainder * 10 + ch - '0');
        const std::uint16_t quotient_digit = partial / 7;
        quotient_digit_sum += quotient_digit;
        remainder = partial % 7;
    }
    volatile std::uint64_t keep_quotient_work = quotient_digit_sum;
    (void)keep_quotient_work;
    return static_cast<std::uint8_t>(remainder);
}

std::uint8_t fused_map_remainder(std::string_view text, Convention convention) {
    validate_decimal(text);
    const char* table = convention == Convention::UserZeroToSeven ? kUserMap : kLeastResidueMap;
    std::uint16_t remainder = 0;
    for (char ch : text) {
        const auto mapped = static_cast<std::uint8_t>(table[ch - '0'] - '0');
        remainder = static_cast<std::uint16_t>((remainder * 10 + mapped) % 7);
    }
    return static_cast<std::uint8_t>(remainder);
}

std::uint8_t weighted_remainder(std::string_view text) {
    validate_decimal(text);
    std::uint16_t weight = 1;
    std::uint16_t sum = 0;
    for (auto it = text.rbegin(); it != text.rend(); ++it) {
        sum = static_cast<std::uint16_t>((sum + (*it - '0') * weight) % 7);
        weight = static_cast<std::uint16_t>((weight * 10) % 7);
    }
    return static_cast<std::uint8_t>(sum);
}

std::uint8_t alternating_three_digit_remainder(std::string_view text) {
    validate_decimal(text);
    std::size_t end = text.size();
    std::size_t block_index = 0;
    std::int32_t sum = 0;
    while (end > 0) {
        const std::size_t start = end > 3 ? end - 3 : 0;
        std::int32_t block = 0;
        for (std::size_t i = start; i < end; ++i) block = block * 10 + text[i] - '0';
        sum += block_index % 2 == 0 ? block : -block;
        sum %= 7;
        end = start;
        ++block_index;
    }
    return static_cast<std::uint8_t>((sum % 7 + 7) % 7);
}

bool repeated_reduction_divisible(std::string_view text) {
    std::string value = normalize(text);
    while (value.size() > 1) {
        const std::size_t split = value.size() - 1;
        const std::uint32_t last = static_cast<std::uint32_t>(value[split] - '0');
        value = subtract_small_magnitude(std::string_view(value).substr(0, split), 2 * last);
    }
    return (value[0] - '0') % 7 == 0;
}

std::string transform_radix(
    std::string_view text,
    std::uint32_t base,
    std::uint32_t modulus,
    std::int64_t multiplier) {
    if (base < 2 || base > 36 || modulus < 2 || modulus > base) {
        throw std::invalid_argument("require 2 <= modulus <= base <= 36");
    }
    const auto unit = static_cast<std::uint32_t>((multiplier % static_cast<std::int64_t>(modulus)
        + static_cast<std::int64_t>(modulus)) % static_cast<std::int64_t>(modulus));
    if (std::gcd(unit, modulus) != 1) {
        throw std::invalid_argument("multiplier must be relatively prime to modulus");
    }
    if (text.empty()) throw std::invalid_argument("input must contain at least one digit");
    std::string result;
    result.reserve(text.size());
    for (std::size_t i = 0; i < text.size(); ++i) {
        const int digit = decode_digit(text[i]);
        if (digit < 0) throw std::invalid_argument("invalid radix digit at byte position " + std::to_string(i));
        if (static_cast<std::uint32_t>(digit) >= base) throw std::invalid_argument("digit exceeds radix");
        result.push_back(encode_digit((unit * static_cast<std::uint32_t>(digit)) % modulus));
    }
    return result;
}

std::uint32_t radix_remainder(std::string_view text, std::uint32_t base, std::uint32_t modulus) {
    if (base < 2 || base > 36 || modulus < 2) throw std::invalid_argument("invalid base or modulus");
    if (text.empty()) throw std::invalid_argument("input must contain at least one digit");
    std::uint64_t remainder = 0;
    for (std::size_t i = 0; i < text.size(); ++i) {
        const int digit = decode_digit(text[i]);
        if (digit < 0) throw std::invalid_argument("invalid radix digit at byte position " + std::to_string(i));
        if (static_cast<std::uint32_t>(digit) >= base) throw std::invalid_argument("digit exceeds radix");
        remainder = (remainder * base + static_cast<std::uint32_t>(digit)) % modulus;
    }
    return static_cast<std::uint32_t>(remainder);
}

DigitRng::DigitRng(std::uint64_t seed)
    : state_(seed == 0 ? 0x9e3779b97f4a7c15ULL : seed) {}

std::uint64_t DigitRng::next_u64() {
    std::uint64_t x = state_;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    state_ = x;
    return x;
}

std::uint8_t DigitRng::decimal_digit() {
    return static_cast<std::uint8_t>(next_u64() % 10);
}

std::string DigitRng::decimal_string(std::size_t length) {
    if (length == 0) throw std::invalid_argument("length must be positive");
    std::string result;
    result.reserve(length);
    result.push_back(static_cast<char>('1' + next_u64() % 9));
    for (std::size_t i = 1; i < length; ++i) result.push_back(static_cast<char>('0' + decimal_digit()));
    return result;
}

}  // namespace digitwise_negation_seven
