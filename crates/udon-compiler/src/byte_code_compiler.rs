use std::collections::HashMap;

use indexmap::IndexMap;
use phf::phf_map;
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::compile_time_heap::{CompileTimeHeap, CompileTimeStack};

static EXPORTABLE_FUNCTIONS: phf::Map<&'static str, &'static str> = phf_map! {
  "Start__" => "_start",
  "Update__" => "_update",
  "Awake__" => "_awake",
};

#[derive(Debug, Clone)]
pub enum UdonInstruction{
  OpCode(OpCode),
  Value(u32),
  CallInternal(String),
  BlockAddr(u64),
}

#[derive(Debug)]
pub struct ByteCodeBlock{
  name: u64,
  instructions: Vec<UdonInstruction>,
}

impl ByteCodeBlock{
  pub fn build( self, func: &mut ByteCodeFunction ){
    func.blocks.insert(self.name, self.instructions);
  }

  /// Instructions to copy a value in the heap from one address to the other
  pub fn inst_copy( &mut self, src_addr: usize, dst_addr: usize ){
    self.inst_opcode(OpCode::Push);
    self.inst_value(src_addr as u32);

    self.inst_opcode(OpCode::Push);
    self.inst_value(dst_addr as u32);

    self.inst_opcode(OpCode::Copy);
  }

  /// Push an udon OpCode
  pub fn inst_opcode( &mut self, code: OpCode ){
    self.instructions.push(UdonInstruction::OpCode(code))
  }

  /// Push an value for an opcode
  pub fn inst_value( &mut self, value: u32 ){
    self.instructions.push(UdonInstruction::Value(value));
  }

  /// Call an internal function
  pub fn call_internal( &mut self, func_name: String ){
    self.instructions.push(UdonInstruction::CallInternal(func_name));
  }

  /// Insert the final address of a block.
  pub fn inst_block_llvm_addr( &mut self, llvm_addr: u64 ){
    self.instructions.push(UdonInstruction::BlockAddr(llvm_addr));
  }
}

#[derive(Debug)]
pub struct ByteCodeFunction{
  name: String,
  blocks: IndexMap<u64, Vec<UdonInstruction>>
}

impl ByteCodeFunction{
  pub fn define_block( &self, name: u64 ) -> ByteCodeBlock{
    ByteCodeBlock { 
      name, 
      instructions: vec![],
    }
  }

  pub fn rename( &mut self, name: String ){
    self.name = name;
  }

  pub fn build( self, udon_compiler: &mut ByteCodeCompiler ){
    udon_compiler.functions.insert(self.name.clone(), self);
  }
}

#[derive(Default, Debug)]
pub struct ByteCodeCompiler{
  functions: HashMap<String, ByteCodeFunction>
}

impl ByteCodeCompiler{
  pub fn define_fn( &self, name: String ) -> ByteCodeFunction{
    ByteCodeFunction {
      name,
      blocks: IndexMap::new()
    }
  }

  pub fn compile( self, heap: &mut CompileTimeHeap ) -> CompiledUdon{
    let mut entry_points = HashMap::new();
    let mut bytes = vec![];

    // Push init
    let mut has_init = false;
    let mut init_block = vec![];
    let stack = CompileTimeStack::new(heap, &mut init_block, 64);

    // Figure out function starts
    let mut function_start = HashMap::new();
    let mut functions = vec![];

    {
      let mut byte_index = 0;

      for ( name, func ) in self.functions{
        function_start.insert(name.clone(), byte_index);

        if name == "Start__"{
          assert_eq!(22, init_block.len());
          byte_index += init_block.len() * 4;
        }

        for ( _, block ) in &func.blocks{
          for op in block{
            if let UdonInstruction::CallInternal(_) = op{
              byte_index += 18 * 4;
              // Internal function calls are actually 18 instructions instead of 1. Thanks UDON
            } else{
              byte_index += 4;
            }
          }
        }

        byte_index += 18 * 4; // Getting return address
        functions.push(( name, func ));
      }
    }

    for ( name, function ) in functions{
      let expected_start = *function_start.get(&name).unwrap();
      assert_eq!(expected_start, bytes.len() * 4);

      match EXPORTABLE_FUNCTIONS.get(&name){
        Some(name) => {
          entry_points.insert((*name).to_owned(), bytes.len());

          if *name == "_start"{
            has_init = true;
            bytes.append(&mut init_block);
          }

          compile_function(function, &mut bytes, &stack, heap, &function_start);
        },
        None => {
          compile_function(function, &mut bytes, &stack, heap, &function_start);
        }
      }
    }

    if !has_init{
      entry_points.insert("_start".to_owned(), bytes.len());
      bytes.append(&mut init_block);
    }

    let bytes: Vec<_> = bytes.iter().map(|x| x.to_be_bytes()).collect();
    CompiledUdon { entry_points, bytes: bytes.concat() }
  }
}

pub struct CompiledUdon{
  pub entry_points: HashMap<String, usize>,
  pub bytes: Vec<u8>
}

fn compile_function( 
  function: ByteCodeFunction,
  bytes: &mut Vec<u32>,
  stack: &CompileTimeStack,
  heap: &mut CompileTimeHeap,
  function_start: &HashMap<String, usize>
){
  // Function code
  let offset = bytes.len() as u32 * 4;
  let mut byte_code_index: u32 = 0;
  let mut blocks = HashMap::new();

  for ( block_addr, instructions ) in &function.blocks{
    blocks.insert(block_addr, byte_code_index);
    for op in instructions{
      if let UdonInstruction::CallInternal(_) = op{
        byte_code_index += 18 * 4; 
        // Internal function calls are actually 18 instructions instead of 1. Thanks UDON
      } else {
        byte_code_index += 4;
      }
    }
  }

  for ( addr, instructions ) in &function.blocks{
    let expected_addr = *blocks.get(addr).unwrap() + offset;
    assert_eq!(expected_addr as usize, bytes.len() * 4);

    for op in instructions{
      match op{
        UdonInstruction::CallInternal(name) => {
          // Return address should be the current position +16 (stack push), +2 (jump command)
          let return_addr = heap.push_const_value(Value::UInt((bytes.len() as u32 + 16 + 2) * 4));
          stack.push(bytes, heap, return_addr as u32);

          let function_addr = *function_start.get(name).unwrap();

          bytes.push(OpCode::Jump as u32);
          bytes.push(function_addr as u32);
        },
        UdonInstruction::BlockAddr(addr) => bytes.push(*blocks.get(&addr).unwrap() + offset),
        UdonInstruction::OpCode(code) => bytes.push(code.clone() as u32),
        UdonInstruction::Value(value) => bytes.push(*value)
      }
    }
  }

  // Check return address
  let jump_addr = stack.pop(bytes, heap);
  bytes.push(OpCode::JumpIndirect as u32);
  bytes.push(jump_addr);
}