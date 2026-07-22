use std::{ fs::File, io::Write, path::Path };

use rand::RngExt;
use udon::UdonProgram;
use udon_vm::{OpCode, UdonVM};

pub fn write_uasm( program: &UdonProgram, path: impl AsRef<Path> ){
  let file = File::create(path).unwrap();

  let udon_heap = program.heap.get_values();
  let udon_bytes = UdonVM::process_byte_code(program.byte_code.clone());

  writeln!(&file, ".data_start").unwrap();
  for i in 0..udon_heap.len(){
    let var = &udon_heap[i];
    let type_ = var.get_cs_type();

    let mut chars = [0u8; 12];
    rand::rng().fill(&mut chars);

    let name = format!("g_{}", hex::encode(chars));
    writeln!(&file, "_0x{:x}: %{}, {}", i, type_, var.print()).unwrap();
  }
  writeln!(&file, ".data_end").unwrap();

  writeln!(&file, ".code_start").unwrap();

  writeln!(&file, ".export _start").unwrap();
  writeln!(&file, "_start:").unwrap();

  let mut index = 0;
  loop {
    if index >= udon_bytes.len(){ break }
    let opcode = OpCode::try_from(udon_bytes[index]).unwrap();

    write!(&file, "  {}", opcode.as_asm_string()).unwrap();

    match opcode{
      OpCode::Nop |
      OpCode::Pop |
      OpCode::Copy => {
        index += 1;
      },

      OpCode::Push |
      OpCode::JumpIfFalse |
      OpCode::Jump |
      OpCode::Extern |
      OpCode::Annotation |
      OpCode::JumpIndirect => {
        write!(&file, ", 0x{:X}", udon_bytes[index + 1]).unwrap();
        index += 2;
      }
    }

    writeln!(&file).unwrap();
  }

  writeln!(&file, ".code_end").unwrap();
}