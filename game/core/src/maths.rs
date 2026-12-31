//! The only sines, roots and powers the simulator may use.
//! Browsers and operating systems disagree about the last digit of these; `libm` is plain code and does not.

pub fn sin(x: f32) -> f32 {
    libm::sinf(x)
}
pub fn cos(x: f32) -> f32 {
    libm::cosf(x)
}
pub fn atan2(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}
pub fn exp(x: f32) -> f32 {
    libm::expf(x)
}
pub fn tanh(x: f32) -> f32 {
    libm::tanhf(x)
}
pub fn pow(x: f32, y: f32) -> f32 {
    libm::powf(x, y)
}
/// A square root is exact by definition everywhere, so the built-in one is safe.
pub fn sqrt(x: f32) -> f32 {
    x.sqrt()
}
/// The same two with twice the digits, for the books of matter, where grams must not go missing.
pub fn exp64(x: f64) -> f64 {
    libm::exp(x)
}
pub fn pow64(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}
/// For knocks, where thousands of tiny steps add up.
pub fn sin64(x: f64) -> f64 {
    libm::sin(x)
}
pub fn cos64(x: f64) -> f64 {
    libm::cos(x)
}
