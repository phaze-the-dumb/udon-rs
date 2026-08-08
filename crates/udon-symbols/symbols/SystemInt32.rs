#[static_fn]
fn op_Addition( val1: i32, val2: i32 ) -> i32{ val1 + val2 }

#[static_fn]
fn op_LessThan( op1: i32, op2: i32 ) -> bool{ op1.lt(&op2) }

#[static_fn]
fn op_Equality( op1: i32, op2: i32 ) -> bool{ op1.eq(&op2) }

#[static_fn]
fn op_Subtraction( val1: i32, val2: i32 ) -> i32{ val1 - val2 }

#[static_fn]
fn op_Multiplication( val1: i32, val2: i32 ) -> i32{ val1 * val2 }

#[static_fn]
fn op_Division( val1: i32, val2: i32 ) -> i32{ val1 / val2 }

#[static_fn]
fn op_Remainder( val1: i32, val2: i32 ) -> i32{ val1 % val2 }