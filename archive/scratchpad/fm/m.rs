#[no_mangle] pub fn max_std(a: f32, b: f32) -> f32 { a.max(b) }
#[no_mangle] pub fn max_if(a: f32, b: f32) -> f32 { if a > b { a } else { b } }
#[no_mangle] pub fn max_i(a: i32, b: i32) -> i32 { a.max(b) }
