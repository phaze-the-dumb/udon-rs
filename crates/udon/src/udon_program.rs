use std::collections::HashMap;

use crate::udon_heap::UdonHeap;

#[derive(Debug, serde::Deserialize)]
pub struct UdonProgram{
  pub instruction_set_identifier: String,
  pub instruction_set_version: i32,
  pub byte_code: Vec<u8>,
  pub entry_points: HashMap<String, usize>,
  pub heap: UdonHeap,
}