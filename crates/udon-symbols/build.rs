use core::panic;
use std::{fs::{self, File}, io::Write, path::{Path, PathBuf}};

const PATH: &'static str = "symbols";

// I would like to find a way to pull this down from unity's 
// scripting docs and make it actually generate it automatically

// TODO: Parse emojis

fn main(){
  let files = scan_dir(PATH);
  let file = File::create("src/lib.rs").unwrap();

  writeln!(&file, "use std::collections::HashMap;").unwrap();
  writeln!(&file, "pub use cs_values::Value;").unwrap();
  writeln!(&file, "pub use cs_values_ext::CsValueExt;\n").unwrap();
  writeln!(&file, "pub use cs_values_ptr_ext::CsValuePtrExt;\n").unwrap();

  writeln!(&file, "mod cs_values;\nmod cs_values_ext;\nmod cs_values_ptr_ext;\n").unwrap();

  let mut all_funcs = vec![];

  for path in files{
    let functions = parse_file(&path);
    let prefix = path.strip_prefix(PATH).unwrap().to_str().unwrap();
    let prefix: Vec<&str> = prefix.split_at(prefix.len() - 3).0.split("/").collect();

    for ( is_static, ( fn_name, fn_args, fn_return ), mut fn_body) in functions{
      let mut function_symbol = format!("{}.__{}__", prefix.join(""), fn_name);

      let mut j = 0;
      for ( _, arg_type ) in &fn_args{
        if j > 0 || is_static{
          function_symbol = format!("{}{}_", function_symbol, get_cs_type_from_rust_type(arg_type));
        }

        j += 1;
      }

      function_symbol = format!("{}_{}", function_symbol, get_cs_type_from_rust_type(&fn_return));
      all_funcs.push(( function_symbol.clone(), fn_args.len() + if fn_return == "" { 0 } else { 1 } ));

      write!(&file, "pub fn {}(values: Vec<*mut Value>)", function_symbol.replace(".", "")).unwrap();
      writeln!(&file, "-> Value {{").unwrap();

      let mut i = 0;
      if fn_return == ""{
        fn_body = format!("{}\n  Value::Null\n", fn_body);
        i = 1;
      } else{
        let last_line: Vec<_> = fn_body.split("\n").collect();
        dbg!(&fn_body);
        let mut j = 1;
        let last_line = loop {
          let line = last_line[last_line.len() - j];
          if line.trim() != ""{
            break line;
          }

          j += 1;
        };

        if last_line.contains("return"){
          // return value;
          let last_line = last_line.replacen("return ", "", 1).replace(";", "");
          
          let actual_last_line = format!("Value::from({})\n", last_line.trim());
          fn_body = format!("{} {}", &fn_body[0..fn_body.len() - last_line.len()], actual_last_line)
        } else{
          // value

          let actual_last_line = format!("Value::from({})\n", last_line.trim());
          fn_body = format!("{} {}", &fn_body[0..fn_body.len() - last_line.len()], actual_last_line);
        }
      }

      let arg_len = fn_args.len();
      let mut any = "".to_owned();

      for ( arg_name, arg_type ) in fn_args{
        match arg_type.as_str(){
          "Any" => {
            any = format!("  let {} = unsafe {{ values[{}].as_mut().unwrap() }};", arg_name, arg_len - i);
          },
          _ => {
            writeln!(&file, "  let {} = <{} as CsValuePtrExt>::try_from(values[{}]).unwrap();", arg_name, arg_type, arg_len - i).unwrap();
          }
        }

        i += 1;
      }

      writeln!(&file, "{}", any).unwrap();

      write!(&file, "{}", fn_body).unwrap();
      writeln!(&file, "}}").unwrap();
    }

    writeln!(&file, "").unwrap();
  }

  writeln!(&file, "pub fn all() -> HashMap<String, ( Box<dyn FnMut(Vec<*mut Value>) -> Value + 'static>, usize )>{{").unwrap();
  writeln!(&file, "  let mut map: HashMap<String, ( Box<dyn FnMut(Vec<*mut Value>) -> Value + 'static>, usize )> = HashMap::new();").unwrap();
  writeln!(&file, "").unwrap();

  for function in all_funcs{
    writeln!(&file, "  map.insert(\"{}\".to_owned(), ( Box::new({}), {} ));", function.0, function.0.replace(".", ""), function.1).unwrap();
  }
  writeln!(&file, "").unwrap();
  writeln!(&file, "  map").unwrap();
  writeln!(&file, "}}").unwrap();
}

