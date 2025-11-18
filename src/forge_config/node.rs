use std::fmt::{Debug, Display};

pub trait Node: Debug + Display {

  fn export(&self, s: &mut String, indent: usize, skip_root: bool);
}
