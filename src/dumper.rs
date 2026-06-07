use crate::parser::Json;

pub fn compact(json: &Json) -> Result<String, String> {
    match json {
        Json::Null => Ok(String::from("null")),
        Json::Boolean(x) => {
            if *x {
                Ok(String::from("true"))
            } else {
                Ok(String::from("false"))
            }
        }
        Json::String(jstr) => Ok(jstr.to_jstring()),
        Json::Number(number) => {
            let mut number_str = String::new();
            number_str.push_str(&number.integer);
            if let Some(ref fraction) = number.fraction {
                number_str.push('.');
                number_str.push_str(fraction);
            }
            if let Some(ref exponent) = number.exponent {
                number_str.push('E');
                number_str.push_str(exponent);
            }
            Ok(number_str)
        }
        Json::Array(array) => {
            let elements = &array.elements;
            if elements.is_empty() {
                return Ok(String::from("[]"));
            }
            let mut array_str = String::from("[");
            array_str.push_str(&compact(&elements[0])?);
            for element in &elements[1..] {
                array_str.push(',');
                array_str.push_str(&compact(element)?);
            }
            array_str.push(']');
            Ok(array_str)
        }
        Json::Object(object) => {
            let members = &object.members;
            if members.is_empty() {
                return Ok(String::from("{}"));
            }
            let mut object_str = String::from("{");
            let first_member = &members[0];
            let key = first_member.key.to_jstring();
            let value = compact(&first_member.value)?;
            object_str.push_str(&format!("{}:{}", key, value));
            for member in &members[1..] {
                object_str.push(',');
                let key = member.key.to_jstring();
                let value = compact(&member.value)?;
                object_str.push_str(&format!("{}:{}", key, value));
            }
            object_str.push('}');
            Ok(object_str)
        }
    }
}
