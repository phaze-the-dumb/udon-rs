use std::fmt::Debug;

use crate::Value;

pub trait CsValueExt : Sized{
  type Error : Debug;

  fn try_from(value: &Value) -> Result<Self, Self::Error>;
}

impl CsValueExt for bool{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_bool() }
}

impl CsValueExt for String{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_string() }
}

impl CsValueExt for f32{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_float() }
}

impl CsValueExt for f64{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_double() }
}

impl CsValueExt for i16{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_short() }
}

impl CsValueExt for i32{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_int() }
}

impl CsValueExt for i64{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_long() }
}

impl CsValueExt for u16{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_ushort() }
}

impl CsValueExt for u32{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_uint() }
}

impl CsValueExt for u64{
  type Error = anyhow::Error;

  fn try_from(value: &Value) -> Result<Self, Self::Error> { value.as_ulong() }
}