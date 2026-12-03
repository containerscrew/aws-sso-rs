// Cold path: the SDK error type is large but it is only built when a request fails.
#![allow(clippy::result_large_err)]

use crate::aws::AccountCredentials;
use aws_config::SdkConfig;
use aws_config::retry::{RetryConfig, RetryMode};
use aws_sdk_sso as sso;
use aws_sdk_sso::types::AccountInfo;

pub async fn sso_client(config: &SdkConfig, retries: u32) -> sso::Client {
    aws_sdk_sso::Client::from_conf(
        sso::config::Builder::from(config)
            .retry_config(
                RetryConfig::standard()
                    .with_max_attempts(retries)
                    .with_retry_mode(RetryMode::Standard),
            )
            .build(),
    )
}

pub async fn get_account_list(
    client: &sso::client::Client,
    token: &String,
) -> Result<Vec<AccountInfo>, sso::Error> {
    let accounts = client
        .list_accounts()
        .access_token(token)
        .into_paginator()
        .items()
        .send()
        .try_collect()
        .await?;

    Ok(accounts)
}

pub async fn get_account_credentials(
    client: &sso::client::Client,
    account_id: &String,
    token: &String,
    account_name: &str,
    role_suffix: Option<&str>,
) -> Result<Vec<AccountCredentials>, sso::Error> {
    let roles = client
        .list_account_roles()
        .account_id(account_id)
        .access_token(token)
        .into_paginator()
        .items()
        .send()
        .try_collect()
        .await?;

    let mut account_credentials: Vec<AccountCredentials> = vec![];

    for role in roles {
        if !matches_role_suffix(role.role_name.as_deref(), role_suffix) {
            continue;
        }
        let role_credentials = client
            .get_role_credentials()
            .role_name(role.role_name.clone().unwrap())
            .account_id(account_id)
            .access_token(token)
            .send()
            .await?;

        account_credentials.push(AccountCredentials {
            account_name: account_name.replace(" ", ""),
            role_name: role.role_name.clone().unwrap(),
            aws_access_key_id: role_credentials
                .role_credentials
                .clone()
                .unwrap()
                .access_key_id
                .unwrap(),
            aws_secret_access_key: role_credentials
                .role_credentials
                .clone()
                .unwrap()
                .secret_access_key
                .unwrap(),
            aws_session_token: role_credentials
                .role_credentials
                .clone()
                .unwrap()
                .session_token
                .unwrap(),
        })
    }

    Ok(account_credentials)
}

fn matches_role_suffix(role_name: Option<&str>, suffix: Option<&str>) -> bool {
    match suffix {
        Some(suffix) => role_name.is_some_and(|name| name.ends_with(suffix)),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::matches_role_suffix;

    #[test]
    fn suffix_filters_original_role_names_case_sensitively() {
        assert!(matches_role_suffix(Some("sysops-ro"), Some("-ro")));
        assert!(!matches_role_suffix(Some("sysops"), Some("-ro")));
        assert!(!matches_role_suffix(Some("sysops-RO"), Some("-ro")));
        assert!(!matches_role_suffix(None, Some("-ro")));
    }

    #[test]
    fn no_suffix_keeps_all_roles() {
        assert!(matches_role_suffix(Some("sysops"), None));
        assert!(matches_role_suffix(Some("sysops-ro"), None));
    }
}
