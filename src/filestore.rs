use std::net::IpAddr;
use std::time::{Duration, Instant};

use laravel::config::filesystems::S3Disk;
use laravel::http::UploadedFile;
use laravel::storage::{self, Disk};
use serde::Serialize;
use url::Url;

use crate::{adminauth, settings};

pub const DRIVER_LOCAL: &str = "local";
pub const DRIVER_S3: &str = "s3";
pub const DISK_PUBLIC: &str = "public";
pub const DISK_S3: &str = "s3";
pub const AVATAR_S3_PREF: &str = "s3:";

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct FilestoreError(pub String);

#[derive(Clone, Debug, Default)]
pub struct RawS3Input {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
    pub public_url: String,
    pub path_style: String,
    pub prefix: String,
}

#[derive(Clone, Debug)]
pub struct NormalizedS3 {
    pub s3_disk: S3Disk,
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub path_style: bool,
    pub public_url: String,
    pub prefix: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TestProbeResult {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub path_style: bool,
    pub sample_url: String,
    pub latency_ms: i64,
}

pub async fn active_driver() -> &'static str {
    let drv = settings::string("upload.driver", DRIVER_LOCAL).await;
    if drv.trim().eq_ignore_ascii_case(DRIVER_S3) {
        DRIVER_S3
    } else {
        DRIVER_LOCAL
    }
}

pub async fn read_s3_settings() -> RawS3Input {
    RawS3Input {
        endpoint: settings::string("upload.s3_endpoint", "").await,
        bucket: settings::string("upload.s3_bucket", "").await,
        region: settings::string("upload.s3_region", "auto").await,
        access_key: settings::string("upload.s3_access_key", "").await,
        secret_key: settings::string("upload.s3_secret_key", "").await,
        public_url: settings::string("upload.s3_public_url", "").await,
        path_style: settings::string("upload.s3_path_style", "auto").await,
        prefix: settings::string("upload.s3_prefix", "").await,
    }
}

