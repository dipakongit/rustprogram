fn main() {
    for n in 0..=10 {
        let fibonacci_number = fibonacci(n);
        println!("F({n}) = {fibonacci_number}")
    }
}

fn fibonacci(n: u32) -> u32 {
    let sqrt5 = 5.0_f32.sqrt();
    let phi = (1.0 + sqrt5) / 2.0;
    let psi = (1.0 - sqrt5) / 2.0;
    let result = (phi.powf(n as f32) - psi.powf(n as f32)) / sqrt5;
    result.round() as u32
}