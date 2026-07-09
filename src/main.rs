use std::{thread, time::Duration};

use udon_compiler::uasm;
use udon_vm::UdonVM;

fn main() {
  let program = udon_compiler::compile("test.cpp");
  dbg!(&program);
  uasm::write_uasm(&program, "test.uasm");

  let mut vm = UdonVM::load_program(&program);
  vm.debug();
  vm.call("_start");
}