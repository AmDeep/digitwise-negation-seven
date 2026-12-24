use digitwise_negation_seven::{
    alternating_three_digit_remainder, fused_map_remainder, long_division_remainder,
    native_remainder_u128, repeated_reduction_divisible, streaming_remainder,
    transformed_remainder, weighted_remainder, DigitRng, MapConvention,
};
use std::hint::black_box;
use std::time::{Duration, Instant};

const LENGTHS: [usize; 7] = [8, 32, 128, 512, 2_048, 8_192, 16_384];
const BENCH_SEED: u64 = 0x5eed_0715;
const TARGET_BATCH: Duration = Duration::from_millis(10);

fn time_method<F>(method: &mut F, input: &str) -> u128
where
    F: FnMut(&str) -> u8,
{
    black_box(method(black_box(input)));
    let started = Instant::now();
    black_box(method(black_box(input)));
    started.elapsed().as_nanos()
}

fn main() {
    println!("language,method,digits,input_index,run,iterations,ns_per_call");
    let mut rng = DigitRng::new(BENCH_SEED);
    for length in LENGTHS {
        let inputs: Vec<String> = (0..5).map(|_| rng.decimal_string(length)).collect();
        for (input_index, input) in inputs.iter().enumerate() {
            let mut methods: Vec<(&str, Box<dyn FnMut(&str) -> u8>)> = vec![
                (
                    "materialized_user_map",
                    Box::new(|s| transformed_remainder(s, MapConvention::UserZeroToSeven).unwrap()),
                ),
                (
                    "materialized_least_map",
                    Box::new(|s| transformed_remainder(s, MapConvention::LeastResidue).unwrap()),
                ),
                (
                    "fused_user_map",
                    Box::new(|s| fused_map_remainder(s, MapConvention::UserZeroToSeven).unwrap()),
                ),
                (
                    "streaming_remainder",
                    Box::new(|s| streaming_remainder(s).unwrap()),
                ),
                (
                    "long_division_remainder",
                    Box::new(|s| long_division_remainder(s).unwrap()),
                ),
                (
                    "weighted_digit_sum",
                    Box::new(|s| weighted_remainder(s).unwrap()),
                ),
                (
                    "alternating_three_digit_blocks",
                    Box::new(|s| alternating_three_digit_remainder(s).unwrap()),
                ),
            ];
            if length <= 8_192 {
                methods.push((
                    "repeated_q_minus_2r",
                    Box::new(|s| u8::from(repeated_reduction_divisible(s).unwrap())),
                ));
            }
            if length <= 38 {
                let parsed = input.parse::<u128>().expect("benchmark integer fits u128");
                methods.push((
                    "native_u128_parse_mod",
                    Box::new(|s| {
                        native_remainder_u128(s)
                            .unwrap()
                            .expect("benchmark integer fits u128")
                    }),
                ));
                methods.push((
                    "native_u128_preparsed_mod",
                    Box::new(move |_| (parsed % 7) as u8),
                ));
            }
            for (name, method) in methods.iter_mut() {
                let estimate = time_method(method, input).max(1);
                let iterations = (TARGET_BATCH.as_nanos() / estimate).clamp(1, 1_000_000) as usize;
                for run in 0..3 {
                    let started = Instant::now();
                    for _ in 0..iterations {
                        black_box(method(black_box(input)));
                    }
                    let elapsed = started.elapsed().as_nanos();
                    let ns_per_call = elapsed / iterations as u128;
                    println!("rust,{name},{length},{input_index},{run},{iterations},{ns_per_call}");
                }
            }
        }
    }
}
