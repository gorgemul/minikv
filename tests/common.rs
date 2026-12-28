use std::path::Path;
use testcontainers::{
    ContainerAsync, CopyTargetOptions, GenericImage, ImageExt,
    core::{IntoContainerPort, WaitFor},
    runners::AsyncRunner,
};

pub struct VolumeServer {
    pub container: ContainerAsync<GenericImage>,
    pub url: String,
    pub client: reqwest::Client,
}

impl VolumeServer {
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
            url: format!("http://localhost:{host_port}"),
            client: reqwest::Client::builder()
                .no_proxy()
                .build()
                .expect("http client"),
        }
    }
}
