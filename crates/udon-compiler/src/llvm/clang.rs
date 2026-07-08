use std::process::Command;

pub fn compile_clang_to_ir( path: &'static str ) -> String{
  let path = &path[0..path.len() - 4];
  
  let out = Command::new("clang").args(["-S", format!("{}.cpp", path).as_str(), "-emit-llvm"]).spawn().unwrap().wait().unwrap();
  if !out.success(){
    panic!("{}", out);
  }

  let out = Command::new("llvm-as").args([format!("{}.ll", path).as_str(), "-o", format!("{}.bc", path).as_str()]).spawn().unwrap().wait().unwrap();
  if !out.success(){
    panic!("{}", out);
  }

  format!("{}.bc", path)
}