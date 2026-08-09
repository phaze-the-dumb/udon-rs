use std::{ fs::File, io::Write, path::Path };

use udon::UdonProgram;
use udon_vm::{OpCode, UdonVM};

pub fn write_uasm_to_path( program: &UdonProgram, path: impl AsRef<Path> ){
  let mut file = File::create(path).unwrap();
  write_uasm(program, &mut file);
}

pub fn write_uasm( program: &UdonProgram, buf: &mut impl Write ){

  let udon_heap = program.heap.get_values();
  let udon_bytes = UdonVM::process_byte_code(program.byte_code.clone());

  writeln!(buf, ".data_start").unwrap();
  for i in 0..udon_heap.len(){
    let var = &udon_heap[i];
    let type_ = var.get_cs_type();

    writeln!(buf, "_0x{:x}: %{}, {}", i, type_, var.print()).unwrap();
  }
  writeln!(buf, ".data_end").unwrap();

  writeln!(buf, ".code_start").unwrap();

  let mut index = 0;
  loop {
    if index >= udon_bytes.len(){ break }

    for ( name, addr ) in &program.entry_points{
      if *addr == index{
        let name = name;

        writeln!(buf, ".export {}", name).unwrap();
        writeln!(buf, "{}:", name).unwrap();
      }
    }

    let opcode = OpCode::try_from(udon_bytes[index]).unwrap();

    write!(buf, "  {}", opcode.as_asm_string()).unwrap();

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
        write!(buf, ", 0x{:X}", udon_bytes[index + 1]).unwrap();
        index += 2;
      }
    }

    writeln!(buf).unwrap();
  }

  writeln!(buf, ".code_end").unwrap();
}