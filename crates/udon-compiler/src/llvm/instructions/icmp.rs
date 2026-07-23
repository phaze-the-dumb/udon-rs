use inkwell::{IntPredicate, types::BasicTypeEnum, values::{InstructionValue, Operand}};

use crate::{byte_code_compiler::ByteCodeBlock, call_utils, compile_time_heap::CompileTimeHeap};

pub fn convert(
  i: InstructionValue<'_>,
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  let BasicTypeEnum::IntType(int) = ops[0].value().unwrap().get_type() else { panic!("Non int passed to ICmp, {:?}", ops[0])};
  let type_ = match int.get_bit_width(){
    16 => "Int16",
    32 => "Int32",
    64 => "Int64",
    n @ _ => { panic!("Invalid int size: {}", n) }
  };

  let cmp_type = i.get_icmp_predicate().unwrap();
  dbg!(type_, cmp_type);

  let mut unsigned = "";
  let extern_func = match cmp_type{
    IntPredicate::EQ => "Equality",
    IntPredicate::NE => "Inequality",
    IntPredicate::UGT => { unsigned = "U"; "GreaterThan" },
    IntPredicate::UGE => { unsigned = "U"; "GreaterThanOrEqual" },
    IntPredicate::ULT => { unsigned = "U"; "LessThan" }
    IntPredicate::ULE => { unsigned = "U"; "LessThanOrEqual" },
    IntPredicate::SGT => "GreaterThan",
    IntPredicate::SGE => "GreaterThanOrEqual",
    IntPredicate::SLT => "LessThan",
    IntPredicate::SLE => "LessThanOrEqual",
  };

  let extern_cmd: String = format!("System{unsigned}{type_}.__op_{extern_func}__System{unsigned}{type_}_System{unsigned}{type_}__SystemBoolean");
  dbg!(&extern_cmd);

  call_utils::call_extern(&extern_cmd, 2, address, ops, udon_heap, udon_block);
}