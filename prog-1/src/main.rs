fn main() {
    // Convert fahrenheit to celsius
    let f_temp = 30.0;
    let c_temp = fahrenheit_celsius(f_temp);
    println!("{f_temp}F = {c_temp:.2}C"); //.2 means "show only 2 decimal places"

    // Convert celsius to fahrenheit
    let c_temp = 30.0;
    let f_temp = celsius_fahrenheit(c_temp);
    println!("{c_temp}C = {f_temp:.2}F");
}

fn fahrenheit_celsius(f_temp: f32) -> f32 {
    (f_temp - 32.0) * (5.0 / 9.0)
}

fn celsius_fahrenheit(c_temp: f32) -> f32 {
    (c_temp * 9.0 / 5.0) + 32.0
}