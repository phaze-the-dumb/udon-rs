use inkwell::{types::BasicTypeEnum, values::Operand};

use crate::{byte_code_compiler::ByteCodeBlock, call_utils, compile_time_heap::CompileTimeHeap};

static EXTERN_NAME: &'static str = "Multiplication";

pub fn convert(
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  let BasicTypeEnum::IntType(int) = ops[0].value().unwrap().get_type() else { panic!("Non int passed to Mul, {:?}", ops[0])};
  let type_name = match int.get_bit_width(){
    16 => "SystemInt16",
    32 => "SystemInt32",
    64 => "SystemInt64",
    n @ _ => { panic!("Invalid int size: {}", n) }
  };

  let name = format!("{type_name}.__op_{EXTERN_NAME}__{type_name}_{type_name}__{type_name}");
  call_utils::call_extern(&name, 2, address, ops, udon_heap, udon_block);
}