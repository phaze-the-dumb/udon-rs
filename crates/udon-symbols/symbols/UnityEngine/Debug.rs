#[static_fn]
fn Log( obj: Any ){
  println!("{:?}", obj);
}

#[static_fn]
fn LogError( obj: Any ){
  panic!("{:?}", obj);
}