use std::fmt::Debug;

use udon_symbols::Value;

pub struct UdonExternCallable{
  pub name: String,
  pub arg_count: usize,
  pub call: Box<dyn FnMut( Vec<*mut Value> ) -> Value>
}

impl Debug for UdonExternCallable{
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    writeln!(f, "{} ({})", self.name, self.arg_count)?;
    Ok(())
  }
}