pub fn normalize_s3(input: RawS3Input) -> Result<NormalizedS3, FilestoreError> {
    let mut endpoint = input.endpoint.trim().to_owned();
    let mut bucket = input.bucket.trim().to_owned();
    let region = input.region.trim().to_owned();
    let access_key = input.access_key.trim().to_owned();
    let secret_key = input.secret_key.trim().to_owned();
    let mut public_url = input.public_url.trim().trim_end_matches('/').to_owned();
    let path_style_mode = input.path_style.trim().to_ascii_lowercase();
    let prefix = input.prefix.trim().trim_matches('/').to_owned();

    let mut parsed_endpoint = if !endpoint.is_empty() {
        if !endpoint.contains("://") {
            let scheme = if is_local_host(&endpoint) {
                "http://"
            } else {
                "https://"
            };
            endpoint = format!("{scheme}{endpoint}");
        }
        let mut u = Url::parse(&endpoint)
            .map_err(|_| FilestoreError("S3 Endpoint 格式无效，请填写完整的 HTTP/HTTPS 地址。".to_owned()))?;
        if !matches!(u.scheme(), "http" | "https") || u.host_str().is_none() {
            return Err(FilestoreError(
                "S3 Endpoint 格式无效，请填写完整的 HTTP/HTTPS 地址。".to_owned(),
            ));
        }

        // Handle Cloudflare R2 / MinIO console URLs that include "/<bucket>" at the end of Endpoint...
        let clean_path = u.path().trim_matches('/').to_owned();
        if !clean_path.is_empty() && !clean_path.contains('/') {
            if bucket.is_empty() {
                bucket = clean_path;
                u.set_path("");
            } else if bucket.eq_ignore_ascii_case(&clean_path) {
                u.set_path("");
            }
        } else {
            let trimmed_path = u.path().trim_end_matches('/').to_owned();
            u.set_path(&trimmed_path);
        }
        u.set_query(None);
        u.set_fragment(None);
        Some(u)
    } else {
        None
    };

    if bucket.is_empty() {
        return Err(FilestoreError(
            "请填写 S3 / OSS 存储桶名称 (Bucket)，或在 Endpoint 中包含桶路径。".to_owned(),
        ));
    }

    if !public_url.is_empty() {
        if !public_url.contains("://") {
            let scheme = if is_local_host(&public_url) {
                "http://"
            } else {
                "https://"
            };
            public_url = format!("{scheme}{public_url}");
        }
        public_url = public_url.trim_end_matches('/').to_owned();
        let parsed_pub = Url::parse(&public_url).map_err(|_| {
            FilestoreError("公开访问域名 (Public URL) 格式无效，请填写合法的 HTTP/HTTPS 地址。".to_owned())
        })?;
        if !matches!(parsed_pub.scheme(), "http" | "https") || parsed_pub.host_str().is_none() {
            return Err(FilestoreError(
                "公开访问域名 (Public URL) 格式无效，请填写合法的 HTTP/HTTPS 地址。".to_owned(),
            ));
        }
    }

    let mut host_lower = parsed_endpoint
        .as_ref()
        .and_then(|u| u.host_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    let use_path_style = match path_style_mode.as_str() {
        "true" | "1" | "yes" | "path" => true,
        "false" | "0" | "no" | "virtual" => false,
        _ => infer_path_style(&host_lower, parsed_endpoint.as_ref(), &bucket),
    };

    // Strip accidental "<bucket>." prefix when Virtual-Hosted addressing is active...
    if !use_path_style
        && let Some(ref mut u) = parsed_endpoint
        && !bucket.is_empty()
        && let Some(host) = u.host_str().map(str::to_owned)
    {
        let bucket_prefix = format!("{}.", bucket.to_ascii_lowercase());
        if host.to_ascii_lowercase().starts_with(&bucket_prefix) {
            let stripped_host = &host[bucket_prefix.len()..];
            if !stripped_host.is_empty() && u.set_host(Some(stripped_host)).is_ok() {
                host_lower = stripped_host.to_ascii_lowercase();
            }
        }
    }

    let final_endpoint = parsed_endpoint
        .as_ref()
        .map(|u| u.as_str().trim_end_matches('/').to_owned())
        .unwrap_or_default();

    let resolved_region = resolve_region(&region, &host_lower);

    let mut s3_disk = S3Disk::new(&bucket, &resolved_region);
    if !final_endpoint.is_empty() {
        s3_disk = s3_disk.endpoint(&final_endpoint);
    }
    if use_path_style {
        s3_disk = s3_disk.path_style();
    }
    if !public_url.is_empty() {
        s3_disk = s3_disk.public_url(&public_url);
    }
    if !access_key.is_empty() || !secret_key.is_empty() {
        s3_disk = s3_disk.credentials(&access_key, &secret_key);
    }

    Ok(NormalizedS3 {
        s3_disk,
        endpoint: final_endpoint,
        bucket,
        region: resolved_region,
        path_style: use_path_style,
        public_url,
        prefix,
    })
}

fn is_local_host(raw: &str) -> bool {
    let authority = raw.split('/').next().unwrap_or(raw);
    let host = if let Some(stripped) = authority.strip_prefix('[') {
        stripped.split(']').next().unwrap_or(authority)
    } else if authority.matches(':').count() == 1 {
        authority.split(':').next().unwrap_or(authority)
    } else {
        authority
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

fn infer_path_style(host_lower: &str, endpoint: Option<&Url>, bucket: &str) -> bool {
    if bucket.contains(['.', '/', '_']) {
        return true;
    }
    let Some(u) = endpoint else {
        return false;
    };
    if host_lower.ends_with(".r2.cloudflarestorage.com") || host_lower.ends_with(".backblazeb2.com") {
        return true;
    }
    if host_lower.ends_with(".aliyuncs.com")
        || host_lower.ends_with(".myqcloud.com")
        || host_lower.ends_with(".myhuaweicloud.com")
        || host_lower.ends_with(".volces.com")
        || host_lower.ends_with(".digitaloceanspaces.com")
        || host_lower.ends_with(".amazonaws.com")
    {
        return false;
    }
    let clean_ip = host_lower.trim_matches(['[', ']']);
    clean_ip.parse::<IpAddr>().is_ok() || host_lower == "localhost" || u.port().is_some()
}

fn resolve_region(configured: &str, host_lower: &str) -> String {
    if !configured.is_empty() && !configured.eq_ignore_ascii_case("auto") {
        return configured.to_owned();
    }
    if host_lower.ends_with(".r2.cloudflarestorage.com") {
        return "auto".to_owned();
    }
    if let Some(sub) = host_lower.strip_suffix(".aliyuncs.com") {
        let region = sub.rsplit('.').next().unwrap_or(sub);
        if !region.is_empty() {
            return region.to_owned();
        }
    }
    if let Some(sub) = host_lower.strip_suffix(".myqcloud.com")
        && let Some(last) = sub.rsplit('.').next()
        && !last.is_empty()
        && last != "cos"
    {
        return last.to_owned();
    }
    if let Some(sub) = host_lower.strip_suffix(".myhuaweicloud.com")
        && let Some(last) = sub.rsplit('.').next()
        && !last.is_empty()
        && last != "obs"
    {
        return last.to_owned();
    }
    if let Some(sub) = host_lower.strip_suffix(".volces.com") {
        let sub = sub
            .strip_prefix("tos-s3-")
            .or_else(|| sub.strip_prefix("tos-"))
            .unwrap_or(sub);
        if !sub.is_empty() {
            return sub.to_owned();
        }
    }
    if configured.eq_ignore_ascii_case("auto") {
        return "auto".to_owned();
    }
    "us-east-1".to_owned()
}

pub fn build_s3_disk(raw: RawS3Input) -> Result<(Disk, NormalizedS3), FilestoreError> {
    let norm = normalize_s3(raw)?;
    let disk =
        storage::build(norm.s3_disk.clone()).map_err(|err| FilestoreError(format!("初始化 S3 存储驱动失败：{err}")))?;
    Ok((disk, norm))
}

pub async fn disk_for(disk_name: &str) -> Result<Disk, FilestoreError> {
    if disk_name == DISK_S3 {
        let (disk, _) = build_s3_disk(read_s3_settings().await)?;
        return Ok(disk);
    }
    let target = if disk_name.is_empty() { DISK_PUBLIC } else { disk_name };
    storage::disk(target).map_err(|err| FilestoreError(err.to_string()))
}

pub async fn store_upload(
    upload: &UploadedFile,
    directory: &str,
    fallback_ext: Option<&str>,
) -> Result<(String, String, String), FilestoreError> {
    let clean_dir = directory.trim_matches('/');

    if active_driver().await == DRIVER_S3 {
        let (s3_disk, norm) = build_s3_disk(read_s3_settings().await)?;
        let target_dir = if norm.prefix.is_empty() {
            clean_dir.to_owned()
        } else if clean_dir.is_empty() {
            norm.prefix.clone()
        } else {
            format!("{}/{clean_dir}", norm.prefix)
        };

        let stored_path = store_onto_disk(&s3_disk, upload, &target_dir, fallback_ext)
            .await
            .map_err(|err| FilestoreError(format!("OSS 上传失败: {err}")))?;

        let public_url = s3_disk.url(&stored_path).await.unwrap_or_default();
        return Ok((DISK_S3.to_owned(), stored_path, public_url));
    }

    let pub_disk = storage::disk(DISK_PUBLIC).map_err(|err| FilestoreError(err.to_string()))?;
    let stored_path = store_onto_disk(&pub_disk, upload, clean_dir, fallback_ext)
        .await
        .map_err(|err| FilestoreError(err.to_string()))?;
    let public_url = pub_disk.url(&stored_path).await.unwrap_or_default();
    Ok((DISK_PUBLIC.to_owned(), stored_path, public_url))
}

async fn store_onto_disk(
    disk: &Disk,
    upload: &UploadedFile,
    directory: &str,
    fallback_ext: Option<&str>,
) -> laravel::Result<String> {
    let ext = upload.extension().or(fallback_ext).filter(|e| !e.is_empty());

    let random_name = match ext {
        Some(e) => format!("{}.{e}", adminauth::random_hex(16)),
        None => adminauth::random_hex(16),
    };
    disk.put_file_as(directory, upload, &random_name).await
}

pub async fn resolve_url(disk_name: &str, stored_path: &str) -> String {
    if stored_path.is_empty() {
        return String::new();
    }
    if stored_path.starts_with("http://") || stored_path.starts_with("https://") {
        return stored_path.to_owned();
    }
    if disk_name == DISK_S3 {
        let raw = read_s3_settings().await;
        if let Ok(norm) = normalize_s3(raw.clone())
            && !norm.public_url.is_empty()
        {
            return format!("{}/{}", norm.public_url, stored_path.trim_start_matches('/'));
        }
        if let Ok((s3_disk, _)) = build_s3_disk(raw)
            && let Ok(u) = s3_disk.url(stored_path).await
        {
            return u;
        }
        return String::new();
    }

    let Ok(disk) = storage::disk(DISK_PUBLIC) else {
        return String::new();
    };
    disk.url(stored_path).await.unwrap_or_default()
}

pub async fn delete(disk_name: &str, stored_path: &str) -> Result<(), FilestoreError> {
    if stored_path.is_empty() {
        return Ok(());
    }
    let disk = disk_for(disk_name).await?;
    disk.delete(stored_path)
        .await
        .map_err(|err| FilestoreError(err.to_string()))
}

pub fn encode_avatar_ref(disk_name: &str, stored_path: &str) -> String {
    if disk_name == DISK_S3 {
        format!("{AVATAR_S3_PREF}{stored_path}")
    } else {
        stored_path.to_owned()
    }
}

pub fn decode_avatar_ref(avatar_ref: &str) -> (&'static str, &str) {
    if let Some(rest) = avatar_ref.strip_prefix(AVATAR_S3_PREF) {
        (DISK_S3, rest)
    } else {
        (DISK_PUBLIC, avatar_ref)
    }
}

pub async fn probe_connection(raw: RawS3Input) -> Result<TestProbeResult, FilestoreError> {
    if raw.access_key.trim().is_empty() || raw.secret_key.trim().is_empty() {
        return Err(FilestoreError(
            "请完整填写 Access Key ID 与 Secret Access Key。".to_owned(),
        ));
    }

    let (s3_disk, norm) = build_s3_disk(raw)?;
    let probe_name = format!("_healthcheck/oss-probe-{}.txt", adminauth::random_hex(6));
    let probe_key = if norm.prefix.is_empty() {
        probe_name
    } else {
        format!("{}/{probe_name}", norm.prefix)
    };

    let bucket = norm.bucket.clone();
    let start = Instant::now();

    let probe_fut = async {
        s3_disk
            .put(&probe_key, "laravel-rust-admin oss connectivity check")
            .await
            .map_err(|err| format!("连接或写入桶 [{bucket}] 失败：{err}"))?;
        let sample_url = s3_disk.url(&probe_key).await.unwrap_or_default();
        let _ = s3_disk.delete(&probe_key).await;
        Ok::<String, String>(sample_url)
    };

    let sample_url = tokio::time::timeout(Duration::from_secs(12), probe_fut)
        .await
        .map_err(|_| FilestoreError(format!("连接存储桶 [{bucket}] 超时（>12s）。")))?
        .map_err(FilestoreError)?;

    Ok(TestProbeResult {
        endpoint: norm.endpoint,
        bucket: norm.bucket,
        region: norm.region,
        path_style: norm.path_style,
        sample_url,
        latency_ms: start.elapsed().as_millis() as i64,
    })
}
