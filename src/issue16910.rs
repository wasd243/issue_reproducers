//! ```text, ignore
//! rustc 1.101.0-nightly (f9ceb4a4d 2026-10-31)
//! binary: rustc
//! commit-hash: f9ceb4a4d45a471eed7bd8c40dddb7c38e749e21
//! commit-date: 2026-10-31
//! host: x86_64-pc-windows-msvc
//! release: 1.101.0-nightly
//! LLVM version: 23.1.4
//! ```
//!
//! FIXED

#![warn(clippy::collapsible_match)]

fn issue16910(opt: Option<u8>) {
    match opt {
        None => {
            println!("place holder");
        }
        Some(some_opt) => {
            if some_opt == 0_u8 {
                let _ = 1_u8;
            } else {
                println!("place holder");
            }
        }
    };
}
