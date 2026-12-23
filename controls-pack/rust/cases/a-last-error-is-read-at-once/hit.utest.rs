//! fails: another call replaced it
use std::{fs, io::{Error, ErrorKind}};
// A foreign function that fails with "not found", and an argument whose destructor makes another call that fails.
fn foreign(_: &Noisy) -> i32 { assert!(fs::File::open("no/such/file").is_err()); -1 }
struct Noisy;
impl Drop for Noisy { fn drop(&mut self) { assert!(fs::read_dir(std::env::current_exe().unwrap()).is_err()); } }
#[test]
fn the_error_is_the_one_of_the_call() {
    let answer = foreign(&Noisy);
    let error = (answer == -1).then(Error::last_os_error);
    assert_eq!(error.unwrap().kind(), ErrorKind::NotFound, "another call replaced it");
}
