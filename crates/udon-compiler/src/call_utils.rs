use inkwell::values::Operand;
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::{byte_code_compiler::ByteCodeBlock, compile_time_heap::CompileTimeHeap, get_heap_addr_from_value_enum};

pub fn call_intern(
  func_name: &str, 
  arg_count: usize,
  address: u64,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  call_internal_setup_args(arg_count, ops, udon_heap, udon_block);
  udon_block.call_internal(func_name.to_owned());

  let dst_addr = udon_heap.get_or_create_null_heap_addr(address);

  udon_block.inst_opcode(OpCode::Push);
  udon_block.inst_value(dst_addr as u32);

  udon_block.inst_opcode(OpCode::Copy);
}

pub fn call_extern( 
  func_name: &str, 
  arg_count: usize,
  address: u64,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  call_external_setup_args(arg_count, ops, udon_heap, udon_block);

  if !func_name.ends_with("Void"){
    let heap_addr = udon_heap.push_llvm_value(address, Value::Null);

    udon_block.inst_opcode(OpCode::Push);
    udon_block.inst_value(heap_addr as u32);
  }

  let heap_addr = udon_heap.push_const_value(Value::String(func_name.to_owned()));

  udon_block.inst_opcode(OpCode::Extern);
  udon_block.inst_value(heap_addr as u32);
}

fn call_internal_setup_args(
  arg_count: usize,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  for i in 0..arg_count{
    let arg = ops[(arg_count - 1) - i].value().unwrap(); 
    let heap_addr = get_heap_addr_from_value_enum(arg, udon_heap);
  
    udon_block.inst_opcode(OpCode::Push);
    udon_block.inst_value(heap_addr as u32);
  }
}

fn call_external_setup_args(
  arg_count: usize,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  for i in 0..arg_count{
    let arg = ops[i].value().unwrap(); 
    let heap_addr = get_heap_addr_from_value_enum(arg, udon_heap);
  
    udon_block.inst_opcode(OpCode::Push);
    udon_block.inst_value(heap_addr as u32);
  }
}