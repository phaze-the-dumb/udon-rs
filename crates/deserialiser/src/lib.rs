use core::panic;
use std::collections::HashMap;

use bytes::{Buf, Bytes};
use udon_symbols::Value;

mod entry_types;
mod odin_str_ext;
mod into;

pub mod util;

use crate::{entry_types::{EntryTypes, is_next_array, peek_entry}, odin_str_ext::OdinStrExt};

pub use into::UdonProgramFromValue;

// TODO: store reference node ids

pub struct Deserialiser{
  buf: Bytes,
  type_map: HashMap<i32, String>,
  depth: usize,
  start_size: usize,
}

impl Deserialiser{
  pub fn new( dat: Vec<u8> ) -> Self{
    Self {
      start_size: dat.len(),
      buf: Bytes::from(dat),
      type_map: HashMap::new(),
      depth: 0,
    }
  }

  pub fn read( &mut self ) -> ( Option<String>, Value ){
    self.read_type()
  }

  fn read_type( &mut self ) -> ( Option<String>, Value ){
    let ( name, type_ ) = peek_entry(&mut self.buf);

    println!("{:?} {:?}", &name, &type_);

    let value = match type_{
      n @ (EntryTypes::EndOfNode | EntryTypes::EndOfArray | EntryTypes::EndOfStream) => {
        if n != EntryTypes::EndOfArray{ self.exit_node(n); }
        Value::Break
      },

      EntryTypes::NamedString | EntryTypes::UnnamedString => Value::String(self.buf.get_odin_str()),
      EntryTypes::NamedUShort | EntryTypes::UnnamedUShort => Value::UShort(self.buf.get_u16_le()),
      EntryTypes::NamedShort | EntryTypes::UnnamedShort => Value::Short(self.buf.get_i16_le()),
      EntryTypes::NamedUInt | EntryTypes::UnnamedUInt => Value::UInt(self.buf.get_u32_le()),
      EntryTypes::NamedInt | EntryTypes::UnnamedInt => Value::Int(self.buf.get_i32_le()),
      EntryTypes::NamedULong | EntryTypes::UnnamedULong => Value::ULong(self.buf.get_u64_le()),
      EntryTypes::NamedLong | EntryTypes::UnnamedLong => Value::Long(self.buf.get_i64_le()),

      EntryTypes::NamedFloat | EntryTypes::UnnamedFloat => Value::Float(self.buf.get_f32_le()),
      EntryTypes::NamedDouble | EntryTypes::UnnamedDouble => Value::Double(self.buf.get_f64_le()),
      
      EntryTypes::PrimitiveArray => {
        let val = self.read_primitive_array();
        Value::Array(val)
      }

      EntryTypes::StartOfArray => {
        let val = self.read_array();
        Value::Array(val)
      }

      EntryTypes::UnnamedStartOfStructNode |
      EntryTypes::NamedStartOfStructNode => {
        let ( struct_name, id ) = self.enter_node(type_);

        if is_next_array(&mut self.buf){
          let ( _, value ) = self.read_type();
          value
        } else{
          Value::Struct { name: struct_name, id, value: self.read_struct() }
        }
      }

      EntryTypes::NamedStartOfReferenceNode |
      EntryTypes::UnnamedStartOfReferenceNode => {
        let ( struct_name, id ) = self.enter_node(type_);

        if is_next_array(&mut self.buf){
          let ( _, value ) = self.read_type();
          value
        } else{
          Value::Struct { name: struct_name, id, value: self.read_struct() }
        }
      },

      EntryTypes::NamedInternalReference | 
      EntryTypes::UnnamedInternalReference => {
        Value::InternalReference(self.buf.get_i32_le())
      },

      EntryTypes::NamedNull | EntryTypes::UnnamedNull => Value::Null,

      _ => panic!("Tried to read value that hasn't been implemented.")
    };

    println!("{:?}", &value);

    ( name, value )
  }

  fn enter_node(  &mut self, type_entry: EntryTypes ) -> ( Option<String>, i32 ){
    self.depth += 1;
    println!("enter node {}", self.depth);
      
    match type_entry{
      EntryTypes::NamedStartOfReferenceNode |
      EntryTypes::UnnamedStartOfReferenceNode => {
        let ( type_, type_id ) = self.read_type_entry();
        let _id = self.buf.get_i32_le();

        ( type_, type_id )
      },

      EntryTypes::NamedStartOfStructNode |
      EntryTypes::UnnamedStartOfStructNode => {
        let ( type_, type_id ) = self.read_type_entry();

        ( type_, type_id )
      },

      _ => ( None, -1 )
    }
  }

  fn exit_node( &mut self, type_entry: EntryTypes ){
    if type_entry == EntryTypes::EndOfNode || type_entry == EntryTypes::EndOfStream{
      self.depth -= 1;
    } else{
      panic!("Tried to exit node before should be be able to exit");
    }

    println!("exit node {}", self.depth);
  }

  fn read_type_entry( &mut self ) -> ( Option<String>, i32 ){
    let entry_byte = self.buf.get_u8();

    let entry_type = if self.buf.remaining() > 0{
      EntryTypes::try_from(entry_byte).unwrap_or(EntryTypes::Invalid)
    } else{
      EntryTypes::EndOfStream
    };

    match entry_type{
      EntryTypes::TypeID => {
        let id = self.buf.get_i32_le();
        ( Some(self.type_map.get(&id).unwrap().clone()), id )
      },
      EntryTypes::TypeName => {
        let id = self.buf.get_i32_le();
        let name = self.buf.get_odin_str();

        self.type_map.insert(id, name.clone());
        ( Some(name), id )
      },
      EntryTypes::UnnamedNull => {
        ( None, -1 )
      }
      _ => {
        panic!("Expected TypeName, TypeID or UnnamedNull entry flag for reading type data, but instead got the entry flag: {:#?}.", entry_type);
      }
    }
  }

  fn read_struct( &mut self ) -> HashMap<String, Value>{
    let mut obj = HashMap::new();

    loop {
      let ( name, value ) = self.read_type();
      if value == Value::Break{ break; }

      obj.insert(name.unwrap_or_else(|| "".to_owned()), value);
    }

    obj
  }

  fn read_array( &mut self ) -> Vec<( Option<String>, Value )>{
    let _length = self.buf.get_i64_le();

    let mut array = vec![];

    loop {
      let ( name, value ) = self.read_type();

      if value == Value::Break{ break; }
      array.push(( name, value ));
    }

    println!("{}", self.start_size - self.buf.len());
    assert_eq!(self.read_type().1, Value::Break);

    array
  }

  fn read_primitive_array( &mut self ) -> Vec<( Option<String>, Value )>{
    let element_count = self.buf.get_i32_le();
    let bytes_per_element = self.buf.get_i32_le();

    let length = element_count * bytes_per_element;

    let mut array = vec![];

    for _ in 0..length{
      let mut bytes = vec![0u8; bytes_per_element as usize];
      self.buf.copy_to_slice(&mut bytes);

      array.push(( None, Value::parse_primitive(bytes)))
    }

    assert_eq!(self.read_type().1, Value::Break);

    array
  }
}