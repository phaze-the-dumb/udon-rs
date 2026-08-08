#[static_fn]
fn op_Addition( val1: f64, val2: f64 ) -> f64{ val1 + val2 }

#[static_fn]
fn op_LessThan( op1: f64, op2: f64 ) -> bool{ op1.lt(&op2) }