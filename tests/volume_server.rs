mod common;
use reqwest::StatusCode;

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

#[tokio::test]
async fn get_exist_key() {
    let volume_server = common::VolumeServer::new().await;
    let body = "value";
    let _ = volume_server
        .client
        .put(format!("{}/key", volume_server.url))
        .body(body)
        .send()
        .await
        .unwrap();

    let response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), body);
}

#[tokio::test]
async fn put_non_exist_key() {
    let volume_server = common::VolumeServer::new().await;
    let body = "value";
    let put_response = volume_server
        .client
        .put(format!("{}/key", volume_server.url))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(put_response.status(), StatusCode::CREATED);
    let get_response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
    assert_eq!(get_response.text().await.unwrap(), body);
}

#[tokio::test]
async fn put_exist_key() {
    let volume_server = common::VolumeServer::new().await;
    let body = "value";
    let put_response = volume_server
        .client
        .put(format!("{}/key", volume_server.url))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(put_response.status(), StatusCode::CREATED);
    let get_response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
    assert_eq!(get_response.text().await.unwrap(), body);
    let body = "value2";
    let put_response = volume_server
        .client
        .put(format!("{}/key", volume_server.url))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(put_response.status(), StatusCode::NO_CONTENT);
    let get_response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
    assert_eq!(get_response.text().await.unwrap(), body);
}

#[tokio::test]
async fn delete_non_exist_key() {
    let volume_server = common::VolumeServer::new().await;
    let response = volume_server
        .client
        .delete(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_exist_key() {
    let volume_server = common::VolumeServer::new().await;
    let body = "value";
    let put_response = volume_server
        .client
        .put(format!("{}/key", volume_server.url))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(put_response.status(), StatusCode::CREATED);
    let get_response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
    assert_eq!(get_response.text().await.unwrap(), body);
    let response = volume_server
        .client
        .delete(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let get_response = volume_server
        .client
        .get(format!("{}/key", volume_server.url))
        .send()
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::NOT_FOUND);
}
