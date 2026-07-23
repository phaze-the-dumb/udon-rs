use inkwell::values::Operand;

use crate::{byte_code_compiler::ByteCodeBlock, call_utils, compile_time_heap::CompileTimeHeap};

pub fn convert(
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  // Call a function, might be external OR internal, we need to resolve that.
  let arg_count = ops.len() - 1;

  let call = &ops[arg_count];
  let name = call.value().unwrap();
  let name = name.get_name().to_str().unwrap();

  if name.starts_with("EXTERN:"){
    // External function
    let name = &name[7..];
    call_utils::call_extern(name, arg_count, address, ops, udon_heap, udon_block);
  } else {
    // Internal function
    call_utils::call_intern(name, arg_count, address, ops, udon_heap, udon_block);
  }
}