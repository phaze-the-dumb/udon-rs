fn op_Addition( val2: u32, val1: u32 ) -> u32{ val1 + val2 }

fn op_LessThan( op2: u32, op1: u32 ) -> bool{ op1.lt(&op2) }

fn op_Equality( op2: u32, op1: u32 ) -> bool{ op1.eq(&op2) }

fn op_Subtraction( val2: u32, val1: u32 ) -> u32{ val1 - val2 }

fn op_Multiplication( val2: u32, val1: u32 ) -> u32{ val1 * val2 }

fn op_Division( val2: u32, val1: u32 ) -> u32{ val1 / val2 }

fn op_Remainder( val2: u32, val1: u32 ) -> u32{ val1 % val2 }