#[static_fn]
fn Abs( val1: f32 ) -> f32{ val1.abs() }

#[static_fn]
fn Approximately( val1: f32, val2: f32 ) -> bool{
 (val1 - val2).abs() < f32::EPSILON
}

#[static_fn]
fn Acos( val1: f32 ) -> f32{ val1.acos() }
#[static_fn]
fn Cos( val1: f32 ) -> f32{ val1.cos() }
#[static_fn]
fn Asin( val1: f32 ) -> f32{ val1.asin() }
#[static_fn]
fn Sin( val1: f32 ) -> f32{ val1.sin() }
#[static_fn]
fn Atan( val1: f32 ) -> f32{ val1.atan() }
#[static_fn]
fn Tan( val1: f32 ) -> f32{ val1.tan() }

#[static_fn]
fn Ceil( val1: f32 ) -> f32{ val1.ceil() }
#[static_fn]
fn CeilToInt( val1: f32 ) -> i32{ val1.ceil() as i32 }
#[static_fn]
fn Floor( val1: f32 ) -> f32{ val1.floor() }
#[static_fn]
fn FloorToInt( val1: f32 ) -> i32{ val1.floor() as i32 }

#[static_fn]
fn Clamp( val1: f32, floor: f32, ceil: f32 ) -> f32{ val1.clamp(floor, ceil) }
#[static_fn]
fn Clamp01( val1: f32 ) -> f32{ val1.clamp(0.0, 1.0) }

#[static_fn]
fn Min( val1: f32, val2: f32 ) -> f32{ val1.min(val2) }
#[static_fn]
fn Max( val1: f32, val2: f32 ) -> f32{ val1.max(val2) }

#[static_fn]
fn InverseLerp( a: f32, b: f32, v: f32 ) -> f32{ v - a / b - a }
#[static_fn]
fn Lerp( a: f32, b: f32, t: f32 ) -> f32{ a + ( b - a ) * t }

#[static_fn]
fn Sign( val1: f32 ) -> f32{ val1.signum() }