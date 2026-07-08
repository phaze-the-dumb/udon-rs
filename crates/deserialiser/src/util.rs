use std::collections::HashMap;

use udon_symbols::Value;

/// Because of how odin works, and how my deserialiser doesn't
/// sometimes structs are parsed as arrays, this fixes this after the fact
/// shush, i know, it's stupid
pub fn read_array_as_struct( value: &Value ) -> HashMap<String, ( String, Value )>{
  let array = value.as_array().unwrap();

  let mut next_val_type = "".to_owned();
  let mut map = HashMap::new();

  for i in 0..array.len(){
    if i % 2 == 0{
      let ( name, type_ ) = &array[i];
      if name.is_none() || name.as_ref().unwrap() != "type"{ panic!("Not an actual struct-array thing") }

      next_val_type = type_.as_string().unwrap();
    } else{
      let ( name, value ) = &array[i];
      if name.is_none(){ panic!("Not an actual struct-array thing") }
      
      map.insert(name.clone().unwrap(), ( next_val_type.clone(), value.clone() ));
    }
  }

  map
}