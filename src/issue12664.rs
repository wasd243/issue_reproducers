use std::future::Future;

trait Request {
    fn get_body(self) -> impl Future<Output = Vec<u8>> + Send;
}

struct MyRequest {
    body: Vec<u8>,
}

impl Request for MyRequest {
    #[expect(clippy::manual_async_fn)]
    fn get_body(self) -> impl Future<Output = Vec<u8>> + Send {
        async { self.body }
    }

    // Clippy's suggestion, which does not compile.
    /*
    async fn get_body(self) -> Vec<u8> {
        self.body
    }
    */
}
