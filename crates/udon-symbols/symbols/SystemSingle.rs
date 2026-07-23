fn op_Addition( val2: f32, val1: f32 ) -> f32{ val1 + val2 }

fn op_Subtraction( val2: f32, val1: f32 ) -> f32{ val1 - val2 }

fn op_LessThan( op2: f32, op1: f32 ) -> bool{ op1.lt(&op2) }

fn op_Multiplication( val2: f32, val1: f32 ) -> f32{ val1 * val2 }

fn op_Equality( op2: f32, op1: f32 ) -> bool{ op1.eq(&op2) }

fn op_Division( val2: f32, val1: f32 ) -> f32{ val1 / val2 }

fn op_Remainder( val2: f32, val1: f32 ) -> f32{ val1 % val2 }