use std::collections:: VecDeque;

use inkwell::{FloatPredicate, IntPredicate, context::Context, module::Module, types::BasicTypeEnum, values::{AsValueRef, BasicValueEnum, InstructionOpcode, Operand}};
use udon::UdonProgram;
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::{byte_code_compiler::{ByteCodeBlock, ByteCodeCompiler}, compile_time_heap::CompileTimeHeap, value_ext::LLVMValueExt};

mod value_ext;
mod llvm;
mod compile_time_heap;
mod byte_code_compiler;
pub mod uasm;

pub fn compile( path: &'static str ) -> UdonProgram{
  let output_path = llvm::clang::compile_clang_to_ir(path);

  let context = Context::create();
  let module = Module::parse_bitcode_from_path(output_path, &context).unwrap();

  let mut udon_bytes = ByteCodeCompiler::default();
  let mut udon_heap = CompileTimeHeap::default();

  udon_heap.push_globals(module.get_globals());

  let funcs: Vec<_> = module.get_functions().collect();

  for func in funcs{
    let cname = func.get_name().to_str().unwrap().to_owned();
    if cname.starts_with("EXTERN:"){ continue }

    let name = rustc_demangle::demangle(&cname).to_string();
    println!("{} 0x{:x}", &name, func.as_value_ref() as u64);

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
      println!("Start block 0x{:x}", &block_address);
      let mut udon_block = udon_func.define_block(block_address);

      let instructions = block.get_instructions();
      for i in instructions{
        let opcode = i.get_opcode();
        let ops: Vec<_> = i.get_operands().map(|x| x.unwrap()).collect();

        let address = i.as_value_ref() as u64;
        
        println!("{:?} 0x{:x}", &opcode, address);

        for op in &ops{
          println!("{:?}", op);
        }

        match opcode{
          InstructionOpcode::Alloca => {
            // Allocate space in the heap

            // I believe we can ignore all of the operands for this op as
            //  we're storing the values in the udon heap, so
            //  - the first operand is the number of bytes to alloc, our heap is much higher level than that
            //  - we don't need to worry about alignment for the same reason
            // If i have misunderstood something, scream at me in discord - _phaz

            udon_heap.push_llvm_value(address, Value::Null);
          },
          InstructionOpcode::Store => {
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
          },
          InstructionOpcode::Call => {
            // Call a function, might be external OR internal, we need to resolve that.
            let arg_count = ops.len() - 1;

            let call = &ops[arg_count];
            let name = call.value().unwrap();
            let name = name.get_name().to_str().unwrap();

            if name.starts_with("EXTERN:"){
              // External function
              let name = &name[7..];
              call_extern(name, arg_count, address, ops, &mut udon_heap, &mut udon_block);
            } else {
              // Internal function
              call_intern(name, arg_count, address, ops, &mut udon_heap, &mut udon_block);
            }
          },
          InstructionOpcode::Load => {
            let arg = ops[0].value().unwrap();
            match arg{
              BasicValueEnum::PointerValue(pointer) => {
                udon_heap.push_llvm_pointer(pointer.as_value_ref() as u64, address);
              },
              _ => {
                udon_heap.push_llvm_value(address, arg.try_into_value().unwrap());
              }
            };
          },
          InstructionOpcode::Br => {
            match ops.len(){
              1 => {
                // Unconditional, just jump straight to block
                udon_block.inst_opcode(OpCode::Jump);
                udon_block.inst_block_llvm_addr(ops[0].block().unwrap().as_mut_ptr() as u64);
              },
              3 => {
                // Conditional
                let bool_addr = get_heap_addr_from_value_enum(ops[0].value().unwrap(), &mut udon_heap);

                udon_block.inst_opcode(OpCode::Push);
                udon_block.inst_value(bool_addr as u32);

                udon_block.inst_opcode(OpCode::JumpIfFalse);
                udon_block.inst_block_llvm_addr(ops[2].block().unwrap().as_mut_ptr() as u64);

                udon_block.inst_opcode(OpCode::Jump);
                udon_block.inst_block_llvm_addr(ops[1].block().unwrap().as_mut_ptr() as u64);
              },
              _ => {
                panic!("")
              }
            }
          },
          InstructionOpcode::ICmp => {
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

            let extern_cmd: String = format!("System{unsigned}{type_}.__op_{extern_func}__System{unsigned}{type_}_System{unsigned}{type_}__SystemBool");
            dbg!(&extern_cmd);

            call_extern(
              &extern_cmd, 
              2, 
              address, 
              ops,
              &mut udon_heap, 
              &mut udon_block
            );
          },
          InstructionOpcode::FCmp => {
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

            let extern_cmd: String = format!("System{type_}.__op_{extern_func}__System{type_}_System{type_}__SystemBool");
            dbg!(&extern_cmd);

            call_extern(
              &extern_cmd, 
              2, 
              address, 
              ops,
              &mut udon_heap, 
              &mut udon_block
            );
          },
          InstructionOpcode::Add => {
            let BasicTypeEnum::IntType(int) = ops[0].value().unwrap().get_type() else { panic!("Non int passed to Add, {:?}", ops[0])};
            let name = match int.get_bit_width(){
              16 => "SystemInt16.__op_Addition__SystemInt16_SystemInt16__SystemInt16",
              32 => "SystemInt32.__op_Addition__SystemInt32_SystemInt32__SystemInt32",
              64 => "SystemInt64.__op_Addition__SystemInt64_SystemInt64__SystemInt64",
              n @ _ => { panic!("Invalid int size: {}", n) }
            };

            call_extern(
              name, 
              2, 
              address, 
              ops, 
              &mut udon_heap, 
              &mut udon_block
            );
          },
          InstructionOpcode::FAdd => {
            let BasicTypeEnum::FloatType(float) = ops[0].value().unwrap().get_type() else { panic!("Non float passed to FloatAdd, {:?}", ops[0])};
            let name = match float.get_bit_width(){
              32 => "SystemSingle.__op_Addition__SystemSingle_SystemSingle__SystemSingle",
              64 => "SystemDouble.__op_Addition__SystemDouble_SystemDouble__SystemDouble",
              n @ _ => { panic!("Invalid float size: {}", n) }
            };

            call_extern(
              name, 
              2, 
              address, 
              ops, 
              &mut udon_heap, 
              &mut udon_block
            );
          },
          InstructionOpcode::Return => {
            let heap_addr = if ops.len() != 0{
              // Internal function return
              udon_heap.push_llvm_value(address, ops[0].value().unwrap().try_into_value().unwrap())
            } else{
              // Void function
              udon_heap.push_llvm_value(address, Value::Null)
            };

            udon_block.inst_opcode(OpCode::Push);
            udon_block.inst_value(heap_addr as u32);
          },
          _ => {}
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

fn call_intern(
  func_name: &str, 
  arg_count: usize,
  address: u64,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  call_setup_args(arg_count, ops, udon_heap, udon_block);
  udon_block.call_internal(func_name.to_owned());

  let dst_addr = udon_heap.get_or_create_null_heap_addr(address);

  udon_block.inst_opcode(OpCode::Push);
  udon_block.inst_value(dst_addr as u32);

  udon_block.inst_opcode(OpCode::Copy);
}

fn call_extern( 
  func_name: &str, 
  arg_count: usize,
  address: u64,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_block: &mut ByteCodeBlock
){
  call_setup_args(arg_count, ops, udon_heap, udon_block);

  if !func_name.ends_with("Void"){
    let heap_addr = udon_heap.push_llvm_value(address, Value::Null);

    udon_block.inst_opcode(OpCode::Push);
    udon_block.inst_value(heap_addr as u32);
  }

  let heap_addr = udon_heap.push_value(Value::String(func_name.to_owned()));

  udon_block.inst_opcode(OpCode::Extern);
  udon_block.inst_value(heap_addr as u32);
}

fn call_setup_args(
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