//! Contract tests for the AWS adapter against a local Floci instance.
//!
//! These tests are ignored by default because they require Docker. They never run the binary,
//! open a browser, contact AWS, or write `~/.aws/credentials`.

use aws_config::BehaviorVersion;
use aws_sdk_ssooidc::config::Region;
use aws_sso_rs::aws::{
    get_device_authorization_credentials, register_device_credentials, ssoidc_client,
};

const DEFAULT_FLOCI_ENDPOINT: &str = "http://localhost:4566";

#[tokio::test]
#[ignore = "requires Floci; see tests/floci/README.md"]
async fn starts_device_authorization_against_floci() {
    let endpoint =
        std::env::var("FLOCI_ENDPOINT").unwrap_or_else(|_| DEFAULT_FLOCI_ENDPOINT.to_owned());
    let config = aws_config::defaults(BehaviorVersion::latest())
        .region(Region::new("us-east-1"))
        .test_credentials()
        .endpoint_url(&endpoint)
        .load()
        .await;
    let client = ssoidc_client(&config, 1).await;

    let client_credentials = register_device_credentials(&client)
        .await
        .expect("Floci should register a public OIDC client");
    let authorization = get_device_authorization_credentials(
        &client,
        &client_credentials,
        &format!("{endpoint}/start"),
    )
    .await
    .expect("Floci should start device authorization");

    println!(
        "registered OIDC client: client_id={}, client_secret=[REDACTED; {} bytes]",
        client_credentials.client_id,
        client_credentials.client_secret.len()
    );
    println!(
        "device authorization: user_code=[REDACTED; {} chars], \
         device_code=[REDACTED; {} chars], verification_url=[REDACTED], \
         interval={}s, expires_in={}s",
        authorization.user_code.chars().count(),
        authorization.device_code.chars().count(),
        authorization.interval,
        authorization.expires_in
    );

    assert!(!authorization.user_code.is_empty());
    assert!(!authorization.device_code.is_empty());
    assert!(!authorization.verification_url.is_empty());
    assert!(authorization.interval > 0);
    assert!(authorization.expires_in > authorization.interval);
}
