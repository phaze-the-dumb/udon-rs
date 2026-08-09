use core::panic;
use std::{collections::{HashMap, VecDeque}, ptr::null_mut};

use ahash::RandomState;
use udon::{UdonHeap, UdonProgram};
use udon_symbols::Value;

use crate::callable::UdonExternCallable;

mod callable;
mod opcode;

pub use opcode::OpCode;

const INSTRUCTION_SET_IDENTIFIER: &'static str = "UDON";
const INSTRUCTION_SET_VERSION: i32 = 1;

#[derive(Debug)]
pub struct UdonVM{
  heap: UdonHeap,
  processed_bytes: Vec<u32>,
  pub program_counter: usize,
  stack: VecDeque<u32>,
  entry_points: HashMap<String, usize>,
  extern_callables: HashMap<String, UdonExternCallable, RandomState>,
  debug: bool
}

impl UdonVM{
  pub fn load_program( program: &UdonProgram ) -> Self{
    if 
      program.instruction_set_identifier != INSTRUCTION_SET_IDENTIFIER ||
      program.instruction_set_version > INSTRUCTION_SET_VERSION
    {
      panic!("Not valid UDON program");
    }

    let mut map = HashMap::default();
    for ( name, ( call, arg_count )  ) in udon_symbols::all(){
      map.insert(name.clone(), UdonExternCallable { name, arg_count, call });
    }

    Self {
      processed_bytes: Self::process_byte_code(program.byte_code.clone()),
      heap: program.heap.clone(),
      program_counter: 0,
      stack: VecDeque::new(),
      entry_points: program.entry_points.clone(),
      extern_callables: map,
      debug: false
    }
  }

  pub fn define_symbol( &mut self, extern_name: &'static str, arg_count: usize, call: impl FnMut(Vec<*mut Value>) -> Value + 'static ){
    let extern_ = UdonExternCallable {
      name: extern_name.to_owned(),
      arg_count,
      call: Box::new(call)
    };

    self.extern_callables.insert(extern_name.to_owned(), extern_);
  }

  pub fn get_heap(&self) -> Vec<Value>{
    self.heap.get_values()
  }

  pub fn get_stack(&self) -> Vec<u32>{
    self.stack.clone().into()
  }

  pub fn goto( &mut self, fn_name: String ){
    let Some(addr) = self.entry_points.get(&fn_name).map(|x| *x) else{ panic!("Cannot find function {}", fn_name) };
    self.program_counter = addr / 4;
  }

  pub fn call( &mut self, fn_name: &'static str ) -> u32{
    let Some(addr) = self.entry_points.get(fn_name).map(|x| *x) else{ panic!("Cannot find function {}", fn_name) };

    self.program_counter = addr / 4;
    self.interpret()
  }

  pub fn interpret( &mut self ) -> u32{
    let mut result = 0;

    loop {
      if self.step(&mut result){ return result; }
    }
  }

  pub fn step( &mut self, result: &mut u32 ) -> bool{
    if self.program_counter >= self.processed_bytes.len(){ return true; }
    let opcode = OpCode::try_from(self.processed_bytes[self.program_counter]).unwrap();

    if self.debug{
      print!("{:?} ", &opcode);
    }

    match opcode{
      OpCode::Nop => self.program_counter += 1,

      OpCode::Push => {
        if self.debug{ print!("{}", self.processed_bytes[self.program_counter + 1]); }

        self.stack.push_back(self.processed_bytes[self.program_counter + 1]);
        self.program_counter += 2;
      },

      OpCode::Pop => {
        *result = self.stack.pop_back().unwrap();
        self.program_counter += 1;

        if self.debug{ print!("{}", result); }
      },

      OpCode::JumpIfFalse => {
        let heap_addr = self.stack.pop_back().unwrap();
        let heap_val = self.heap.try_get_variable::<bool>(heap_addr).unwrap();

        if !heap_val{
          let target_address = self.processed_bytes[self.program_counter + 1];
          if self.debug{ print!("{}", target_address / 4); }
          // TODO: Check target address.
          self.program_counter = (target_address / 4) as usize;
        } else{
          self.program_counter += 2;
        }
      },

      OpCode::Jump => {
        let target_address = self.processed_bytes[self.program_counter + 1];
        if self.debug{ print!("{}", target_address / 4); }
        // TODO: Check target address.
        self.program_counter = (target_address / 4) as usize;
      },

      OpCode::Extern => {
        let address = self.processed_bytes[self.program_counter + 1];
        let call = self.heap.try_get_variable::<String>(address).unwrap();
        if self.debug{ print!("{}\n", call); }

        let Some(callable) = self.extern_callables.get_mut(&call) else{ panic!("{} EXTERN Callable not found.", call) };
        let mut args_addresses = vec![];
        
        for _ in 0..callable.arg_count{ args_addresses.push(self.stack.pop_back().unwrap()); }

        let mut args = vec![null_mut(); callable.arg_count];

        for i in 0..args_addresses.len(){
          let arg = self.heap.get_variable_ptr(args_addresses[i]);
          if self.debug{ print!(" {:?} ({})", arg, args_addresses[i]); }

          args[i] = arg;
        }

        let return_val = (callable.call)(args);
        if return_val != Value::Null{
          let return_address = *args_addresses.first().unwrap();
          self.heap.set_variable(return_address, return_val);
        }

        self.program_counter += 2;
      },

      OpCode::Annotation => {
        self.program_counter += 2;
      },

      OpCode::JumpIndirect => {
        let target_address = self.heap.try_get_variable::<u32>(self.processed_bytes[self.program_counter + 1]).unwrap();
        if self.debug{ print!("{}", target_address / 4); }
        // TODO: Check target address.
        self.program_counter = (target_address / 4) as usize;
      },

      OpCode::Copy => {
        let dst = self.stack.pop_back().unwrap();
        let src = self.stack.pop_back().unwrap();

        if self.debug{ print!("{} {}", src, dst); }

        self.heap.copy_variable(src, dst);
        self.program_counter += 1;
      }
    }

    if self.debug { 
      println!(""); 

      println!("Stack: {:?}", self.stack);
      println!("Heap: {:?}", self.heap.get_values());
    }

    false
  }

  pub fn debug( &mut self ){ self.debug = true; }

  pub fn process_byte_code( bytes: Vec<u8> ) -> Vec<u32>{
    let top_index = bytes.len() / 4;

    let mut index = 0;
    let mut processed_byte_code = vec![0u32; top_index];

    while index < top_index{
      let uint = Self::uint_from_bytes(&bytes, index * 4);
      let opcode = OpCode::try_from(uint).unwrap();

      match opcode{
        OpCode::Nop |
        OpCode::Pop |
        OpCode::Copy => {
          processed_byte_code[index] = uint;
          index += 1;
        },

        OpCode::Push |
        OpCode::JumpIfFalse |
        OpCode::Jump |
        OpCode::Extern |
        OpCode::Annotation |
        OpCode::JumpIndirect => {
          processed_byte_code[index] = uint;
          processed_byte_code[index + 1] = Self::uint_from_bytes(&bytes, index * 4 + 4);

          index += 2;
        }
      }
    }

    processed_byte_code
  }

  fn uint_from_bytes( bytes: &Vec<u8>, index: usize ) -> u32{
    u32::from_be_bytes([ bytes[index], bytes[index + 1], bytes[index + 2], bytes[index + 3] ])
  }
}