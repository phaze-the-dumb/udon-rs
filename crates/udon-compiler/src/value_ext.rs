use anyhow::bail;
use inkwell::values::BasicValueEnum;
use udon_symbols::Value;


pub trait LLVMValueExt {
  type Error;

  fn try_into_value( &self ) -> Result<Value, Self::Error>;
}

impl LLVMValueExt for BasicValueEnum<'_>{
  type Error = anyhow::Error;

  fn try_into_value( &self ) -> Result<Value, Self::Error> {
    Ok(match self{
      BasicValueEnum::ArrayValue(val) => { 
        if val.is_const_string(){
          let string = val.as_const_string().unwrap();

          if let Ok(string) = str::from_utf8(string){
            Value::String(string.to_owned())
          } else{
            Value::Null
          }
        } else{
          Value::Null
        }
      },
      BasicValueEnum::IntValue(val) => {
        if val.is_null(){ return Ok(Value::Null) }
        if !val.is_const(){ bail!("Not a constant") }

        let type_ = val.get_type();
        let signed = val.get_sign_extended_constant();

        match signed{
          Some(signed) => {
            match type_.get_bit_width(){
              16 => Value::Short(signed as i16),
              32 => Value::Int(signed as i32),
              64 => Value::Long(signed as i64),
              _ => { panic!("WHAT IS THAT INT SIZE???") }
            }
          },
          None => {
            let unsigned = val.get_zero_extended_constant().unwrap();

            match type_.get_bit_width(){
              8 => Value::Byte(unsigned as u8),
              16 => Value::UShort(unsigned as u16),
              32 => Value::UInt(unsigned as u32),
              64 => Value::ULong(unsigned as u64),
              _ => { panic!("WHAT IS THAT INT SIZE???") }
            }
          }
        }
      },
      BasicValueEnum::FloatValue(val) => {
        if val.is_null(){ return Ok(Value::Null) }
        if !val.is_const(){ bail!("Not a constant") }

        let type_ = val.get_type();
        let ( f, _ ) = val.get_constant().unwrap();

        match type_.get_bit_width(){
          32 => Value::Float(f as f32),
          64 => Value::Double(f as f64),
          _ => { panic!("WHAT IS THAT float SIZE???") }
        }
      },
      BasicValueEnum::PointerValue(_) => Value::Null, // not really sure how to handle pointers
      _ => { panic!("Unknown value") }
    })
  }
}