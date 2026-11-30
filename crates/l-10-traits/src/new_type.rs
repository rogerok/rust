use std::fmt;

pub struct TagLine(pub Vec<String>);

impl fmt::Display for TagLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return write!(f, "без тегов");
        }

        write!(f, "#{}", self.0.join("#"))
    }
}
