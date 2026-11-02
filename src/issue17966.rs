//! rustc 1.101.0-nightly (f9ceb4a4d 2026-10-31)
//! binary: rustc
//! commit-hash: f9ceb4a4d45a471eed7bd8c40dddb7c38e749e21
//! commit-date: 2026-10-31
//! host: x86_64-pc-windows-msvc
//! release: 1.101.0-nightly
//! LLVM version: 23.1.4

#![warn(clippy::new_instead_of_clear)]

#[expect(clippy::new_instead_of_clear)]
fn issue17966() {
    let mut words: Vec<String> = Vec::new();
    let mut buffer = String::new();

    // in a block
    {
        words.push(buffer); // do something will move the value
        buffer = String::new();    // trigger new instead of clear
    }

    words.push(buffer);     // do something will move the value
}
