use std::collections::HashMap;
pub use cs_values::Value;
pub use cs_values_ext::CsValueExt;

mod cs_values;
mod cs_values_ext;

pub fn SystemUInt32__op_Addition__SystemUInt32_SystemUInt32__SystemUInt32(values: Vec<Value>)-> Value {
  let val2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 + val2)
}
pub fn SystemUInt32__op_LessThan__SystemUInt32_SystemUInt32__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.lt(&op2))
}
pub fn SystemUInt32__op_Equality__SystemUInt32_SystemUInt32__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.eq(&op2))
}
pub fn SystemUInt32__op_Subtraction__SystemUInt32_SystemUInt32__SystemUInt32(values: Vec<Value>)-> Value {
  let val2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 - val2)
}
pub fn SystemUInt32__op_Multiplication__SystemUInt32_SystemUInt32__SystemUInt32(values: Vec<Value>)-> Value {
  let val2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 * val2)
}
pub fn SystemUInt32__op_Division__SystemUInt32_SystemUInt32__SystemUInt32(values: Vec<Value>)-> Value {
  let val2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 / val2)
}
pub fn SystemUInt32__op_Remainder__SystemUInt32_SystemUInt32__SystemUInt32(values: Vec<Value>)-> Value {
  let val2 = <u32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <u32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 % val2)
}

pub fn SystemSingle__op_Addition__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 + val2)
}
pub fn SystemSingle__op_Subtraction__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 - val2)
}
pub fn SystemSingle__op_LessThan__SystemSingle_SystemSingle__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.lt(&op2))
}
pub fn SystemSingle__op_Multiplication__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 * val2)
}
pub fn SystemSingle__op_Equality__SystemSingle_SystemSingle__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.eq(&op2))
}
pub fn SystemSingle__op_Division__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 / val2)
}
pub fn SystemSingle__op_Remainder__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val2 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 % val2)
}

pub fn SystemInt32__op_Addition__SystemInt32_SystemInt32__SystemInt32(values: Vec<Value>)-> Value {
  let val2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 + val2)
}
pub fn SystemInt32__op_LessThan__SystemInt32_SystemInt32__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.lt(&op2))
}
pub fn SystemInt32__op_Equality__SystemInt32_SystemInt32__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.eq(&op2))
}
pub fn SystemInt32__op_Subtraction__SystemInt32_SystemInt32__SystemInt32(values: Vec<Value>)-> Value {
  let val2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 - val2)
}
pub fn SystemInt32__op_Multiplication__SystemInt32_SystemInt32__SystemInt32(values: Vec<Value>)-> Value {
  let val2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 * val2)
}
pub fn SystemInt32__op_Division__SystemInt32_SystemInt32__SystemInt32(values: Vec<Value>)-> Value {
  let val2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 / val2)
}
pub fn SystemInt32__op_Remainder__SystemInt32_SystemInt32__SystemInt32(values: Vec<Value>)-> Value {
  let val2 = <i32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <i32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 % val2)
}

pub fn SystemDouble__op_Addition__SystemDouble_SystemDouble__SystemDouble(values: Vec<Value>)-> Value {
  let val2 = <f64 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <f64 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1 + val2)
}
pub fn SystemDouble__op_LessThan__SystemDouble_SystemDouble__SystemBoolean(values: Vec<Value>)-> Value {
  let op2 = <f64 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let op1 = <f64 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(op1.lt(&op2))
}

pub fn SystemString__op_Addition__SystemString_SystemString__SystemString(values: Vec<Value>)-> Value {
  let val2 = <String as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val1 = <String as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(format!("{}{}", val1, val2))
}

