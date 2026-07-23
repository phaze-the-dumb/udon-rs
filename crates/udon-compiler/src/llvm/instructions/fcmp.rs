use inkwell::{FloatPredicate, types::BasicTypeEnum, values::{InstructionValue, Operand}};

use crate::{byte_code_compiler::ByteCodeBlock, call_utils, compile_time_heap::CompileTimeHeap};

pub fn convert(
  i: InstructionValue<'_>,
  ops: Vec<Operand<'_>>,
  address: u64,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  let BasicTypeEnum::FloatType(int) = ops[0].value().unwrap().get_type() else { panic!("Non int passed to ICmp, {:?}", ops[0])};
  let type_ = match int.get_bit_width(){
    32 => "Single",
    64 => "Double",
    n @ _ => { panic!("Invalid int size: {}", n) }
  };

  let cmp_type = i.get_fcmp_predicate().unwrap();
  dbg!(type_, cmp_type);

  let extern_func = match cmp_type{
    FloatPredicate::OEQ => "Equality", // ordered and equal
    FloatPredicate::OGT => "GreaterThan", // ordered and greater than
    FloatPredicate::OGE => "GreaterThanOrEqual", // ordered and greater than or equal
    FloatPredicate::OLT => "LessThan", // ordered and less than
    FloatPredicate::OLE => "LessThanOrEqual", // ordered and less than or equal
    FloatPredicate::ONE => "Inequality", // ordered and not equal,
    FloatPredicate::ORD => { unimplemented!() }, // ordered (no nans)

    FloatPredicate::UEQ => "Equality", // unordered or equal
    FloatPredicate::UGT => "GreaterThan", // unordered or greater than
    FloatPredicate::UGE => "GreaterThanOrEqual", // unordered or greater than or equal
    FloatPredicate::ULT => "LessThan", // unordered or less than
    FloatPredicate::ULE => "LessThanOrEqual", // unordered or less than or equal
    FloatPredicate::UNE => "Inequality", // unordered or not equal
    FloatPredicate::UNO => { unimplemented!() }, // unordered (either nans)

    FloatPredicate::PredicateFalse => { unimplemented!() } // False
    FloatPredicate::PredicateTrue => { unimplemented!() } // True
  };

  let extern_cmd: String = format!("System{type_}.__op_{extern_func}__System{type_}_System{type_}__SystemBoolean");
  dbg!(&extern_cmd);

  call_utils::call_extern(&extern_cmd, 2, address, ops, udon_heap, udon_block);
}