use inkwell::values::Operand;
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::{byte_code_compiler::ByteCodeBlock, compile_time_heap::CompileTimeHeap, value_ext::LLVMValueExt};

pub fn convert(
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  let heap_addr = if ops.len() != 0{
    // Internal function return
    udon_heap.push_llvm_value(address, ops[0].value().unwrap().try_into_value().unwrap())
  } else{
    // Void function
    udon_heap.push_llvm_value(address, Value::Null)
  };

  udon_block.inst_opcode(OpCode::Push);
  udon_block.inst_value(heap_addr as u32);
}