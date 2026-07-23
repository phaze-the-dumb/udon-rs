use udon_symbols::Value;

use crate::compile_time_heap::CompileTimeHeap;

pub fn convert(
  address: u64,
  udon_heap: &mut CompileTimeHeap
){
  // Allocate space in the heap

  // I believe we can ignore all of the operands for this op as
  //  we're storing the values in the udon heap, so
  //  - the first operand is the number of bytes to alloc, our heap is much higher level than that
  //  - we don't need to worry about alignment for the same reason
  // If i have misunderstood something, scream at me in discord - _phaz

  udon_heap.push_llvm_value(address, Value::Null);
}