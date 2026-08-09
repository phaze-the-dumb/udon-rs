#[static_fn]
fn ctor( size: i32 ) -> Vec<u32>{ 
  vec![0u32; size as usize]
}

fn Set( array: Any, index: i32, value: u32 ){
  match array{
    Value::Array(arr) => {
      arr[index as usize].1 = Value::UInt(value);
    },
    _ => panic!("Value is not an array. {:?}", array)
  }
}

fn Get( array: Any, index: i32 ) -> u32{
  let val = match array{
    Value::Array(arr) => {
      arr[index as usize].1.clone()
    },
    _ => panic!("Value is not an array. {:?}", array)
  };

  val
}