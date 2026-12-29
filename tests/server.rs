mod common;

#[tokio::test]
async fn get_non_exist_key() {
    let volume_server = common::VolumeServer::new().await;
    let response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
