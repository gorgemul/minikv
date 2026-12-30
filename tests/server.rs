mod common;
use axum_test::TestServer;
use common::TestVolumeServer;
use minikv::server::Server;

use crate::common::{
    assert_delete_fail, assert_delete_success, assert_get_fail, assert_get_success,
    assert_put_fail, assert_put_success,
};

#[tokio::test]
async fn get_non_exist_key() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    let res = server.get("/key").await;
    assert_get_fail(res);
}

#[tokio::test]
async fn get_exist_key() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    let body = "value";
    let res = server.put("/key").text(body).await;
    assert_put_success(res);
    let res = server.get("/key").await;
    assert_get_success(res, body);
}

#[tokio::test]
async fn delete_key() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    let body = "value";
    let res = server.put("/key").text(body).await;
    assert_put_success(res);
    let res = server.get("/key").await;
    assert_get_success(res, body);
    let res = server.delete("/key").await;
    assert_delete_success(res);
    let res = server.get("/key").await;
    assert_get_fail(res);
}

#[tokio::test]
async fn get_exist_key_when_some_volume_server_die() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    let body = "value";
    let res = server.put("/key").text(body).await;
    assert_put_success(res);
    vs1.container.stop().await.unwrap();
    let res = server.get("/key").await;
    assert_get_success(res, body);
}

#[tokio::test]
async fn get_exist_key_when_all_volume_server_die() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    let body = "value";
    let res = server.put("/key").text(body).await;
    assert_put_success(res);
    vs1.container.stop().await.unwrap();
    vs2.container.stop().await.unwrap();
    let res = server.get("/key").await;
    assert_get_fail(res);
}

#[tokio::test]
async fn put_key_when_some_volume_server_die() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    vs1.container.stop().await.unwrap();
    let body = "value";
    let res = server.put("/key").text(body).await;
    assert_put_fail(res);
}

#[tokio::test]
async fn put_key_when_all_volume_server_die() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    vs1.container.stop().await.unwrap();
    vs2.container.stop().await.unwrap();
    let body = "value";
    let res = server.put("/key").text(body).await;
    assert_put_fail(res);
}

#[tokio::test]
async fn delete_key_when_some_volume_server_die() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    vs1.container.stop().await.unwrap();
    let res = server.delete("/key").await;
    assert_delete_fail(res);
}

#[tokio::test]
async fn delete_key_when_all_volume_server_die() {
    let (vs1, vs2) = tokio::join!(TestVolumeServer::new(), TestVolumeServer::new());
    let volumes = vec![vs1.address, vs2.address];
    let server = TestServer::new(Server::router(2, volumes).unwrap());
    vs1.container.stop().await.unwrap();
    vs2.container.stop().await.unwrap();
    let res = server.delete("/key").await;
    assert_delete_fail(res);
}
