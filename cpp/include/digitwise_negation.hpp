#pragma once

#include <cstdint>
#include <cstddef>
#include <string>
#include <string_view>

namespace digitwise_negation_seven {

enum class Convention { UserZeroToSeven, LeastResidue };

inline constexpr char kUserMap[] = "7654321065";
inline constexpr char kLeastResidueMap[] = "0654321065";
inline constexpr std::uint64_t kTestSeed = 0x7d17157e57ULL;

std::string transform(std::string_view text, Convention convention);
std::uint8_t transformed_remainder(std::string_view text, Convention convention);
bool transformed_divisible(std::string_view text, Convention convention);
std::uint8_t streaming_remainder(std::string_view text);
std::uint8_t long_division_remainder(std::string_view text);
std::uint8_t fused_map_remainder(std::string_view text, Convention convention);
std::uint8_t weighted_remainder(std::string_view text);
std::uint8_t alternating_three_digit_remainder(std::string_view text);
bool repeated_reduction_divisible(std::string_view text);

std::string transform_radix(std::string_view text, std::uint32_t base, std::uint32_t modulus, std::int64_t multiplier);
std::uint32_t radix_remainder(std::string_view text, std::uint32_t base, std::uint32_t modulus);

class DigitRng {
public:
    explicit DigitRng(std::uint64_t seed);
    std::uint64_t next_u64();
    std::uint8_t decimal_digit();
    std::string decimal_string(std::size_t length);

private:
    std::uint64_t state_;
};

}  // namespace digitwise_negation_seven
