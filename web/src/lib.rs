//! The page model for a web app. The module imports nothing, so it cannot reach the
//! page, a network, a clock or files: bytes go in, JSON comes out. A host creates a new
//! instance if a call ends with a trap.
use goreemark::page;
use std::cell::RefCell;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}
/// Room for `length` bytes of input. The host writes them there before the next call.
#[no_mangle]
pub extern "C" fn room(length: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}
/// Where the last answer begins. It stays there until the next call.
#[no_mangle]
pub extern "C" fn answer() -> *const u8 {
    OUTPUT.with_borrow(|output| output.as_ptr())
}
fn give(text: String) -> usize {
    OUTPUT.with_borrow_mut(|output| {
        *output = text.into_bytes();
        output.len()
    })
}
/// Reads the input as a document. `extended`: Markdown with tables and tick boxes.
#[no_mangle]
pub extern "C" fn read(extended: u32) -> usize {
    give(INPUT.with_borrow(|input| page::answer(input, extended != 0)))
}
/// The input is the document, and from `split` on the entries as JSON.
#[no_mangle]
pub extern "C" fn form(split: usize, number: usize) -> usize {
    give(INPUT.with_borrow(|input| {
        let (source, entries) = input.split_at(split.min(input.len()));
        page::form(source, number, entries)
    }))
}
