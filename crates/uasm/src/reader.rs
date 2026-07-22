use std::{fs::File, io::Read, path::Path};

use udon::UdonProgram;

pub fn read_uasm_from_path( path: impl AsRef<Path> ) -> UdonProgram{
  let mut file = File::open(path).unwrap();
  read_uasm(&mut file)
}

pub fn read_uasm( _buf: &mut impl Read ) -> UdonProgram{
  unimplemented!();
  // TODO: Parse UASM
}