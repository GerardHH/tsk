//! The intermediate task type, aptly named `tsk`, that other task provider will need to transform into.

/// The task type used throughout `tsk`.
#[derive(Debug, Default, PartialEq)]
pub struct Tsk {
    /// The name of the task
    pub name: String,
    /// The program that will be executed
    pub program: String,
    /// The arguments of `program`
    pub args: Vec<String>,
}
