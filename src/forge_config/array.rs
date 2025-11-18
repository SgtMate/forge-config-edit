use std::str::Lines;
use crate::forge_config::line_type::LineTypes;
use crate::forge_config::node::Node;
static DATATYPE_NAME_SEPARATOR: char = ':';
static NAME_VALUE_SEPARATOR: char = '<';
static VALUE_END_SEPARATOR: char = '>';
pub(crate) struct Array{
    name: String,
    datatype: String,
    comments: Vec<String>,
    values: Vec<String>,
}

impl Node for Array {
    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn comments(&self) -> &[String] {
        self.comments.as_slice()
    }

    fn export(&self, s: &mut String, indent: usize, skip_root: bool) {
        let indent_string = " ".repeat(indent);
        s.push_str(&indent_string);
        s.push_str(&format!("{}:{} {}", self.datatype, self.name, NAME_VALUE_SEPARATOR));
        s.push('\n');

        let internal_array_indent = " ".repeat(indent+1);
        for value in &self.values {
            s.push_str(&internal_array_indent);
            s.push_str(value);
            s.push('\n');
        }

        s.push_str(&indent_string);
        s.push(VALUE_END_SEPARATOR);
        s.push('\n');

    }
}

impl Array {
    pub fn new(headline: String, comments: Vec<String>, lines: &mut Lines) -> Array {

        let mut values = Vec::<String>::new();

        let mut array_has_ended_flag = false;
        while !array_has_ended_flag {
            let line = &lines.next();
            let line = match line {
                Some(line) => line,
                None => break
            };

            let line_type = LineTypes::from(line.trim());

            if line_type == LineTypes::ArrayEnd {
                array_has_ended_flag = true;
            }else {
                values.push(line.trim().to_string());
            }
        }

        let name_start = headline.chars().position(|c| c == DATATYPE_NAME_SEPARATOR).unwrap() + 1;
        let name_end = headline.chars().position(|c| c == NAME_VALUE_SEPARATOR).unwrap();
        let name = headline[name_start..name_end].to_string();

        let datatype = headline.chars().nth(0).unwrap().to_string();

        Array {
            name,
            comments,
            datatype,
            values,
        }
    }
}