use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::filestore::{self, RawS3Input};
use app::models::{AdminAttachment, AdminSetting, AdminUser};
use app::seeders;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Request as AxumRequest, State};
use axum::http::{Method, Response as AxumResponse, StatusCode, header};
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use tokio::net::TcpListener;

#[derive(Clone, Default)]
struct MockS3State {
    objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    signed_headers: Arc<Mutex<Vec<String>>>,
}

async fn mock_s3_handler(State(state): State<MockS3State>, req: AxumRequest) -> AxumResponse<Body> {
    let method = req.method().clone();
    let key = req.uri().path().trim_start_matches('/').to_owned();
    let auth = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();

    state
        .signed_headers
        .lock()
        .expect("poisoned signed_headers mutex")
        .push(auth);

    match method {
        Method::PUT => {
            let body_bytes = to_bytes(req.into_body(), 16 * 1024 * 1024)
                .await
                .unwrap_or_default()
                .to_vec();
            state
                .objects
                .lock()
                .expect("poisoned objects mutex")
                .insert(key, body_bytes);

            AxumResponse::builder()
                .status(StatusCode::OK)
                .header(header::ETAG, "\"mock-etag-123\"")
                .body(Body::empty())
                .unwrap()
        }
        Method::DELETE => {
            state.objects.lock().expect("poisoned objects mutex").remove(&key);

            AxumResponse::builder()
                .status(StatusCode::NO_CONTENT)
                .body(Body::empty())
                .unwrap()
        }
        Method::HEAD => {
            let found_len = state
                .objects
                .lock()
                .expect("poisoned objects mutex")
                .get(&key)
                .map(Vec::len);

            if let Some(len) = found_len {
                AxumResponse::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_LENGTH, len.to_string())
                    .body(Body::empty())
                    .unwrap()
            } else {
                AxumResponse::builder()
                    .status(StatusCode::NOT_FOUND)
                    .body(Body::empty())
                    .unwrap()
            }
        }
        _ => AxumResponse::builder()
            .status(StatusCode::OK)
            .body(Body::empty())
            .unwrap(),
    }
}

#[test]
fn normalize_s3_across_cloudflare_r2_aliyun_tencent_and_minio() {
    // 1. Cloudflare R2 URL with "/wxwork" bucket appended in endpoint path
    let r2_norm = filestore::normalize_s3(RawS3Input {
        endpoint: "https://7e91733f4314c8b6de32fbe842030997.r2.cloudflarestorage.com/wxwork".to_owned(),
        public_url: "https://pub-402e3c1344b74ce595bc7ccd38dc1a1e.r2.dev/".to_owned(),
        path_style: "auto".to_owned(),
        ..Default::default()
    })
    .expect("expected R2 normalization to succeed");

    assert_eq!(
        r2_norm.endpoint,
        "https://7e91733f4314c8b6de32fbe842030997.r2.cloudflarestorage.com"
    );
    assert_eq!(r2_norm.bucket, "wxwork");
    assert_eq!(r2_norm.region, "auto");
    assert!(r2_norm.path_style);
    assert_eq!(
        r2_norm.public_url,
        "https://pub-402e3c1344b74ce595bc7ccd38dc1a1e.r2.dev"
    );

    // 2. Aliyun OSS with accidental "<bucket>." prefix in Endpoint host
    let ali_norm = filestore::normalize_s3(RawS3Input {
        endpoint: "https://acme-assets.oss-cn-hangzhou.aliyuncs.com".to_owned(),
        bucket: "acme-assets".to_owned(),
        path_style: "auto".to_owned(),
        ..Default::default()
    })
    .expect("expected Aliyun OSS normalization to succeed");

    assert_eq!(ali_norm.endpoint, "https://oss-cn-hangzhou.aliyuncs.com");
    assert_eq!(ali_norm.region, "oss-cn-hangzhou");
    assert!(!ali_norm.path_style);

    // 3. Tencent COS region extraction & Virtual-Hosted default
    let cos_norm = filestore::normalize_s3(RawS3Input {
        endpoint: "https://cos.ap-shanghai.myqcloud.com".to_owned(),
        bucket: "corp-1250000000".to_owned(),
        path_style: "auto".to_owned(),
        ..Default::default()
    })
    .expect("expected Tencent COS normalization to succeed");

    assert_eq!(cos_norm.region, "ap-shanghai");
    assert!(!cos_norm.path_style);

    // 4. Localhost MinIO bare host:port with "/assets" bucket suffix
    let minio_norm = filestore::normalize_s3(RawS3Input {
        endpoint: "127.0.0.1:9000/assets".to_owned(),
        path_style: "auto".to_owned(),
        ..Default::default()
    })
    .expect("expected MinIO normalization to succeed");

    assert_eq!(minio_norm.endpoint, "http://127.0.0.1:9000");
    assert_eq!(minio_norm.bucket, "assets");
    assert!(minio_norm.path_style);
}

