use std::{env, process::Command};

pub fn compile_clang_to_ir( path: &'static str ) -> String{
  let path = &path[0..path.len() - 4];
  let file_name = path.split("/").last().unwrap();
  
  let out = Command::new("clang").args(["-S", format!("{}.cpp", path).as_str(), "-emit-llvm"]).spawn().unwrap().wait().unwrap();
  if !out.success(){
    panic!("{}", out);
  }

  let out = Command::new("llvm-as").args([format!("{}.ll", file_name).as_str(), "-o", "out.bc"]).spawn().unwrap().wait().unwrap();
  if !out.success(){
    panic!("{}", out);
  }

  "out.bc".to_owned()
}