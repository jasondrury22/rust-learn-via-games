//! Player input state.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub fire: bool,
}
