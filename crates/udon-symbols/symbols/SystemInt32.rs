fn op_Addition( val1: i32, val2: i32 ) -> i32{ val1 + val2 }

fn op_LessThan( op1: i32, op2: i32 ) -> bool{ op1.lt(&op2) }

fn op_Equality( op1: i32, op2: i32 ) -> bool{ op1.eq(&op2) }