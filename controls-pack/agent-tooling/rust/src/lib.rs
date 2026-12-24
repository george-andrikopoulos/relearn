//! Types for a program that gives tools to a model: each module makes one error class not compile, or keeps it
//! behind one function. The `compile_fail` examples are the hit cases, the plain ones the clean cases.
pub mod answer;
pub mod args;
pub mod command;
pub mod folder;
pub mod history;
pub mod name;
