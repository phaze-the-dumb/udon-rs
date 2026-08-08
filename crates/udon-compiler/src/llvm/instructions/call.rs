use inkwell::values::Operand;
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::{byte_code_compiler::ByteCodeBlock, call_utils, compile_time_heap::{CompileTimeHeap, CompileTimeStack}};

pub fn convert(
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock,
  udon_stack: &mut CompileTimeStack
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

    let value = udon_heap.push_const_value(Value::Int(arg_count as i32)) as u32;
    udon_stack.push(udon_block, udon_heap, value);

    call_utils::call_intern(name, arg_count, address, ops, udon_heap, udon_block);

    // let addr = udon_stack.pop(udon_block, udon_heap);

    // udon_block.inst_opcode(OpCode::Push);
    // udon_block.inst_value(addr);

    // udon_block.inst_opcode(OpCode::Extern);
    // udon_block.inst_value(udon_heap.push_const_value(Value::String("UnityEngineDebug.__Log__SystemObject__SystemVoid".to_owned())) as u32);
  }
}