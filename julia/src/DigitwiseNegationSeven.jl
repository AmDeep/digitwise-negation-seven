module DigitwiseNegationSeven

export Convention, UserZeroToSeven, LeastResidue, USER_MAP, LEAST_RESIDUE_MAP, transform, transformed_remainder,
       transformed_divisible, streaming_remainder, long_division_remainder,
       fused_map_remainder, weighted_remainder, alternating_three_digit_remainder,
       repeated_reduction_divisible, transform_radix, radix_remainder,
       native_remainder, DigitRng, decimal_string, next_u64!, TEST_SEED

const USER_MAP = UInt8[7, 6, 5, 4, 3, 2, 1, 0, 6, 5]
const LEAST_RESIDUE_MAP = UInt8[0, 6, 5, 4, 3, 2, 1, 0, 6, 5]
const TEST_SEED = UInt64(0x7d17157e57)

@enum Convention UserZeroToSeven LeastResidue

function checked_digits(text::AbstractString)
    isempty(text) && throw(ArgumentError("input must contain at least one decimal digit"))
    codeunits(text)
    all(c -> UInt8('0') <= c <= UInt8('9'), codeunits(text)) ||
        throw(ArgumentError("input must contain only ASCII decimal digits"))
    return codeunits(text)
end

table(convention::Convention) = convention == UserZeroToSeven ? USER_MAP : LEAST_RESIDUE_MAP

function transform(text::AbstractString, convention::Convention=UserZeroToSeven)
    digits = checked_digits(text)
    mapping = table(convention)
    return String(UInt8[UInt8('0') + mapping[Int(digit - UInt8('0')) + 1] for digit in digits])
end

function streaming_remainder(text::AbstractString)
    remainder = 0
    for digit in checked_digits(text)
        remainder = (remainder * 10 + Int(digit - UInt8('0'))) % 7
    end
    return UInt8(remainder)
end

transformed_remainder(text::AbstractString, convention::Convention=UserZeroToSeven) =
    streaming_remainder(transform(text, convention))
transformed_divisible(text::AbstractString, convention::Convention=UserZeroToSeven) =
    transformed_remainder(text, convention) == 0

function fused_map_remainder(text::AbstractString, convention::Convention=UserZeroToSeven)
    mapping = table(convention)
    remainder = 0
    for digit in checked_digits(text)
        mapped = mapping[Int(digit - UInt8('0')) + 1]
        remainder = (remainder * 10 + Int(mapped)) % 7
    end
    return UInt8(remainder)
end

function long_division_remainder(text::AbstractString)
    remainder = 0
    quotient_digit_sum = 0
    for digit in checked_digits(text)
        partial = remainder * 10 + Int(digit - UInt8('0'))
        quotient_digit_sum += partial ÷ 7
        remainder = partial % 7
    end
    return UInt8(remainder)
end

function weighted_remainder(text::AbstractString)
    digits = checked_digits(text)
    weight = 1
    sum = 0
    for digit in Iterators.reverse(digits)
        sum = (sum + Int(digit - UInt8('0')) * weight) % 7
        weight = (weight * 10) % 7
    end
    return UInt8(sum)
end

function alternating_three_digit_remainder(text::AbstractString)
    digits = checked_digits(text)
    ending = length(digits)
    block_index = 0
    sum = 0
    while ending > 0
        starting = max(1, ending - 2)
        block = 0
        for index in starting:ending
            block = block * 10 + Int(digits[index] - UInt8('0'))
        end
        sum += iseven(block_index) ? block : -block
        sum %= 7
        ending = starting - 1
        block_index += 1
    end
    return UInt8(mod(sum, 7))
end

function repeated_reduction_divisible(text::AbstractString)
    checked_digits(text)
    value = parse(BigInt, text)
    while abs(value) >= 10
        prefix, last = divrem(value, 10)
        value = abs(prefix - 2last)
    end
    return mod(value, 7) == 0
end

function decode_digit(character::Char)
    if '0' <= character <= '9'
        return Int(character - '0')
    elseif 'A' <= character <= 'Z'
        return Int(character - 'A') + 10
    elseif 'a' <= character <= 'z'
        return Int(character - 'a') + 10
    end
    return nothing
end

function encode_digit(digit::Integer)
    return digit < 10 ? Char(Int('0') + digit) : Char(Int('A') + digit - 10)
end

function transform_radix(
    text::AbstractString,
    base::Integer,
    modulus::Integer,
    multiplier::Integer,
)
    2 <= base <= 36 && 2 <= modulus <= base ||
        throw(ArgumentError("require 2 <= modulus <= base <= 36"))
    gcd(multiplier, modulus) == 1 ||
        throw(ArgumentError("multiplier must be relatively prime to modulus"))
    isempty(text) && throw(ArgumentError("input must contain at least one digit"))
    unit = mod(multiplier, modulus)
    output = IOBuffer()
    for character in text
        digit = decode_digit(character)
        digit === nothing && throw(ArgumentError("invalid radix digit"))
        digit < base || throw(ArgumentError("digit exceeds radix"))
        print(output, encode_digit(mod(unit * digit, modulus)))
    end
    return String(take!(output))
end

function radix_remainder(text::AbstractString, base::Integer, modulus::Integer)
    2 <= base <= 36 && modulus >= 2 || throw(ArgumentError("invalid base or modulus"))
    isempty(text) && throw(ArgumentError("input must contain at least one digit"))
    remainder = BigInt(0)
    for character in text
        digit = decode_digit(character)
        digit === nothing && throw(ArgumentError("invalid radix digit"))
        digit < base || throw(ArgumentError("digit exceeds radix"))
        remainder = mod(remainder * base + digit, modulus)
    end
    return Int(remainder)
end

function native_remainder(text::AbstractString)
    checked_digits(text)
    return mod(parse(BigInt, String(text)), 7)
end

mutable struct DigitRng
    state::UInt64
    function DigitRng(seed::UInt64)
        new(seed == 0 ? UInt64(0x9e3779b97f4a7c15) : seed)
    end
end

function next_u64!(rng::DigitRng)
    value = rng.state
    value ⊻= value << 13
    value ⊻= value >> 7
    value ⊻= value << 17
    rng.state = value
    return value
end

decimal_digit!(rng::DigitRng) = UInt8(next_u64!(rng) % 10)

function decimal_string(rng::DigitRng, length::Integer)
    length > 0 || throw(ArgumentError("length must be positive"))
    output = Vector{UInt8}(undef, length)
    output[1] = UInt8('1') + UInt8(next_u64!(rng) % 9)
    for index in 2:length
        output[index] = UInt8('0') + decimal_digit!(rng)
    end
    return String(output)
end

end # module
