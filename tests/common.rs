use axum_test::TestResponse;
use reqwest::StatusCode;
use std::path::Path;
use std::sync::LazyLock;
use testcontainers::{
    ContainerAsync, CopyTargetOptions, GenericImage, ImageExt,
    core::{IntoContainerPort, WaitFor},
    runners::AsyncRunner,
};

pub static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .no_proxy()
        .pool_max_idle_per_host(0)
        .build()
        .expect("client")
});

pub struct TestVolumeServer {
    pub container: ContainerAsync<GenericImage>,
    pub address: String,
}

impl TestVolumeServer {
    pub async fn new() -> Self {
        const PORT: u16 = 42001;
        let container = GenericImage::new("nginx", "alpine")
            .with_exposed_port(PORT.tcp())
            .with_wait_for(WaitFor::message_on_stdout(format!(
                "Start nginx volume server on port: {PORT}"
            )))
            .with_entrypoint("/bin/sh")
            .with_copy_to(
                CopyTargetOptions::new("/volume-server.sh").with_mode(0o755),
                Path::new("volume-server.sh"),
            )
            .with_cmd(["/volume-server.sh", "/tmp/volume"])
            .with_env_var("PORT", format!("{PORT}"))
            .start()
            .await
            .expect("failed to start nginx volume container");
        let host_port = container
            .get_host_port_ipv4(PORT)
            .await
            .expect("container host port");
        Self {
            container,
            address: format!("http://localhost:{host_port}"),
        }
    }
}

pub fn assert_get_success(res: TestResponse, expected_body: &str) {
    assert_eq!(res.status_code(), StatusCode::OK);
    assert_eq!(res.text(), expected_body);
}

pub fn assert_get_fail(res: TestResponse) {
    assert_ne!(res.status_code(), StatusCode::OK);
}

pub fn assert_put_success(res: TestResponse) {
    assert_eq!(res.status_code(), StatusCode::CREATED);
}

pub fn assert_put_fail(res: TestResponse) {
    assert_ne!(res.status_code(), StatusCode::CREATED);
}

pub fn assert_delete_success(res: TestResponse) {
    assert_eq!(res.status_code(), StatusCode::OK);
}

pub fn assert_delete_fail(res: TestResponse) {
    assert_ne!(res.status_code(), StatusCode::OK);
}
