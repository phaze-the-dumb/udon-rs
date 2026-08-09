use std::{collections::HashMap, fs::File, io::Read, path::Path, str::Split};

use anyhow::bail;
use udon::UdonProgram;
use udon_symbols::Value;
use udon_vm::OpCode;

pub fn read_uasm_from_path(path: impl AsRef<Path>) -> UdonProgram {
  let mut file = File::open(path).unwrap();
  read_uasm(&mut file)
}

pub fn read_uasm(buf: &mut impl Read) -> UdonProgram {
  let mut asm = String::new();
  buf.read_to_string(&mut asm).unwrap();

  let mut heap_lookup = None;
  let mut udon_program = UdonProgram {
    instruction_set_identifier: "UDON".to_owned(),
    instruction_set_version: 1,
    byte_code: Vec::default(),
    entry_points: HashMap::default(),
    heap: Vec::default().into()
  };

  let mut lines = asm.split("\n");
  while let Some(line) = lines.next().map(|x| x.trim()) {
    match line {
      ".data_start" => {
        let lookup = read_uasm_heap(&mut udon_program, &mut lines);
        heap_lookup = Some(lookup);
      },
      ".code_start" => read_uasm_byte_code(&mut udon_program, &mut lines, &heap_lookup).unwrap(),
      "" | " " => {},
      _ => panic!("Unexpected Line: {}", line),
    }
  }

  // dbg!(&udon_program);
  udon_program
}

fn read_uasm_byte_code( 
  udon_program: &mut UdonProgram,
  lines: &mut Split<'_, &str>,
  heap_lookup: &Option<HashMap<String, usize>> 
) -> anyhow::Result<()>{
  let Some(heap_lookup) = heap_lookup else { panic!("Data section should be defined before the code section.") };
  
  let mut exports = vec![];
  let mut symbols = HashMap::new();

  let mut i = 0;
  let mut reading_byte_code = false;

  let mut byte_code = vec![];

  let mut first = true;

  while let Some(line) = lines.next().map(|x| x.trim()) {
    if first && !line.starts_with(".export ") && !line.ends_with(":"){
      reading_byte_code = true;
      first = false;
    }

    if reading_byte_code{
      let ( opcode, arg ) = line.split_once(", ").unwrap_or_else(|| ( line, "" ));

      if let Ok(code) = OpCode::from_asm_string(opcode){
        match code{
          OpCode::Nop |
          OpCode::Pop |
          OpCode::Copy => {
            byte_code.push(code as u32);
            i += 1;
          },

          OpCode::Push |
          OpCode::JumpIfFalse |
          OpCode::Jump |
          OpCode::Extern |
          OpCode::Annotation |
          OpCode::JumpIndirect => {
            byte_code.push(code as u32);
            byte_code.push(read_uasm_arg(udon_program, arg, heap_lookup)?);

            i += 2;
          }
        }
      } else{
        reading_byte_code = false;
      }

    }

    // This seems dumb because it could be an if-else, 
    // but the first if can change the value of reading_byte_code
    if !reading_byte_code{
      match line{
        ".code_end" => break,
        _ => {
          if line.starts_with(".export "){
            let func_name = line.replacen(".export ", "", 1);
            exports.push(func_name);
          } else{
            dbg!(&line);

            let ( name, colon ) = line.split_at(line.len() - 1);
            assert_eq!(colon, ":");

            symbols.insert(name.to_owned(), i * 4);
            reading_byte_code = true;
          }
        }
      }
    }
  }

  for export in exports{
    let addr = symbols.get(&export).unwrap().clone();
    udon_program.entry_points.insert(export, addr as usize);
  }

  udon_program.byte_code = byte_code
    .iter()
    .map(|x| x.to_be_bytes())
    .collect::<Vec<_>>()
    .concat();

  Ok(())
}

fn read_uasm_arg(
  udon_program: &mut UdonProgram,
  arg: &str,
  heap_lookup: &HashMap<String, usize>
) -> anyhow::Result<u32>{
  if arg.starts_with("0x"){
    let arg = arg.replacen("0x", "", 1);
    let addr = u32::from_str_radix(&arg, 16)?;

    Ok(addr)
  } else if arg.starts_with("\""){
    let value = &arg[1..arg.len() - 1];

    let addr = udon_program.heap.len();
    udon_program.heap.push(Value::String(value.to_owned()));

    Ok(addr as u32)
  } else{
    let Some(addr) = heap_lookup.get(arg).map(|x| x.clone()) 
    else { bail!("Invalid heap variable name.") };

    Ok(addr as u32)
  }
}

fn read_uasm_heap(
  udon_program: &mut UdonProgram,
  lines: &mut Split<'_, &str>
) -> HashMap<String, usize>{
  let mut heap_lookup = HashMap::new();
  let mut heap = vec![];

  while let Some(line) = lines.next().map(|x| x.trim()) {
    match line{
      ".data_end" => break,
      _ => {
        let Some(( var_name, var )) = line.split_once(':') else { panic!("Invalid heap variable definition: {}", line) };
        let Some(( var_type, var_value )) = var.split_once(",") else { panic!("Invalid heap variable definition: {}", line) };

        let value: Value = ( var_type.trim(), var_value.trim() ).into();

        heap_lookup.insert(var_name.trim().to_owned(), heap.len());
        heap.push(value);
      }
    }
  };

  udon_program.heap = heap.into();
  heap_lookup
}