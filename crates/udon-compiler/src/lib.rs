use std::{collections::{HashMap, VecDeque}, fs::File, io::Write, process::Command};

use inkwell::{context::Context, module::Module, types::BasicTypeEnum, values::{AsValueRef, BasicValueEnum, InstructionOpcode, Operand}};
use udon::{UdonHeap, UdonProgram};
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::{compile_time_heap::CompileTimeHeap, value_ext::LLVMValueExt};

mod value_ext;
mod llvm;
mod compile_time_heap;
pub mod uasm;

pub fn compile( path: &'static str ) -> UdonProgram{
  let output_path = llvm::clang::compile_clang_to_ir(path);

  let context = Context::create();
  let module = Module::parse_bitcode_from_path(output_path, &context).unwrap();

  let mut udon_bytes: Vec<u32> = vec![];
  let mut udon_heap = CompileTimeHeap::default();

  udon_heap.push_globals(module.get_globals());

  let funcs: Vec<_> = module.get_functions().collect();

  let mut ordered_funcs = VecDeque::new();
  for func in funcs{
    let name = func.get_name().to_str().unwrap();
    if name.starts_with("EXTERN:"){ continue; }

    if name == "main"{
      ordered_funcs.push_front(func);
    } else{
      ordered_funcs.push_back(func);
    }
  }

  for func in ordered_funcs{
    let name = rustc_demangle::demangle(func.get_name().to_str().unwrap()).to_string();

    // for arg in func.get_params(){
    //   let name = arg.get_name().to_str().unwrap();
    //   let type_ = arg.get_type().print_to_string();
    //   let type_ = type_.to_str().unwrap();
    // }

    let blocks = func.get_basic_blocks();
    for block in blocks{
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
              let src_index = udon_heap.get_heap_addr(value.as_value_ref() as u64);
              let dst_index = udon_heap.get_heap_addr(ptr.as_value_ref() as u64);

              udon_bytes.push(OpCode::Push as u32);
              udon_bytes.push(src_index as u32);

              udon_bytes.push(OpCode::Push as u32);
              udon_bytes.push(dst_index as u32);

              udon_bytes.push(OpCode::Copy as u32);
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
              call_extern(name, arg_count, address, ops, &mut udon_heap, &mut udon_bytes);
            } else {
              // Internal function
              // TODO: Internal function calls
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
          InstructionOpcode::Add => {
            let BasicTypeEnum::IntType(int) = ops[0].value().unwrap().get_type() else { panic!("Non int passed to Add, {:?}", ops[0])};
            let name = match int.get_bit_width(){
              16 => "SystemShort.__op_Addition__SystemShort_SystemShort__SystemShort",
              32 => "SystemInt.__op_Addition__SystemInt_SystemInt__SystemInt",
              64 => "SystemLong.__op_Addition__SystemLong_SystemLong__SystemLong",
              n @ _ => { panic!("Invalid int size: {}", n) }
            };

            call_extern(
              name, 
              2, 
              address, 
              ops, 
              &mut udon_heap, 
              &mut udon_bytes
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
              &mut udon_bytes
            );
          },
          InstructionOpcode::Return => {
            let arg: Value = ops[0].value().unwrap().try_into_value().unwrap();

            udon_heap.push_llvm_value(address, arg);

            // Internal function return
          },
          _ => {}
        }
      }
    }
  }

  dbg!(&udon_bytes);
  dbg!(&udon_heap);

  UdonProgram { 
    instruction_set_identifier: "UDON".to_owned(), 
    instruction_set_version: 1, 
    byte_code: udon_bytes.iter().map(|x| x.to_be_bytes()).collect::<Vec<_>>().concat(), 
    heap: udon_heap.into()
  }  
}

fn call_extern( 
  func_name: &str, 
  arg_count: usize,
  address: u64,
  ops: Vec<Operand<'_>>,
  udon_heap: &mut CompileTimeHeap,
  udon_bytes: &mut Vec<u32>
){
  for i in 0..arg_count{
    let arg = ops[i].value().unwrap(); 

    let heap_addr = match arg{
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
    };
  
    udon_bytes.push(OpCode::Push as u32);
    udon_bytes.push(heap_addr as u32);
  }

  if !func_name.ends_with("Void"){
    let heap_addr = udon_heap.push_llvm_value(address, Value::Null);

    udon_bytes.push(OpCode::Push as u32);
    udon_bytes.push(heap_addr as u32);
  }

  let heap_addr = udon_heap.push_value(Value::String(func_name.to_owned()));

  udon_bytes.push(OpCode::Extern as u32);
  udon_bytes.push(heap_addr as u32);
}