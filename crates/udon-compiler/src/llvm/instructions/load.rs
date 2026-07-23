use inkwell::values::{AsValueRef, BasicValueEnum, Operand};

use crate::{byte_code_compiler::ByteCodeBlock, compile_time_heap::CompileTimeHeap, value_ext::LLVMValueExt};

pub fn convert(
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  let arg = ops[0].value().unwrap();
  match arg{
    BasicValueEnum::PointerValue(pointer) => {
      // udon_heap.push_llvm_pointer(pointer.as_value_ref() as u64, address);

      let dst_addr = udon_heap.get_or_create_null_heap_addr(address);
      let src_addr = udon_heap.get_heap_addr(pointer.as_value_ref() as u64);

      udon_block.inst_copy(src_addr, dst_addr);
    },
    _ => {
      udon_heap.push_llvm_value(address, arg.try_into_value().unwrap());
    }
  };
}