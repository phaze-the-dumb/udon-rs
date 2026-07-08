use bytes::{Buf, Bytes};

pub trait OdinStrExt{
  fn get_odin_str( &mut self ) -> String;
}

impl OdinStrExt for Bytes{
  fn get_odin_str( &mut self ) -> String {
    let char_size = self.get_u8();
    let length = self.get_i32_le();

    let mut b = vec![0u8; length as usize * 2];
    self.copy_to_slice(&mut b);

    match char_size{
      0 => {
        let mut actual_string = vec![];

        for i in 0..b.len(){
          if i % 2 == 0{
            actual_string.push(b[i]);
          }
        } // WHY IS IT ENCODED LIKE THIS????

        let string = str::from_utf8(&actual_string).unwrap();
        string.to_owned()
      },
      _ => {
        let mut actual_string = vec![];

        for i in 0..b.len(){
          if i % 2 == 0{
            actual_string.push(u16::from_le_bytes([ b[i], b[i + 1] ]));
          }
        }

        String::from_utf16(&actual_string).unwrap()
      }
    }
  }
}