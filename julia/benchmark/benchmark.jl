using DigitwiseNegationSeven

const LENGTHS = [8, 32, 128, 512, 2_048, 8_192, 16_384]
const BENCH_SEED = UInt64(0x5eed0715)
const TARGET_BATCH_NS = UInt64(10_000_000)
const SINK = Ref(0)

function timed_once(method, input)
    method(input)
    started = time_ns()
    method(input)
    return max(UInt64(1), time_ns() - started)
end

function main()
    println("language,method,digits,input_index,run,iterations,ns_per_call")
    rng = DigitRng(BENCH_SEED)
    for n_digits in LENGTHS
        inputs = [decimal_string(rng, n_digits) for _ in 1:5]
        for (input_index, input) in enumerate(inputs)
            parsed_value = parse(BigInt, input)
            methods = Pair{String, Function}[
                "materialized_user_map" => (s -> transformed_remainder(s, UserZeroToSeven)),
                "materialized_least_map" => (s -> transformed_remainder(s, LeastResidue)),
                "fused_user_map" => (s -> fused_map_remainder(s, UserZeroToSeven)),
                "streaming_remainder" => streaming_remainder,
                "long_division_remainder" => long_division_remainder,
                "weighted_digit_sum" => weighted_remainder,
                "alternating_three_digit_blocks" => alternating_three_digit_remainder,
                "native_bigint_parse_mod" => native_remainder,
                "native_bigint_preparsed_mod" => (_ -> mod(parsed_value, 7)),
            ]
            if n_digits <= 8_192
                push!(methods, "repeated_q_minus_2r" => repeated_reduction_divisible)
            end
            for (name, method) in methods
                estimate = timed_once(method, input)
                iterations = clamp(div(TARGET_BATCH_NS, estimate), UInt64(1), UInt64(1_000_000))
                for run in 0:2
                    started = time_ns()
                    answer = 0
                    for _ in 1:iterations
                        answer ⊻= Int(method(input))
                    end
                    SINK[] ⊻= answer
                    elapsed = max(UInt64(1), time_ns() - started)
                    ns_per_call = div(elapsed, iterations)
                    println("julia,$name,$n_digits,$(input_index - 1),$run,$iterations,$ns_per_call")
                end
            end
        end
    end
end

main()