pub fn UnityEngineMathf__Abs__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.abs())
}
pub fn UnityEngineMathf__Approximately__SystemSingle_SystemSingle__SystemBoolean(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val2 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);


  Value::from((val1 - val2).abs() < f32::EPSILON)
}
pub fn UnityEngineMathf__Acos__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.acos())
}
pub fn UnityEngineMathf__Cos__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.cos())
}
pub fn UnityEngineMathf__Asin__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.asin())
}
pub fn UnityEngineMathf__Sin__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.sin())
}
pub fn UnityEngineMathf__Atan__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.atan())
}
pub fn UnityEngineMathf__Tan__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.tan())
}
pub fn UnityEngineMathf__Ceil__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.ceil())
}
pub fn UnityEngineMathf__CeilToInt__SystemSingle__SystemInt32(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.ceil() as i32)
}
pub fn UnityEngineMathf__Floor__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.floor())
}
pub fn UnityEngineMathf__FloorToInt__SystemSingle__SystemInt32(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.floor() as i32)
}
pub fn UnityEngineMathf__Clamp__SystemSingle_SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let floor = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  let ceil = <f32 as CsValueExt>::try_from(values[3].clone()).unwrap();
  drop(values);

 Value::from(val1.clamp(floor, ceil))
}
pub fn UnityEngineMathf__Clamp01__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.clamp(0.0, 1.0))
}
pub fn UnityEngineMathf__Min__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val2 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1.min(val2))
}
pub fn UnityEngineMathf__Max__SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let val2 = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  drop(values);

 Value::from(val1.max(val2))
}
pub fn UnityEngineMathf__InverseLerp__SystemSingle_SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let a = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let b = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  let v = <f32 as CsValueExt>::try_from(values[3].clone()).unwrap();
  drop(values);

 Value::from(v - a / b - a)
}
pub fn UnityEngineMathf__Lerp__SystemSingle_SystemSingle_SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let a = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  let b = <f32 as CsValueExt>::try_from(values[2].clone()).unwrap();
  let t = <f32 as CsValueExt>::try_from(values[3].clone()).unwrap();
  drop(values);

 Value::from(a + ( b - a ) * t)
}
pub fn UnityEngineMathf__Sign__SystemSingle__SystemSingle(values: Vec<Value>)-> Value {
  let val1 = <f32 as CsValueExt>::try_from(values[1].clone()).unwrap();
  drop(values);

 Value::from(val1.signum())
}

pub fn UnityEngineDebug__Log__SystemObject__SystemVoid(values: Vec<Value>)-> Value {
  let obj = values[0].clone();
  drop(values);


  println!("{:?}", obj);

  Value::Null
}
pub fn UnityEngineDebug__LogError__SystemObject__SystemVoid(values: Vec<Value>)-> Value {
  let obj = values[0].clone();
  drop(values);


  panic!("{:?}", obj);

  Value::Null
}

