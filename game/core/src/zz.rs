use std::{cell::RefCell, sync::OnceLock};
pub fn k(n: usize, or: f32) -> f32 {
    static K: OnceLock<Vec<Option<f32>>> = OnceLock::new();
    K.get_or_init(|| (0..20).map(|i| std::env::var(format!("K{i}")).ok().and_then(|v| v.parse().ok())).collect())[n].unwrap_or(or)
}
thread_local! { pub static LOST: RefCell<[[u32; 6]; 4]> = const { RefCell::new([[0; 6]; 4]) }; }
pub fn lost(kind: u8, how: usize) { LOST.with(|l| l.borrow_mut()[kind as usize][how] += 1); }
