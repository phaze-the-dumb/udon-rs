use inkwell::values::Operand;
use udon_vm::OpCode;

use crate::{byte_code_compiler::ByteCodeBlock, compile_time_heap::CompileTimeHeap, get_heap_addr_from_value_enum};

pub fn convert(
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  match ops.len(){
    1 => {
      // Unconditional, just jump straight to block
      udon_block.inst_opcode(OpCode::Jump);
      udon_block.inst_block_llvm_addr(ops[0].block().unwrap().as_mut_ptr() as u64);
    },
    3 => {
      // Conditional
      let bool_addr = get_heap_addr_from_value_enum(ops[0].value().unwrap(), udon_heap);

      udon_block.inst_opcode(OpCode::Push);
      udon_block.inst_value(bool_addr as u32);

      udon_block.inst_opcode(OpCode::JumpIfFalse);
      udon_block.inst_block_llvm_addr(ops[1].block().unwrap().as_mut_ptr() as u64);

      udon_block.inst_opcode(OpCode::Jump);
      udon_block.inst_block_llvm_addr(ops[2].block().unwrap().as_mut_ptr() as u64);
    },
    _ => {
      panic!("Invalid Br Instruction");
    }
  }
}