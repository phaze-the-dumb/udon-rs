fn op_Addition( val2: i32, val1: i32 ) -> i32{ val1 + val2 }

fn op_LessThan( op2: i32, op1: i32 ) -> bool{ op1.lt(&op2) }

fn op_Equality( op2: i32, op1: i32 ) -> bool{ op1.eq(&op2) }

fn op_Subtraction( val2: i32, val1: i32 ) -> i32{ val1 - val2 }

fn op_Multiplication( val2: i32, val1: i32 ) -> i32{ val1 * val2 }

fn op_Division( val2: i32, val1: i32 ) -> i32{ val1 / val2 }

fn op_Remainder( val2: i32, val1: i32 ) -> i32{ val1 % val2 }