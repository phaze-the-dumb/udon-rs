use std::collections::HashMap;

use anyhow::bail;

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(tag = "t", content = "c")]
pub enum Value{
  Struct{ name: Option<String>, id: i32, value: HashMap<String, Value> },
  Array(Vec<( Option<String>, Value )>),
  String(String),

  UShort(u16),
  Short(i16),
  UInt(u32),
  Int(i32),
  ULong(u64),
  Long(i64),

  Bool(bool),

  Float(f32),
  Double(f64),

  Byte(u8),
  Bytes(Vec<u8>),

  InternalReference(i32),
  Null,

  Break // Special type, used to tell parser that it should finish reading this node
}

impl Value{
  pub fn parse_primitive( bytes: Vec<u8> ) -> Value{
    // We don't have information about what value this should be, but we can guess.
    //  this logic is likely to change

    match bytes.len(){
      1 => Value::Byte(bytes[0]),

      2 => Value::Short(i16::from_le_bytes([ bytes[0], bytes[1] ])),
      4 => Value::Int(i32::from_le_bytes([ bytes[0], bytes[1], bytes[2], bytes[3] ])),
      8 => Value::Long(i64::from_le_bytes([ bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7] ])),

      _ => Value::Bytes(bytes)
    }
  }

  pub fn print( &self ) -> String{
    match self{
      Self::String(val) => format!("\"{}\"", val),

      Self::Float(val) => format!("{}", val),
      Self::Double(val) => format!("{}", val),

      Self::Short(val) => format!("{}", val),
      Self::UShort(val) => format!("{}", val),

      Self::Int(val) => format!("{}", val),
      Self::UInt(val) => format!("{}", val),

      Self::Long(val) => format!("{}", val),
      Self::ULong(val) => format!("{}", val),

      Self::Null => "null".to_owned(),

      _ => panic!("UNPRINTABLE! {:?}", self),
    }
  }

  pub fn get_cs_type(&self) -> &'static str{
    match self {
      Value::Short(_) => "SystemInt16",
      Value::UShort(_) => "SystemUInt16",
      Value::Int(_) => "SystemInt32",
      Value::UInt(_) => "SystemUInt32",
      Value::Long(_) => "SystemInt64",
      Value::ULong(_) => "SystemUInt64",

      Value::Float(_) => "SystemSingle",
      Value::Double(_) => "SystemDouble",

      Value::String(_) => "SystemString",

      Value::Null => "SystemObject",

      Value::Byte(_) => "SystemByte",

      _ => { panic!("UNKNOWN TYPE, {:?}", self); }
    }
  }

  pub fn as_struct( &self ) -> anyhow::Result<HashMap<String, Value>>{
    if let Self::Struct { id: _, name: _, value } = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_array( &self ) -> anyhow::Result<Vec<( Option<String>, Value )>>{
    if let Self::Array(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_string( &self ) -> anyhow::Result<String>{
    if let Self::String(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_ushort( &self ) -> anyhow::Result<u16>{
    if let Self::UShort(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_short( &self ) -> anyhow::Result<i16>{
    if let Self::Short(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_uint( &self ) -> anyhow::Result<u32>{
    if let Self::UInt(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_int( &self ) -> anyhow::Result<i32>{
    if let Self::Int(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_ulong( &self ) -> anyhow::Result<u64>{
    if let Self::ULong(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_long( &self ) -> anyhow::Result<i64>{
    if let Self::Long(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_bool( &self ) -> anyhow::Result<bool>{
    if let Self::Bool(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_float( &self ) -> anyhow::Result<f32>{
    if let Self::Float(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_double( &self ) -> anyhow::Result<f64>{
    if let Self::Double(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_byte( &self ) -> anyhow::Result<u8>{
    if let Self::Byte(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_bytes( &self ) -> anyhow::Result<Vec<u8>>{
    if let Self::Bytes(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }

  pub fn as_internal_reference( &self ) -> anyhow::Result<i32>{
    if let Self::InternalReference(value) = self{
      Ok(value.clone())
    } else{
      bail!("Invalid type {:?}", self)
    }
  }
}

impl From<u8> for Value{
  fn from(value: u8) -> Self { Value::Byte(value) }
}

impl From<u16> for Value{
  fn from(value: u16) -> Self { Value::UShort(value) }
}

impl From<u32> for Value{
  fn from(value: u32) -> Self { Value::UInt(value) }
}

impl From<u64> for Value{
  fn from(value: u64) -> Self { Value::ULong(value) }
}

impl From<i16> for Value{
  fn from(value: i16) -> Self { Value::Short(value) }
}

impl From<i32> for Value{
  fn from(value: i32) -> Self { Value::Int(value) }
}

impl From<i64> for Value{
  fn from(value: i64) -> Self { Value::Long(value) }
}

impl From<f32> for Value{
  fn from(value: f32) -> Self { Value::Float(value) }
}

impl From<f64> for Value{
  fn from(value: f64) -> Self { Value::Double(value) }
}

impl From<bool> for Value{
  fn from(value: bool) -> Self { Value::Bool(value) }
}

impl From<String> for Value{
  fn from(value: String) -> Self { Value::String(value) }
}

impl<T> From<Vec<T>> for Value
where
  T: Into<Value>
{
  fn from(value: Vec<T>) -> Self {
    let mut vals = vec![];

    for val in value{
      vals.push(( None, val.into() ));
    }

    Value::Array(vals)
  }
}

impl From<( &str, &str )> for Value {
  fn from(( type_, value ): ( &str, &str )) -> Self {
    if value == "null" { return Value::Null }

    match &type_[1..]{
      "SystemUInt16" => Value::UShort(value.parse().unwrap()),
      "SystemUInt32" => Value::UInt(value.parse().unwrap()),
      "SystemUInt64" => Value::ULong(value.parse().unwrap()),

      "SystemInt16" => Value::Short(value.parse().unwrap()),
      "SystemInt32" => Value::Int(value.parse().unwrap()),
      "SystemInt64" => Value::Long(value.parse().unwrap()),

      "SystemSingle" => Value::Float(value.parse().unwrap()),
      "SystemDouble" => Value::Double(value.parse().unwrap()),

      "SystemString" => Value::String(value[1..value.len() - 1].to_owned()),

      "SystemObject" => panic!("Cannot initialise SystemObject from heap."),

      _ => panic!("Invalid type: {}", type_)
    }
  }
}