#include "digitwise_negation.hpp"

#include <cstdint>
#include <iostream>
#include <stdexcept>
#include <string>
#include <tuple>
#include <vector>

using namespace digitwise_negation_seven;

namespace {
void check_fast_methods(const std::string& input, std::uint8_t expected) {
    const auto negated = static_cast<std::uint8_t>((7 - expected) % 7);
    if (transformed_remainder(input, Convention::UserZeroToSeven) != negated ||
        transformed_remainder(input, Convention::LeastResidue) != negated ||
        fused_map_remainder(input, Convention::UserZeroToSeven) != negated ||
        fused_map_remainder(input, Convention::LeastResidue) != negated ||
        streaming_remainder(input) != expected ||
        long_division_remainder(input) != expected ||
        weighted_remainder(input) != expected ||
        alternating_three_digit_remainder(input) != expected) {
        throw std::runtime_error("method mismatch for input " + input);
    }
}
}

int main() {
    if (DigitRng(kTestSeed).decimal_string(8) != "23265508" ||
        DigitRng(0x5eed0715ULL).decimal_string(8) != "79251934") {
        throw std::runtime_error("seeded digit generator does not match the cross-language fixtures");
    }
    if (transform("63", Convention::UserZeroToSeven) != "14" ||
        transform("91", Convention::UserZeroToSeven) != "56" ||
        transform("168", Convention::UserZeroToSeven) != "616" ||
        transform("700", Convention::UserZeroToSeven) != "077" ||
        transform("700", Convention::LeastResidue) != "000") {
        throw std::runtime_error("published example mismatch");
    }
    if (transform_radix("1234567890", 10, 7, -1) != "6543210650") {
        throw std::runtime_error("radix generalization map mismatch");
    }
    for (const auto& item : std::vector<std::tuple<std::string, std::uint32_t, std::uint32_t, std::int64_t>>{
             {"1234567890", 10, 7, -1},
             {"987654321", 10, 3, -1},
             {"FEDCBA9876543210", 16, 7, -1},
             {"B0A987654321", 12, 11, -1}}) {
        const auto& [input, base, modulus, multiplier] = item;
        const std::string mapped = transform_radix(input, base, modulus, multiplier);
        const auto original_remainder = radix_remainder(input, base, modulus);
        const auto mapped_remainder = radix_remainder(mapped, base, modulus);
        const auto expected = static_cast<std::uint32_t>(
            (multiplier * original_remainder % modulus + modulus) % modulus);
        if (mapped_remainder != expected) throw std::runtime_error("generalized congruence failed");
    }
    bool rejected = false;
    try { (void)transform_radix("123", 10, 11, -1); } catch (const std::invalid_argument&) { rejected = true; }
    if (!rejected) throw std::runtime_error("unsupported one-digit modulus accepted");
    rejected = false;
    try { (void)streaming_remainder("12x"); } catch (const std::invalid_argument&) { rejected = true; }
    if (!rejected) throw std::runtime_error("invalid decimal input accepted");

    std::uint64_t exhaustive = 0;
    for (std::uint32_t value = 0; value <= 1'000'000; ++value) {
        const std::string input = std::to_string(value);
        check_fast_methods(input, static_cast<std::uint8_t>(value % 7));
        if (repeated_reduction_divisible(input) != (value % 7 == 0)) {
            throw std::runtime_error("repeated reduction mismatch for " + input);
        }
        ++exhaustive;
    }
    if (exhaustive != 1'000'001) throw std::runtime_error("wrong exhaustive case count");

    DigitRng random(kTestSeed);
    for (std::size_t i = 0; i < 3'250; ++i) {
        const std::size_t length = 1 + random.next_u64() % 2'000;
        const std::string input = random.decimal_string(length);
        const auto expected = streaming_remainder(input);
        check_fast_methods(input, expected);
        if (repeated_reduction_divisible(input) != (expected == 0)) {
            throw std::runtime_error("random repeated-reduction mismatch");
        }
    }
    const std::vector<std::size_t> lengths{1, 2, 3, 8, 9, 10, 31, 100, 1'000, 5'000};
    std::size_t structured = 0;
    for (std::size_t i = 0; i < 45; ++i) {
        const std::size_t length = lengths[i % lengths.size()];
        const std::string repeated(length, static_cast<char>('0' + i % 10));
        const std::string leading_seven = "7" + std::string(length - 1, '0');
        std::string alternating;
        alternating.reserve(length);
        const std::string pair = i % 2 == 0 ? "70" : "96";
        for (std::size_t j = 0; j < length; ++j) alternating.push_back(pair[j % 2]);
        const std::vector<std::string> edge_cases{repeated, leading_seven, alternating};
        for (const std::string& input : edge_cases) {
            const auto expected = streaming_remainder(input);
            check_fast_methods(input, expected);
            if (repeated_reduction_divisible(input) != (expected == 0)) {
                throw std::runtime_error("structured repeated-reduction mismatch");
            }
            ++structured;
        }
    }
    if (structured != 135 || exhaustive + 3'250 + structured != 1'003'386) {
        throw std::runtime_error("case count mismatch");
    }
    std::cout << "C++ tests passed: " << exhaustive + 3'250 + structured
              << " cases across every tested divisibility method\n";
}
