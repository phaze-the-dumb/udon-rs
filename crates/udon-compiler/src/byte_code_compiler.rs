use std::collections::{HashMap, VecDeque};

use indexmap::IndexMap;
use phf::phf_map;
use udon_vm::OpCode;

static EXPORTABLE_FUNCTIONS: phf::Map<&'static str, &'static str> = phf_map! {
  "Start" => "_start",
  "Update" => "_update"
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

  pub fn compile( self ) -> CompiledUdon{
    let mut entry_points = HashMap::new();
    let mut bytes = vec![];

    let mut offset = 0;

    for ( fn_name, fn_body ) in &self.functions{
      let Some(udon_fn_name) = EXPORTABLE_FUNCTIONS.get(&fn_name).map(|x| *x) else { continue; };
      entry_points.insert(udon_fn_name.to_owned(), bytes.len());

      if udon_fn_name == "_start"{
        for ( fn_name, fn_body ) in &self.functions{
          dbg!(&fn_name);
          if !fn_name.starts_with("init:"){ continue; }
          offset += compile_function(&mut bytes, &fn_body.blocks, &self.functions, offset);
        }
      }

      offset += compile_function(&mut bytes, &fn_body.blocks, &self.functions, offset);

      bytes.push((OpCode::Jump as u32).to_be_bytes());
      bytes.push((i32::MAX - 3).to_be_bytes());
    }

    CompiledUdon { entry_points, bytes: bytes.concat() }
  }
}

pub struct CompiledUdon{
  pub entry_points: HashMap<String, usize>,
  pub bytes: Vec<u8>
}

fn compile_function( 
  bytes: &mut Vec<[ u8; 4 ]>, 
  fn_body: &IndexMap<u64, Vec<UdonInstruction>>,
  functions: &HashMap<String, ByteCodeFunction>,
  offset: usize
) -> usize{
  let mut byte_code_index = 0;
  let mut byte_code = Vec::new();
  let mut blocks = HashMap::new();

  let mut fn_bytes_map = VecDeque::new();

  for ( block_addr, block ) in fn_body{
    blocks.insert(*block_addr, byte_code_index);

    for inst in block{
      match inst.clone(){
        UdonInstruction::CallInternal(call_fn_name) => {
          let fn_body = functions.get(&call_fn_name).unwrap();

          byte_code_index += 4;
          byte_code.push(UdonInstruction::OpCode(OpCode::Nop));

          let mut fn_bytes = vec![];
          let length = compile_function(&mut fn_bytes, &fn_body.blocks, functions, offset + byte_code_index);

          fn_bytes_map.push_back(fn_bytes);
          byte_code_index += length;

          byte_code.push(inst.clone());

          byte_code_index += 4;
          byte_code.push(UdonInstruction::OpCode(OpCode::Nop));
        },
        n @ _ => {
          byte_code_index += 4;
          byte_code.push(n);
        }
      }      
    }
  }

  let length = byte_code.len() * 4;
  for byte in byte_code{
    match byte{
      UdonInstruction::CallInternal(_) => {
        let fn_bytes = fn_bytes_map.pop_front().unwrap();
        for byte in fn_bytes{ bytes.push(byte); }
      },
      UdonInstruction::BlockAddr(addr) => {
        bytes.push((( *blocks.get(&addr).unwrap() + offset ) as u32).to_be_bytes())
      },
      UdonInstruction::OpCode(code) => bytes.push((code as u32).to_be_bytes()),
      UdonInstruction::Value(value) => bytes.push(value.to_be_bytes()),
    }
  }

  length
}