fn scan_dir( path: impl AsRef<Path> ) -> Vec<PathBuf>{
  let dir = fs::read_dir(&path).unwrap();
  let mut files = vec![];
  
  for entry in dir{
    let entry = entry.unwrap();
    let meta = entry.metadata().unwrap();

    if meta.is_dir(){
      files.append(&mut scan_dir(entry.path()));
    } else{
      if entry.file_name().into_string().unwrap().ends_with(".rs"){
        files.push(entry.path());
      }
    }
  }

  files
}

fn parse_fn_header( header: String ) -> ( String, Vec<( String, String )>, String ){
  let mut split_on_open_header = header.split("(");
  let func_name = split_on_open_header.nth(0).unwrap().replacen("fn ", "", 1);
  let mut split_on_close_header = split_on_open_header.nth(0).unwrap().split(")");
  let func_args = split_on_close_header.nth(0).unwrap().split(",");
  let func_return = split_on_close_header.nth(0).unwrap().split("->").nth(1).unwrap_or("").split("{").nth(0).unwrap();

  (
    func_name,
    func_args.map(|x| {
      let mut x = x.split(":");
      ( x.nth(0).unwrap().trim().to_owned(), x.nth(0).unwrap().trim().to_owned() )
    }).collect(),
    func_return.trim().to_owned()
  )
}

fn parse_file( path: impl AsRef<Path> ) -> Vec<(bool, ( String, Vec<( String, String )>, String ), String)>{
  let dat = fs::read_to_string(path).unwrap();
  let mut index = 0;
  let mut depth = 0;
  let mut is_new_line = true;
  let mut is_in_string = false;
  let mut is_in_fn_header = false;
  let mut is_in_fn_body = false;
  let mut is_next_fn_static = false;

  let mut last_line = "".to_owned();

  let mut fn_header = "".to_owned();
  let mut fn_body = "".to_owned();
  let mut functions = vec![];

  loop{
    if index >= dat.len(){ break; }
    let current_char = &dat[index..index + 1];

    if depth == 0 && is_new_line{
      let func_header = &dat[index..index + 3];
      if func_header == "fn "{
        is_in_fn_header = true;
        fn_header = String::new()
      } else{
        let func_header = &dat[index..index + 7];
        if func_header == "pub fn "{
          panic!("Functions should not be public.")
        }
      }
    }
    
    if current_char == "}"{
      depth -= 1;

      if depth == 0 && is_in_fn_body{
        is_in_fn_body = false;

        if fn_body.starts_with("{"){
          fn_body = fn_body[1..].to_owned();
        }

        functions.push(( is_next_fn_static, parse_fn_header(fn_header.clone()), format!("\n{}", fn_body.clone()) ));
        
        is_next_fn_static = false;
        fn_body = String::new();
      }
    } else if current_char == "{"{
      depth += 1;
    }

    if current_char == "\""{
      let prev_char = &dat[index - 1..index];
      if prev_char != "\\"{
        is_in_string = !is_in_string;
      }
    }

    last_line = format!("{}{}", last_line, current_char);

    if last_line == "#[static_fn]"{
      is_next_fn_static = true;
    }

    if !is_in_string && (current_char == "\n" || current_char == ";") { 
      last_line = "".to_owned();
      is_new_line = true; 
    } else if !is_in_string && current_char == "{"{
      last_line = "".to_owned();
      is_new_line = true;
    } else{
      is_new_line = false;
    }

    if is_in_fn_header{
      if is_new_line{ 
        is_in_fn_header = false;
        is_in_fn_body = true;
      } else{
        fn_header = format!("{}{}", fn_header, current_char);
      }
    }

    if is_in_fn_body{
      fn_body = format!("{}{}", fn_body, current_char);
    }

    index += 1;
  }

  functions
}

fn get_cs_type_from_rust_type( rust: &str ) -> String{
  if rust.starts_with("Vec<"){
    let internal_type = &rust[4..rust.len() - 1];
    let internal_cs_type = get_cs_type_from_rust_type(internal_type);

    return format!("{}Array", internal_cs_type);
  }

  match rust{
    "f32" => { "SystemSingle" },
    "f64" => { "SystemDouble" },

    "i16" => { "SystemInt16" },
    "i32" => { "SystemInt32" },
    "i64" => { "SystemInt64" },

    "u16" => { "SystemUInt16" },
    "u32" => { "SystemUInt32" },
    "u64" => { "SystemUInt64" },

    "bool" => { "SystemBoolean" },

    "String" => { "SystemString" },

    "Any" => { "SystemObject" },
    "" => { "SystemVoid" }

    _ => { panic!("Unknown arg type.") }
  }.to_owned()
}