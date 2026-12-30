mod common;
use common::{CLIENT, TestVolumeServer};
use reqwest::StatusCode;

#[tokio::test]
async fn get_non_exist_key() {
    let vs = TestVolumeServer::new().await;
    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn get_exist_key() {
    let vs = TestVolumeServer::new().await;
    let body = "value";
    let _ = CLIENT
        .put(format!("{}/key", vs.address))
        .body(body)
        .send()
        .await
        .unwrap();

    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.text().await.unwrap(), body);
}

#[tokio::test]
async fn put_non_exist_key() {
    let vs = TestVolumeServer::new().await;
    let body = "value";
    let res = CLIENT
        .put(format!("{}/key", vs.address))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.text().await.unwrap(), body);
}

#[tokio::test]
async fn put_exist_key() {
    let vs = TestVolumeServer::new().await;
    let body = "value";
    let res = CLIENT
        .put(format!("{}/key", vs.address))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.text().await.unwrap(), body);
    let body = "value2";
    let res = CLIENT
        .put(format!("{}/key", vs.address))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.text().await.unwrap(), body);
}

#[tokio::test]
async fn delete_non_exist_key() {
    let vs = TestVolumeServer::new().await;
    let res = CLIENT
        .delete(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_exist_key() {
    let vs = TestVolumeServer::new().await;
    let body = "value";
    let res = CLIENT
        .put(format!("{}/key", vs.address))
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.text().await.unwrap(), body);
    let res = CLIENT
        .delete(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let res = CLIENT
        .get(format!("{}/key", vs.address))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