#[laravel::test]
async fn all_upload_endpoints_route_to_s3_oss_once_configured(app: Application) -> laravel::Result<()> {
    let state = MockS3State::default();
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("failed to bind mock S3 listener");
    let addr = listener.local_addr().expect("missing local_addr");
    let mock_url = format!("http://{addr}");

    let router = Router::new().fallback(mock_s3_handler).with_state(state.clone());
    let server_handle = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });

    app.seed(seeders::admin).await;

    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    login_res.assert_redirect_to("/admin");

    // 1. Live S3 connectivity probe endpoint works with R2-style "/wxwork" URL
    let probe_res = app
        .post("/admin/settings/test-s3")
        .with_cookies_from(&login_res)
        .json(json!({
            "endpoint": format!("{mock_url}/wxwork"),
            "bucket": "",
            "region": "auto",
            "access_key": "R2_TEST_AK_123",
            "secret_key": "R2_TEST_SK_SECRET_456",
            "public_url": "https://pub-402e3c1344b74ce595bc7ccd38dc1a1e.r2.dev",
            "path_style": "auto",
        }))
        .await;
    probe_res
        .assert_ok()
        .assert_json_path("ok", true)
        .assert_json_path("result.bucket", "wxwork");

    // Healthcheck probe cleans up its temporary object immediately
    assert!(
        state.objects.lock().unwrap().is_empty(),
        "expected S3 connectivity probe to clean up temporary _healthcheck object"
    );

    // 2. Save S3 OSS configuration globally via /admin/settings
    app.put("/admin/settings")
        .with_cookies_from(&login_res)
        .from("/admin/settings")
        .json(json!({
            "values": {
                "upload.driver": "s3",
                "upload.s3_endpoint": format!("{mock_url}/wxwork"),
                "upload.s3_bucket": "",
                "upload.s3_region": "auto",
                "upload.s3_access_key": "R2_TEST_AK_123",
                "upload.s3_secret_key": "R2_TEST_SK_SECRET_456",
                "upload.s3_public_url": "https://pub-402e3c1344b74ce595bc7ccd38dc1a1e.r2.dev/",
                "upload.s3_path_style": "auto",
            }
        }))
        .await
        .assert_redirect_to("/admin/settings");

    // Secret key must be encrypted at rest in admin_settings
    let sk_row = AdminSetting::query()
        .filter(AdminSetting::key.eq("upload.s3_secret_key"))
        .first_or_fail()
        .await?;
    assert!(
        sk_row.value.as_deref().is_some_and(|v| v != "R2_TEST_SK_SECRET_456"),
        "expected upload.s3_secret_key to be AES-256 encrypted at rest"
    );

    // 3. Upload media attachment -> must go to S3 OSS and return r2.dev public URL
    app.post("/admin/media?picker=1")
        .with_cookies_from(&login_res)
        .form([("category", "banner")])
        .attach("file", Attachment::fake_image("cloud-banner.png", 200, 100))
        .await
        .assert_ok()
        .assert_json_path("disk", "s3");

    let att = AdminAttachment::query()
        .filter(AdminAttachment::original_name.eq("cloud-banner.png"))
        .first_or_fail()
        .await?;
    assert_eq!(att.disk, "s3");

    let resolved_media_url = filestore::resolve_url(&att.disk, &att.path).await;
    assert!(
        resolved_media_url.starts_with("https://pub-402e3c1344b74ce595bc7ccd38dc1a1e.r2.dev/uploads/banner/"),
        "expected r2.dev public URL for media upload, got: {resolved_media_url}"
    );

    // 4. Upload admin profile avatar -> must ALSO go to S3 OSS and resolve to r2.dev public URL
    app.post("/admin/profile/avatar")
        .with_cookies_from(&login_res)
        .from("/admin/profile")
        .attach("avatar", Attachment::fake_image("oss-avatar.png", 96, 96))
        .await
        .assert_redirect_to("/admin/profile");

    let admin_row = AdminUser::query()
        .filter(AdminUser::username.eq("admin"))
        .first_or_fail()
        .await?;
    assert!(
        admin_row
            .avatar
            .as_deref()
            .is_some_and(|v| v.starts_with("s3:admin-avatars/")),
        "expected admin avatar to be stored on s3, got: {:?}",
        admin_row.avatar
    );

    // Verify S3v4 Authorization signature & stored objects inside mock S3 bucket
    let object_count = state.objects.lock().unwrap().len();
    let first_auth = state
        .signed_headers
        .lock()
        .unwrap()
        .first()
        .cloned()
        .unwrap_or_default();

    assert_eq!(
        object_count, 2,
        "expected 2 stored S3 objects (1 media + 1 avatar), got {object_count}"
    );
    assert!(
        first_auth.starts_with("AWS4-HMAC-SHA256"),
        "expected AWS4-HMAC-SHA256 signature header, got: {first_auth}"
    );

    // 5. Deleting the media attachment deletes the object from S3 OSS as well
    app.delete(format!("/admin/media/{}", att.id))
        .with_cookies_from(&login_res)
        .from("/admin/media")
        .await
        .assert_redirect_to("/admin/media");

    let remaining_after_delete = state.objects.lock().unwrap().len();
    assert_eq!(
        remaining_after_delete, 1,
        "expected media object to be deleted from S3 bucket, remaining={remaining_after_delete}"
    );

    server_handle.abort();
    Ok(())
}
