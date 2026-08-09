use std::{ collections::HashMap, sync::mpsc::{ Sender, channel }, thread };

use tauri::{Builder, DragDropEvent, Emitter, Manager, State, Window, WindowEvent};
use udon::UdonProgram;
use udon_vm::UdonVM;

#[derive(serde::Deserialize)]
enum UdonVMCommand{
  GoTo(String),
  Program(UdonProgram),
  Step
}

#[tauri::command]
fn goto( func: String, vm: State<Sender<UdonVMCommand>> ){
  vm.send(UdonVMCommand::GoTo(func)).unwrap();
}

#[tauri::command]
fn get_extern_arg_length( extern_name: String, call_map: State<HashMap<String, usize>> ) -> usize{
  dbg!(&extern_name);
  *call_map.get(&extern_name).unwrap()
}

#[tauri::command]
fn compile( window: Window, vm: State<Sender<UdonVMCommand>> ){
  let program = udon_compiler::compile("../../../test.cpp");

  window.emit("program-compiled", ( UdonVM::process_byte_code(program.byte_code.clone()), program.heap.get_values() )).unwrap();  
  vm.send(UdonVMCommand::Program(program)).unwrap();
}

#[tauri::command]
fn step( vm: State<Sender<UdonVMCommand>> ){
  vm.send(UdonVMCommand::Step).unwrap();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(){
  Builder::default()
    .plugin(tauri_plugin_opener::init())
    .invoke_handler(tauri::generate_handler![compile, step, get_extern_arg_length, goto])
    .on_window_event(|window, ev| {
      match ev{ 
        WindowEvent::DragDrop(ev) => {
          match ev{
            DragDropEvent::Drop { paths, position: _ } => {
              let path = paths.first().unwrap();
              let program = uasm::read_uasm_from_path(path);

              window.emit("program-compiled", ( UdonVM::process_byte_code(program.byte_code.clone()), program.heap.get_values() )).unwrap();  
              let vm: State<'_, Sender<UdonVMCommand>> = window.state();
              
              vm.send(UdonVMCommand::Program(program)).unwrap();
            },
            _ => {}
          }
        }
        _ => {}
      }
    })
    .setup(| app | {
      let ( vm_sender, vm_recv ) = channel();

      let call_lookup_map = udon_symbols::all();
      let call_lookup_map = call_lookup_map.iter().map(|x| ( x.0.clone(), x.1.1 )).collect::<HashMap<_, _>>();
      app.manage(call_lookup_map);

      let handle = app.handle().clone();
      thread::spawn(move || {
        let UdonVMCommand::Program(program) = vm_recv.recv().unwrap() else { panic!("AAAAAAAAAAAAA") }; 
        let mut vm = UdonVM::load_program(&program);
        // vm.debug();

        let mut result = 0;
        let mut wait_for_new_vm = false;

        loop {
          let dat = vm_recv.recv().unwrap();
          match dat{
            UdonVMCommand::GoTo(func) => {
              vm.goto(func);
              handle.emit("program-counter-update", vm.program_counter).unwrap();
            },
            UdonVMCommand::Program(program) => {
              vm = UdonVM::load_program(&program);
              // vm.debug();
              wait_for_new_vm = false;
            },
            UdonVMCommand::Step => {
              if wait_for_new_vm{ continue; }

              if vm.step(&mut result){ 
                wait_for_new_vm = true;
              }

              let stack = vm.get_stack();

              handle.emit("heap-update", vm.get_heap()).unwrap();
              handle.emit("stack-update", stack).unwrap();

              handle.emit("program-counter-update", vm.program_counter).unwrap();
            }
          }
        }
      });

      app.manage(vm_sender);

      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
