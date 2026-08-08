use std::fmt::Debug;

use crate::Value;

pub trait CsValuePtrExt : Sized{
  type Error : Debug;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error>;
}

impl CsValuePtrExt for bool{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_bool() } }
}

impl CsValuePtrExt for String{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_string() } }
}

impl CsValuePtrExt for f32{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_float() } }
}

impl CsValuePtrExt for f64{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_double() } }
}

impl CsValuePtrExt for i16{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_short() } }
}

impl CsValuePtrExt for i32{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_int() } }
}

impl CsValuePtrExt for i64{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_long() } }
}

impl CsValuePtrExt for u16{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_ushort() } }
}

impl CsValuePtrExt for u32{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_uint() } }
}

impl CsValuePtrExt for u64{
  type Error = anyhow::Error;

  fn try_from(value: *mut Value) -> Result<Self, Self::Error> { unsafe { value.as_ref().unwrap().as_ulong() } }
}