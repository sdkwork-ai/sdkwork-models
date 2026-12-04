use sdkwork_web_core::{HttpMethod, HttpRoute, HttpRouteManifest};

use crate::paths::SDK_DOMAIN;

const HTTP_ROUTES: &[HttpRoute] = &[
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/model_vendors",
        SDK_DOMAIN,
        "modelVendors.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/models",
        SDK_DOMAIN,
        "models.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/model_access_channels",
        SDK_DOMAIN,
        "modelAccessChannels.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/model_access_channel_presets",
        SDK_DOMAIN,
        "modelAccessChannelPresets.list",
    ),
    HttpRoute::dual_token(
        HttpMethod::Put,
        "/app/v3/api/ai/model_access_channels/{channel_code}",
        SDK_DOMAIN,
        "modelAccessChannels.upsert",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/model_rankings",
        SDK_DOMAIN,
        "modelRankings.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/voices",
        SDK_DOMAIN,
        "voices.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/models/{modelId}/voices",
        SDK_DOMAIN,
        "modelVoices.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/video_profiles",
        SDK_DOMAIN,
        "videoProfiles.list",
    ),
    HttpRoute::public(
        HttpMethod::Get,
        "/app/v3/api/ai/models/{modelId}/video_profiles",
        SDK_DOMAIN,
        "modelVideoProfiles.list",
    ),
    // Optional-credential read: the handler resolves a `TrustedRequestSubject`
    // and falls back to the deployment-wide (0, 0) document for a signed-out
    // caller, while the released desktop client fetches this document with its
    // IAM session (`Authorization` + `Access-Token`). A `Public` profile rejects
    // exactly those credentials in the framework credential-contamination guard
    // (40001), so the route must declare the dual-token-or-anonymous profile.
    HttpRoute::dual_token_or_anonymous(
        HttpMethod::Get,
        "/app/v3/api/ai/frontend_config",
        SDK_DOMAIN,
        "frontendConfig.retrieve",
    ),
];

pub fn app_route_manifest() -> HttpRouteManifest {
    HttpRouteManifest::new(HTTP_ROUTES)
}

#[cfg(test)]
mod tests {
    use sdkwork_web_core::{resolve_public_path, RouteAuth, WebRequestContextProfile};

    /// `frontendConfig.retrieve` is read by both anonymous visitors and the
    /// signed-in desktop client, so it must accept the dual-token pair without
    /// requiring it. Regression guard for the production 40001
    /// (`anonymous routes must not receive credential header authorization`)
    /// that a `Public` profile produced for every credential-bearing caller.
    #[test]
    fn frontend_config_accepts_optional_credentials() {
        let manifest = super::app_route_manifest();
        let route = manifest
            .match_route("GET", "/app/v3/api/ai/frontend_config")
            .expect("GET /app/v3/api/ai/frontend_config must be registered");
        assert_eq!(
            RouteAuth::DualTokenOrAnonymous,
            route.auth,
            "frontend_config must accept anonymous visitors while still resolving a signed-in principal"
        );
        assert!(
            !resolve_public_path(
                "GET",
                "/app/v3/api/ai/frontend_config",
                &WebRequestContextProfile::default(),
                Some(&manifest),
            ),
            "frontend_config must keep resolving credentials when they are present",
        );
    }
}
