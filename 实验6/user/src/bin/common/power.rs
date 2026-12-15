use user_lib::println;

const LEN: usize = 100;
const MODULUS: u64 = 998_244_353;
const ITERATIONS: usize = 200_000;

pub fn run(base: u64) -> i32 {
    let mut powers = [0; LEN];
    let mut current = 0;
    powers[current] = 1;

    for step in 1..=ITERATIONS {
        let next = (current + 1) % LEN;
        powers[next] = powers[current] * base % MODULUS;
        current = next;
        if step % 10_000 == 0 {
            println!("power_{} [{}/{}]", base, step, ITERATIONS);
        }
    }

    println!("{}^{} = {}", base, ITERATIONS, powers[current]);
    println!("Test power_{} OK!", base);
    0
}
