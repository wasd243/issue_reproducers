#![warn(clippy::redundant_clone)]
use proc_macro2::TokenStream;
use quote::quote;

fn issue10893() {
    let params = String::from("");
    #[expect(clippy::redundant_clone)]
    {
        let params = params.clone();
    }

    #[expect(clippy::redundant_clone)]
    {
        let params = params.clone();
    }

    #[expect(clippy::redundant_clone)]
    {
        let params = params.clone();
    }
}
