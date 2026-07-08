use crate::udon_heap::UdonHeap;

#[derive(Debug)]
pub struct UdonProgram{
  pub instruction_set_identifier: String,
  pub instruction_set_version: i32,
  pub byte_code: Vec<u8>,
  pub heap: UdonHeap,
}