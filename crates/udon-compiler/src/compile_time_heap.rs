use std::collections::HashMap;

use inkwell::{module::GlobalIterator, values::AsValueRef};
use udon::UdonHeap;
use udon_symbols::Value;

use crate::value_ext::LLVMValueExt;

#[derive(Debug)]
pub struct CompileTimeHeap{
  values: Vec<Value>,
  llvm_to_udon_heap_lookup: HashMap<u64, usize>
}

impl Default for CompileTimeHeap{
  fn default() -> Self {
    Self { 
      values: Vec::default(),
      llvm_to_udon_heap_lookup: HashMap::default()
    }
  }
}

impl CompileTimeHeap{
  pub fn push_globals( &mut self, globals: GlobalIterator<'_> ){
    for global in globals{
      let address = global.as_value_ref() as u64;
      println!("0x{:x}", address);

      let init = global.get_initializer().unwrap();
      self.push_llvm_value(address, init.try_into_value().unwrap());
    }
  }

  pub fn push_llvm_value( &mut self, address: u64, value: Value ) -> usize{
    let heap_index = self.values.len();

    self.llvm_to_udon_heap_lookup.insert(address, heap_index);
    self.values.push(value);

    heap_index
  }

  pub fn push_llvm_pointer( &mut self, llvm_src_addr: u64, llvm_dst_addr: u64 ){
    let src_addr = self.llvm_to_udon_heap_lookup.get(&llvm_src_addr).unwrap().clone();
    self.llvm_to_udon_heap_lookup.insert(llvm_dst_addr, src_addr);
  }

  pub fn push_value( &mut self, value: Value ) -> usize{
    let heap_index = self.values.len();
    self.values.push(value);

    heap_index
  }

  pub fn set_at_llvm_addr( &mut self, address: u64, value: Value ){
    let heap_index = self.llvm_to_udon_heap_lookup.get(&address).unwrap().clone();
    self.values[heap_index] = value;
  }

  pub fn get_heap_addr( &self, llvm_addr: u64 ) -> usize{
    self.llvm_to_udon_heap_lookup.get(&llvm_addr).unwrap().clone()
  }

  pub fn get_or_create_null_heap_addr( &mut self, llvm_addr: u64 ) -> usize{
    for kv in &self.llvm_to_udon_heap_lookup {
      println!("LLVM 0x{:x}: {}", kv.0, kv.1);
    }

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