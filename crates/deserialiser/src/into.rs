use udon::{UdonHeap, UdonProgram};
use udon_symbols::Value;

use crate::util;

pub trait UdonProgramFromValue<T>{
  fn to_udon(self) -> T;
}

impl UdonProgramFromValue<UdonProgram> for Value{
  fn to_udon(self) -> UdonProgram {
    let mut obj = self.as_struct().unwrap();

    let symbol_table = util::read_array_as_struct(&obj.get("EntryPoints").unwrap());

    let symbols = symbol_table.get("Symbols").unwrap().1
      .as_array().unwrap().iter().map(|( _, value )| {
        let symbol = util::read_array_as_struct(value);

        ( 
          symbol.get("Name").unwrap().1.as_string().unwrap(), 
          symbol.get("Address").unwrap().1.as_uint().unwrap() as usize
        )
      }).collect();

    UdonProgram {
      instruction_set_identifier: obj.remove("InstructionSetIdentifier").unwrap().as_string().unwrap(),
      instruction_set_version: obj.remove("InstructionSetVersion").unwrap().as_int().unwrap(),
      byte_code: obj.remove("ByteCode").unwrap().as_array().unwrap().iter().map(| x | x.clone().1.as_byte().unwrap()).collect(),
      entry_points: symbols,
      heap: obj.remove("Heap").unwrap().to_udon(),
    }
  }
}

impl UdonProgramFromValue<UdonHeap> for Value{
  fn to_udon(self) -> UdonHeap {
    let dat = self.as_array().unwrap();
    let heap_values = dat[3].clone().1.as_array().unwrap();

    // TODO: the vrcsdk caches the type, maybe we should too?

    UdonHeap::from(heap_values.iter().map(|x|{
      let mut x = x.clone().1.as_struct().unwrap();
      let values = x.remove("Item2").unwrap().as_struct().unwrap();

      let value = values.values().nth(0).unwrap();
      value.clone()
    }).collect::<Vec<_>>())
  }
}