pub fn all() -> HashMap<String, ( Box<dyn FnMut(Vec<Value>) -> Value + 'static>, usize )>{
  let mut map: HashMap<String, ( Box<dyn FnMut(Vec<Value>) -> Value + 'static>, usize )> = HashMap::new();

  map.insert("SystemUInt32.__op_Addition__SystemUInt32_SystemUInt32__SystemUInt32".to_owned(), ( Box::new(SystemUInt32__op_Addition__SystemUInt32_SystemUInt32__SystemUInt32), 3 ));
  map.insert("SystemUInt32.__op_LessThan__SystemUInt32_SystemUInt32__SystemBoolean".to_owned(), ( Box::new(SystemUInt32__op_LessThan__SystemUInt32_SystemUInt32__SystemBoolean), 3 ));
  map.insert("SystemUInt32.__op_Equality__SystemUInt32_SystemUInt32__SystemBoolean".to_owned(), ( Box::new(SystemUInt32__op_Equality__SystemUInt32_SystemUInt32__SystemBoolean), 3 ));
  map.insert("SystemUInt32.__op_Subtraction__SystemUInt32_SystemUInt32__SystemUInt32".to_owned(), ( Box::new(SystemUInt32__op_Subtraction__SystemUInt32_SystemUInt32__SystemUInt32), 3 ));
  map.insert("SystemUInt32.__op_Multiplication__SystemUInt32_SystemUInt32__SystemUInt32".to_owned(), ( Box::new(SystemUInt32__op_Multiplication__SystemUInt32_SystemUInt32__SystemUInt32), 3 ));
  map.insert("SystemUInt32.__op_Division__SystemUInt32_SystemUInt32__SystemUInt32".to_owned(), ( Box::new(SystemUInt32__op_Division__SystemUInt32_SystemUInt32__SystemUInt32), 3 ));
  map.insert("SystemUInt32.__op_Remainder__SystemUInt32_SystemUInt32__SystemUInt32".to_owned(), ( Box::new(SystemUInt32__op_Remainder__SystemUInt32_SystemUInt32__SystemUInt32), 3 ));
  map.insert("SystemSingle.__op_Addition__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(SystemSingle__op_Addition__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("SystemSingle.__op_Subtraction__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(SystemSingle__op_Subtraction__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("SystemSingle.__op_LessThan__SystemSingle_SystemSingle__SystemBoolean".to_owned(), ( Box::new(SystemSingle__op_LessThan__SystemSingle_SystemSingle__SystemBoolean), 3 ));
  map.insert("SystemSingle.__op_Multiplication__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(SystemSingle__op_Multiplication__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("SystemSingle.__op_Equality__SystemSingle_SystemSingle__SystemBoolean".to_owned(), ( Box::new(SystemSingle__op_Equality__SystemSingle_SystemSingle__SystemBoolean), 3 ));
  map.insert("SystemSingle.__op_Division__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(SystemSingle__op_Division__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("SystemSingle.__op_Remainder__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(SystemSingle__op_Remainder__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("SystemInt32.__op_Addition__SystemInt32_SystemInt32__SystemInt32".to_owned(), ( Box::new(SystemInt32__op_Addition__SystemInt32_SystemInt32__SystemInt32), 3 ));
  map.insert("SystemInt32.__op_LessThan__SystemInt32_SystemInt32__SystemBoolean".to_owned(), ( Box::new(SystemInt32__op_LessThan__SystemInt32_SystemInt32__SystemBoolean), 3 ));
  map.insert("SystemInt32.__op_Equality__SystemInt32_SystemInt32__SystemBoolean".to_owned(), ( Box::new(SystemInt32__op_Equality__SystemInt32_SystemInt32__SystemBoolean), 3 ));
  map.insert("SystemInt32.__op_Subtraction__SystemInt32_SystemInt32__SystemInt32".to_owned(), ( Box::new(SystemInt32__op_Subtraction__SystemInt32_SystemInt32__SystemInt32), 3 ));
  map.insert("SystemInt32.__op_Multiplication__SystemInt32_SystemInt32__SystemInt32".to_owned(), ( Box::new(SystemInt32__op_Multiplication__SystemInt32_SystemInt32__SystemInt32), 3 ));
  map.insert("SystemInt32.__op_Division__SystemInt32_SystemInt32__SystemInt32".to_owned(), ( Box::new(SystemInt32__op_Division__SystemInt32_SystemInt32__SystemInt32), 3 ));
  map.insert("SystemInt32.__op_Remainder__SystemInt32_SystemInt32__SystemInt32".to_owned(), ( Box::new(SystemInt32__op_Remainder__SystemInt32_SystemInt32__SystemInt32), 3 ));
  map.insert("SystemDouble.__op_Addition__SystemDouble_SystemDouble__SystemDouble".to_owned(), ( Box::new(SystemDouble__op_Addition__SystemDouble_SystemDouble__SystemDouble), 3 ));
  map.insert("SystemDouble.__op_LessThan__SystemDouble_SystemDouble__SystemBoolean".to_owned(), ( Box::new(SystemDouble__op_LessThan__SystemDouble_SystemDouble__SystemBoolean), 3 ));
  map.insert("SystemString.__op_Addition__SystemString_SystemString__SystemString".to_owned(), ( Box::new(SystemString__op_Addition__SystemString_SystemString__SystemString), 3 ));
  map.insert("UnityEngineMathf.__Abs__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Abs__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Approximately__SystemSingle_SystemSingle__SystemBoolean".to_owned(), ( Box::new(UnityEngineMathf__Approximately__SystemSingle_SystemSingle__SystemBoolean), 3 ));
  map.insert("UnityEngineMathf.__Acos__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Acos__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Cos__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Cos__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Asin__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Asin__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Sin__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Sin__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Atan__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Atan__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Tan__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Tan__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Ceil__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Ceil__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__CeilToInt__SystemSingle__SystemInt32".to_owned(), ( Box::new(UnityEngineMathf__CeilToInt__SystemSingle__SystemInt32), 2 ));
  map.insert("UnityEngineMathf.__Floor__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Floor__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__FloorToInt__SystemSingle__SystemInt32".to_owned(), ( Box::new(UnityEngineMathf__FloorToInt__SystemSingle__SystemInt32), 2 ));
  map.insert("UnityEngineMathf.__Clamp__SystemSingle_SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Clamp__SystemSingle_SystemSingle_SystemSingle__SystemSingle), 4 ));
  map.insert("UnityEngineMathf.__Clamp01__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Clamp01__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineMathf.__Min__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Min__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("UnityEngineMathf.__Max__SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Max__SystemSingle_SystemSingle__SystemSingle), 3 ));
  map.insert("UnityEngineMathf.__InverseLerp__SystemSingle_SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__InverseLerp__SystemSingle_SystemSingle_SystemSingle__SystemSingle), 4 ));
  map.insert("UnityEngineMathf.__Lerp__SystemSingle_SystemSingle_SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Lerp__SystemSingle_SystemSingle_SystemSingle__SystemSingle), 4 ));
  map.insert("UnityEngineMathf.__Sign__SystemSingle__SystemSingle".to_owned(), ( Box::new(UnityEngineMathf__Sign__SystemSingle__SystemSingle), 2 ));
  map.insert("UnityEngineDebug.__Log__SystemObject__SystemVoid".to_owned(), ( Box::new(UnityEngineDebug__Log__SystemObject__SystemVoid), 1 ));
  map.insert("UnityEngineDebug.__LogError__SystemObject__SystemVoid".to_owned(), ( Box::new(UnityEngineDebug__LogError__SystemObject__SystemVoid), 1 ));

  map
}
