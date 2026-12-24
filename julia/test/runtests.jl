using Test
using DigitwiseNegationSeven

function check_fast_methods(input, expected)
    negated = mod(7 - expected, 7)
    @test transformed_remainder(input, UserZeroToSeven) == negated
    @test transformed_remainder(input, LeastResidue) == negated
    @test fused_map_remainder(input, UserZeroToSeven) == negated
    @test fused_map_remainder(input, LeastResidue) == negated
    @test streaming_remainder(input) == expected
    @test long_division_remainder(input) == expected
    @test weighted_remainder(input) == expected
    @test alternating_three_digit_remainder(input) == expected
end

@testset "Digitwise negation examples and input validation" begin
    @test decimal_string(DigitRng(TEST_SEED), 8) == "23265508"
    @test decimal_string(DigitRng(UInt64(0x5eed0715)), 8) == "79251934"
    @test transform("63", UserZeroToSeven) == "14"
    @test transform("91", UserZeroToSeven) == "56"
    @test transform("168", UserZeroToSeven) == "616"
    @test transform("700", UserZeroToSeven) == "077"
    @test transform("700", LeastResidue) == "000"
    @test transformed_divisible("0", UserZeroToSeven)
    @test_throws ArgumentError transform("")
    @test_throws ArgumentError streaming_remainder("12x")
end

@testset "Radix/modulus generalization" begin
    for (base, modulus, multiplier, input) in [
        (10, 7, -1, "1234567890"),
        (10, 3, -1, "987654321"),
        (16, 7, -1, "FEDCBA9876543210"),
        (12, 11, -1, "B0A987654321"),
    ]
        mapped = transform_radix(input, base, modulus, multiplier)
        expected = mod(multiplier * radix_remainder(input, base, modulus), modulus)
        @test radix_remainder(mapped, base, modulus) == expected
    end
    @test_throws ArgumentError transform_radix("123", 10, 11, -1)
    @test_throws ArgumentError transform_radix("12", 10, 7, 7)
end

@testset "Exhaustive 0 through 1,000,000" begin
    for value in 0:1_000_000
        text = string(value)
        expected = UInt8(value % 7)
        check_fast_methods(text, expected)
        @test repeated_reduction_divisible(text) == (value % 7 == 0)
        @test native_remainder(text) == expected
    end
end

@testset "Seeded random and structured large inputs" begin
    rng = DigitRng(TEST_SEED)
    for _ in 1:3_250
        length = 1 + Int(next_u64!(rng) % 2_000)
        input = decimal_string(rng, length)
        expected = streaming_remainder(input)
        check_fast_methods(input, expected)
        @test repeated_reduction_divisible(input) == (expected == 0)
        @test native_remainder(input) == expected
    end
    lengths = [1, 2, 3, 8, 9, 10, 31, 100, 1_000, 5_000]
    structured_count = 0
    for index in 0:44
        n_digits = lengths[mod(index, Base.length(lengths)) + 1]
        repeated = repeat(string(mod(index, 10)), n_digits)
        leading_seven = "7" * repeat("0", n_digits - 1)
        pair = iseven(index) ? "70" : "96"
        alternating = String([pair[mod(j, 2) + 1] for j in 0:n_digits-1])
        for input in (repeated, leading_seven, alternating)
            expected = streaming_remainder(input)
            check_fast_methods(input, expected)
            @test repeated_reduction_divisible(input) == (expected == 0)
            @test native_remainder(input) == expected
            structured_count += 1
        end
    end
    @test structured_count == 135
    @test 1_000_001 + 3_250 + structured_count == 1_003_386
end
