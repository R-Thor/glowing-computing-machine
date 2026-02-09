pub trait FromModelResponseJson {
    fn first_text(&self) -> Option<&str>;
}
