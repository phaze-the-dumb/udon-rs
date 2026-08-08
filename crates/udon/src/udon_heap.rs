use anyhow::bail;
use udon_symbols::{CsValueExt, Value};

// Now i don't *like* using pointers here, but rust's 
//  borrow checker deeply offended me while working on this

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct UdonHeap{
  values: Vec<Value>
}

impl From<Vec<Value>> for UdonHeap{
  fn from(value: Vec<Value>) -> Self {
    Self { values: value }
  }
}

impl UdonHeap{
  pub fn try_get_variable<T>( &self, address: u32 ) -> anyhow::Result<T>
  where
    T: CsValueExt
  {
    let Some(var) = self.values.get(address as usize) else { bail!("Cannot find variable") };
    match T::try_from(var){
      Ok(out) => Ok(out),
      Err(err) => {
        dbg!(err, address);
        bail!("Cannot parse.")
      }
    }
  }

  pub fn get_variable( &self, address: u32 ) -> &Value{
    match self.values.get(address as usize){
      Some(val) => val,
      None => &Value::Null
    }
  }

  pub fn get_variable_ptr( &mut self, address: u32 ) -> *mut Value{
    unsafe { self.values.as_mut_ptr().offset(address as isize) }
  }

  pub fn set_variable( &mut self, address: u32, value: Value ){
    self.values[address as usize] = value;
  }

  pub fn copy_variable( &mut self, src_address: u32, dst_address: u32 ){
    self.values[dst_address as usize] = self.values[src_address as usize].clone();
  }

  pub fn get_values( &self ) -> Vec<Value>{
    self.values.clone()
  }

  pub fn len( &self ) -> usize{ self.values.len() }
  pub fn push( &mut self, value: Value ){ self.values.push(value) }
}