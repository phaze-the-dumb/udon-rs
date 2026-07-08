fn Abs( val1: f32 ) -> f32{ val1.abs() }

fn Approximately( val1: f32, val2: f32 ) -> bool{
 (val1 - val2).abs() < f32::EPSILON
}

fn Acos( val1: f32 ) -> f32{ val1.acos() }
fn Cos( val1: f32 ) -> f32{ val1.cos() }
fn Asin( val1: f32 ) -> f32{ val1.asin() }
fn Sin( val1: f32 ) -> f32{ val1.sin() }
fn Atan( val1: f32 ) -> f32{ val1.atan() }
fn Tan( val1: f32 ) -> f32{ val1.tan() }

fn Ceil( val1: f32 ) -> f32{ val1.ceil() }
fn CeilToInt( val1: f32 ) -> i32{ val1.ceil() as i32 }
fn Floor( val1: f32 ) -> f32{ val1.floor() }
fn FloorToInt( val1: f32 ) -> i32{ val1.floor() as i32 }

fn Clamp( val1: f32, floor: f32, ceil: f32 ) -> f32{ val1.clamp(floor, ceil) }
fn Clamp01( val1: f32 ) -> f32{ val1.clamp(0.0, 1.0) }

fn Min( val1: f32, val2: f32 ) -> f32{ val1.min(val2) }
fn Max( val1: f32, val2: f32 ) -> f32{ val1.max(val2) }

fn InverseLerp( a: f32, b: f32, v: f32 ) -> f32{ v - a / b - a }
fn Lerp( a: f32, b: f32, t: f32 ) -> f32{ a + ( b - a ) * t }

fn Sign( val1: f32 ) -> f32{ val1.signum() }