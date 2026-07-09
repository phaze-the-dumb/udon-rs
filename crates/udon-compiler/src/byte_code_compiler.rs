use std::collections::HashMap;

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
  CallInternal(String)
}

#[derive(Debug)]
pub struct ByteCodeFunction<'a>{
  name: String,
  instructions: Vec<UdonInstruction>,
  compiler: &'a mut ByteCodeCompiler
}

impl ByteCodeFunction<'_>{
  pub fn build( self ){
    self.compiler.functions.insert(self.name, self.instructions);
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
}

#[derive(Default, Debug)]
pub struct ByteCodeCompiler{
  functions: HashMap<String, Vec<UdonInstruction>>
}

impl ByteCodeCompiler{
  pub fn define_fn<'a>( &'a mut self, name: String ) -> ByteCodeFunction<'a>{
    ByteCodeFunction {
      name,
      instructions: vec![],
      compiler: self
    }
  }

  pub fn compile( self ) -> CompiledUdon{
    let mut entry_points = HashMap::new();
    let mut bytes = vec![];

    for ( fn_name, fn_body ) in &self.functions{
      let Some(udon_fn_name) = EXPORTABLE_FUNCTIONS.get(&fn_name).map(|x| *x) else { continue; };
      entry_points.insert(udon_fn_name.to_owned(), bytes.len());

      compile_function(&mut bytes, fn_body, &self.functions);

      bytes.push((OpCode::Jump as u32).to_be_bytes());
      bytes.push(i32::MAX.to_be_bytes());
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
  fn_body: &Vec<UdonInstruction>,
  functions: &HashMap<String, Vec<UdonInstruction>>
){
  for inst in fn_body{
    match inst.clone(){
      UdonInstruction::CallInternal(call_fn_name) => {
        let fn_body = functions.get(&call_fn_name).unwrap();
        compile_function(bytes, fn_body, functions);
      },
      UdonInstruction::OpCode(opcode) => bytes.push((opcode as u32).to_be_bytes()),
      UdonInstruction::Value(value) => bytes.push(value.to_be_bytes())
    }
  }
}