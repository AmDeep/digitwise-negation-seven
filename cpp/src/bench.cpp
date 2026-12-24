#include "digitwise_negation.hpp"

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <functional>
#include <iostream>
#include <string>
#include <vector>

using namespace digitwise_negation_seven;

namespace {
using Clock = std::chrono::steady_clock;
using Method = std::pair<const char*, std::function<std::uint8_t(std::string_view)>>;
constexpr std::uint64_t kSeed = 0x5eed0715ULL;
constexpr std::uint64_t kTargetNanos = 10'000'000;

std::uint64_t time_once(const Method& method, const std::string& input) {
    volatile std::uint8_t warmup = method.second(input);
    (void)warmup;
    const auto start = Clock::now();
    volatile std::uint8_t result = method.second(input);
    (void)result;
    return static_cast<std::uint64_t>(
        std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now() - start).count());
}

}

int main() {
    constexpr std::size_t lengths[] = {8, 32, 128, 512, 2048, 8192, 16384};
    DigitRng rng(kSeed);
    std::cout << "language,method,digits,input_index,run,iterations,ns_per_call\n";
    for (std::size_t length : lengths) {
        std::vector<std::string> inputs;
        for (int i = 0; i < 5; ++i) inputs.push_back(rng.decimal_string(length));
        for (std::size_t input_index = 0; input_index < inputs.size(); ++input_index) {
            const auto& input = inputs[input_index];
            std::vector<Method> methods{
                {"materialized_user_map", [](auto s) { return transformed_remainder(s, Convention::UserZeroToSeven); }},
                {"materialized_least_map", [](auto s) { return transformed_remainder(s, Convention::LeastResidue); }},
                {"fused_user_map", [](auto s) { return fused_map_remainder(s, Convention::UserZeroToSeven); }},
                {"streaming_remainder", [](auto s) { return streaming_remainder(s); }},
                {"long_division_remainder", [](auto s) { return long_division_remainder(s); }},
                {"weighted_digit_sum", [](auto s) { return weighted_remainder(s); }},
                {"alternating_three_digit_blocks", [](auto s) { return alternating_three_digit_remainder(s); }},
            };
            if (length <= 8192) {
                methods.emplace_back("repeated_q_minus_2r", [](auto s) {
                    return static_cast<std::uint8_t>(repeated_reduction_divisible(s));
                });
            }
            if (length <= 18) {
                const auto parsed = std::stoull(input);
                methods.emplace_back("native_u64_parse_mod", [](auto s) {
                    return static_cast<std::uint8_t>(std::stoull(std::string(s)) % 7);
                });
                methods.emplace_back("native_u64_preparsed_mod", [parsed](auto) {
                    return static_cast<std::uint8_t>(parsed % 7);
                });
            }
            for (const auto& method : methods) {
                const auto estimate = std::max<std::uint64_t>(1, time_once(method, input));
                const std::uint64_t iterations = std::clamp<std::uint64_t>(kTargetNanos / estimate, 1, 1'000'000);
                for (int run = 0; run < 3; ++run) {
                    const auto start = Clock::now();
                    volatile std::uint8_t output = 0;
                    for (std::uint64_t j = 0; j < iterations; ++j) output ^= method.second(input);
                    (void)output;
                    const auto elapsed = static_cast<std::uint64_t>(
                        std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now() - start).count());
                    std::cout << "cpp," << method.first << "," << length << "," << input_index << ","
                              << run << "," << iterations << "," << elapsed / iterations << "\n";
                }
            }
        }
    }
}
