use inkwell::values::{AsValueRef, BasicValueEnum, Operand};

use crate::{byte_code_compiler::ByteCodeBlock, compile_time_heap::CompileTimeHeap, value_ext::LLVMValueExt};

pub fn convert(
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  // Write to the heap
  let value = ops[0].value().unwrap();
  let BasicValueEnum::PointerValue(ptr) = ops[1].value().unwrap() else { panic!("{:?} Is not a pointer", ops[1]) };

  if let Ok(val) = value.try_into_value(){
    udon_heap.set_at_llvm_addr(ptr.as_value_ref() as u64, val);
  } else{
    let src_addr = udon_heap.get_or_create_null_heap_addr(value.as_value_ref() as u64);
    let dst_addr = udon_heap.get_heap_addr(ptr.as_value_ref() as u64);

    udon_block.inst_copy(src_addr, dst_addr);
  }
}