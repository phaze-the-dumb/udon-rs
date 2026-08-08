use udon_vm::UdonVM;

fn main(){
  let program = uasm::read_uasm_from_path("test.uasm");

  let mut vm = UdonVM::load_program(&program);
  // vm.debug();
  vm.call("_start");
}