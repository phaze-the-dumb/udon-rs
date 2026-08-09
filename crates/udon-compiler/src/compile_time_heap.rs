use std::collections::HashMap;

use inkwell::{module::GlobalIterator, values::AsValueRef};
use udon::UdonHeap;
use udon_symbols::Value;
use udon_vm::OpCode;

use crate::value_ext::LLVMValueExt;

#[derive(Debug)]
pub struct CompileTimeHeap{
  values: Vec<Value>,
  constant_values: Vec<bool>,
  llvm_to_udon_heap_lookup: HashMap<u64, usize>
}

impl Default for CompileTimeHeap{
  fn default() -> Self {
    Self { 
      values: Vec::default(),
      constant_values: Vec::default(),
      llvm_to_udon_heap_lookup: HashMap::default()
    }
  }
}

impl CompileTimeHeap{
  pub fn push_globals( &mut self, globals: GlobalIterator<'_> ){
    for global in globals{
      let address = global.as_value_ref() as u64;

      let init = global.get_initializer().unwrap();
      self.push_llvm_value(address, init.try_into_value().unwrap());
    }
  }

  pub fn push_llvm_value( &mut self, address: u64, value: Value ) -> usize{
    let heap_index = self.values.len();

    self.llvm_to_udon_heap_lookup.insert(address, heap_index);
    self.values.push(value);
    self.constant_values.push(false);

    heap_index
  }

  pub fn push_llvm_pointer( &mut self, llvm_src_addr: u64, llvm_dst_addr: u64 ){
    let src_addr = self.llvm_to_udon_heap_lookup.get(&llvm_src_addr).unwrap().clone();
    self.llvm_to_udon_heap_lookup.insert(llvm_dst_addr, src_addr);
  }

  pub fn push_value( &mut self, value: Value ) -> usize{
    let heap_index = self.values.len();
    self.values.push(value);
    self.constant_values.push(false);

    heap_index
  }

  pub fn push_const_value( &mut self, value: Value ) -> usize{
    let mut heap_index = 0;
    let mut val_found = false;

    for i in 0..self.values.len(){
      if self.values[i] == value && self.constant_values[i]{
        heap_index = i;
        val_found = true;

        break;
      }
    }

    if val_found{
      heap_index
    } else{
      heap_index = self.values.len();

      self.values.push(value);
      self.constant_values.push(true);

      heap_index
    }
  }

  pub fn set_at_llvm_addr( &mut self, address: u64, value: Value ){
    let heap_index = self.llvm_to_udon_heap_lookup.get(&address).unwrap().clone();
    self.values[heap_index] = value;
  }

  pub fn get_heap_addr( &self, llvm_addr: u64 ) -> usize{
    self.llvm_to_udon_heap_lookup.get(&llvm_addr).unwrap().clone()
  }

  pub fn get_or_create_null_heap_addr( &mut self, llvm_addr: u64 ) -> usize{
    self.llvm_to_udon_heap_lookup
      .get(&llvm_addr).map(|x| *x)
      .unwrap_or_else(|| self.push_llvm_value(llvm_addr, Value::Null))
  }
}

impl Into<UdonHeap> for CompileTimeHeap {
  fn into(self) -> UdonHeap {
    UdonHeap::from(self.values)
  }
}

pub struct CompileTimeStack{
  stack_offset: usize,
}

impl CompileTimeStack{
  pub fn new( udon_heap: &mut CompileTimeHeap, udon_bytes: &mut Vec<u32>, stack_size: usize ) -> CompileTimeStack{
    let stack_offset = udon_heap.values.len();

    udon_heap.push_value(Value::Int(0)); // (Stack head) stack_offset + 0
    udon_heap.push_value(Value::Null); // (Stack) stack_offset + 1
    udon_heap.push_value(Value::Null); // (Stack result) stack_offset + 2
    udon_heap.push_const_value(Value::Int(1)); // (Const 1) stack_offset + 3

    udon_bytes.push(OpCode::Push as u32);
    udon_bytes.push(udon_heap.push_const_value(Value::Int(stack_size as i32)) as u32);

    udon_bytes.push(OpCode::Push as u32);
    udon_bytes.push(stack_offset as u32 + 1);

    udon_bytes.push(OpCode::Extern as u32);
    udon_bytes.push(udon_heap.push_const_value(Value::String("SystemUInt32Array.__ctor__SystemInt32__SystemUInt32Array".to_owned())) as u32);

    let stack = CompileTimeStack { stack_offset };

    let src_addr = udon_heap.push_const_value(Value::UInt(i32::MAX as u32 - 3));
    stack.push(udon_bytes, udon_heap, src_addr as u32);

    stack
  }

  pub fn push( &self, udon_bytes: &mut Vec<u32>, udon_heap: &mut CompileTimeHeap, src_addr: u32 ){
    let const_1 = self.stack_offset as u32 + 3;
    let stack_addr = self.stack_offset as u32 + 1;
    let stack_head_addr = self.stack_offset as u32 + 0;

    {
      // stack[stack_head] = value
      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_addr);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_head_addr);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(src_addr as u32);
      
      udon_bytes.push(OpCode::Extern as u32);
      udon_bytes.push(udon_heap.push_const_value(Value::String("SystemUInt32Array.__Set__SystemInt32_SystemUInt32__SystemVoid".to_owned())) as u32);
    }

    {
      // stack_head += 1;
      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_head_addr);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(const_1);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_head_addr);

      udon_bytes.push(OpCode::Extern as u32);
      udon_bytes.push(udon_heap.push_const_value(Value::String("SystemInt32.__op_Addition__SystemInt32_SystemInt32__SystemInt32".to_owned())) as u32);
    }
  }

  pub fn pop( &self, udon_bytes: &mut Vec<u32>, udon_heap: &mut CompileTimeHeap ) -> u32{
    let const_1 = self.stack_offset as u32 + 3;
    let stack_result_addr = self.stack_offset as u32 + 2;
    let stack_addr = self.stack_offset as u32 + 1;
    let stack_head_addr = self.stack_offset as u32 + 0;

    {
      // stack_head -= 1;
      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_head_addr);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(const_1);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_head_addr);

      udon_bytes.push(OpCode::Extern as u32);
      udon_bytes.push(udon_heap.push_const_value(Value::String("SystemInt32.__op_Subtraction__SystemInt32_SystemInt32__SystemInt32".to_owned())) as u32);
    }

    {
      // stack_result = stack[stack_head]
      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_addr);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_head_addr);

      udon_bytes.push(OpCode::Push as u32);
      udon_bytes.push(stack_result_addr as u32);
      
      udon_bytes.push(OpCode::Extern as u32);
      udon_bytes.push(udon_heap.push_const_value(Value::String("SystemUInt32Array.__Get__SystemInt32__SystemUInt32".to_owned())) as u32);
    }

    stack_result_addr
  }
}