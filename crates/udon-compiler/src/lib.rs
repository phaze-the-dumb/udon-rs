use inkwell::{context::Context, module::Module, values::{AsValueRef, BasicValueEnum, InstructionOpcode}};
use udon::UdonProgram;
use udon_vm::OpCode;

use crate::{byte_code_compiler::ByteCodeCompiler, compile_time_heap::CompileTimeHeap, llvm::instructions, value_ext::LLVMValueExt};

mod llvm;
mod value_ext;
mod call_utils;
mod compile_time_heap;
mod byte_code_compiler;

pub fn compile( path: &'static str ) -> UdonProgram{
  let output_path = llvm::clang::compile_clang_to_ir(path);

  let context = Context::create();
  let module = Module::parse_bitcode_from_path(output_path, &context).unwrap();

  let mut udon_bytes = ByteCodeCompiler::default();
  let mut udon_heap = CompileTimeHeap::default();

  let mut udon_stack = {
    let mut udon_stack = udon_bytes.define_fn("init:stack".to_owned());
    let mut udon_block = udon_stack.define_block(0);

    let stack = udon_heap.init_stack(&mut udon_block, 100);

    udon_block.build(&mut udon_stack);
    udon_stack.build(&mut udon_bytes);

    stack
  };

  udon_heap.push_globals(module.get_globals());

  let funcs: Vec<_> = module.get_functions().collect();

  for func in funcs{
    let cname = func.get_name().to_str().unwrap().to_owned();
    if cname.starts_with("EXTERN:"){ continue }

    let name = rustc_demangle::demangle(&cname).to_string();

    let mut udon_func = udon_bytes.define_fn(cname.clone());

    let mut udon_arg_block = udon_func.define_block(0);

    for arg in func.get_params(){
      let name = arg.get_name().to_str().unwrap();
      let type_ = arg.get_type().print_to_string();
      let type_ = type_.to_str().unwrap();

      udon_arg_block.inst_opcode(OpCode::Push);
      udon_arg_block.inst_value(udon_heap.get_or_create_null_heap_addr(arg.as_value_ref() as u64) as u32);

      udon_arg_block.inst_opcode(OpCode::Copy);
    }

    udon_arg_block.build(&mut udon_func);

    let blocks = func.get_basic_blocks();
    for block in blocks{
      let block_address = block.as_mut_ptr() as u64;
      let mut udon_block = udon_func.define_block(block_address);

      let instructions = block.get_instructions();
      for i in instructions{
        let opcode = i.get_opcode();
        let ops: Vec<_> = i.get_operands().map(|x| x.unwrap()).collect();

        let address = i.as_value_ref() as u64;

        match opcode{
          InstructionOpcode::Alloca => instructions::alloca::convert(address, &mut udon_heap),
          InstructionOpcode::Store => instructions::store::convert(ops, &mut udon_heap, &mut udon_block),
          InstructionOpcode::Load => instructions::load::convert(ops, address, &mut udon_heap, &mut udon_block),

          InstructionOpcode::Call => instructions::call::convert(ops, address, &mut udon_heap, &mut udon_block, &mut udon_stack),

          InstructionOpcode::ICmp => instructions::icmp::convert(i, ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::FCmp => instructions::fcmp::convert(i, ops, address, &mut udon_heap, &mut udon_block),
          
          InstructionOpcode::Add => instructions::add::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::Sub => instructions::sub::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::Mul => instructions::mul::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::UDiv => instructions::udiv::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::SDiv => instructions::sdiv::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::URem => instructions::urem::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::SRem => instructions::srem::convert(ops, address, &mut udon_heap, &mut udon_block),

          InstructionOpcode::FAdd => instructions::fadd::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::FSub => instructions::fsub::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::FMul => instructions::fmul::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::FDiv => instructions::fdiv::convert(ops, address, &mut udon_heap, &mut udon_block),
          InstructionOpcode::FRem => instructions::frem::convert(ops, address, &mut udon_heap, &mut udon_block),

          InstructionOpcode::Br => instructions::br::convert(ops, &mut udon_heap, &mut udon_block),
          InstructionOpcode::Return => instructions::ret::convert(ops, address, &mut udon_heap, &mut udon_block),

          _ => { panic!("Unsupported instruction: {:?}", opcode) }
        }
      }

      udon_block.build(&mut udon_func);
    }

    udon_func.build(&mut udon_bytes);
  }

  println!("{:?}", &udon_bytes);
  println!("{:?}", &udon_heap);

  let compiled_bytes = udon_bytes.compile();

  UdonProgram { 
    instruction_set_identifier: "UDON".to_owned(), 
    instruction_set_version: 1, 
    byte_code: compiled_bytes.bytes,
    entry_points: compiled_bytes.entry_points,
    heap: udon_heap.into()
  }
}

fn get_heap_addr_from_value_enum( arg: BasicValueEnum<'_>, udon_heap: &mut CompileTimeHeap ) -> usize{
  match arg{
    BasicValueEnum::PointerValue(pointer) => {
      udon_heap.get_heap_addr(pointer.as_value_ref() as u64)
    },
    _ => {
      if let Ok(value) = arg.try_into_value(){
        udon_heap.push_value(value)
      } else{
        udon_heap.get_heap_addr(arg.as_value_ref() as u64)
      }
    }
  }
}