use std::sync::OnceLock;

use crate::Credit;

pub const DEFAULT_ION_ACCESS_TOKEN: &str =
    "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJub25jZSI6Im9MOHVVQ3lmN3hiWG41dUciLCJqdGkiOiI4ZmU0MWM1MC0wZWEwLTQwNjAtYmQzMi03MDY2YzkwM2IwMTkiLCJpZCI6MjU5LCJzdWIiOiJDZXNpdW1KUyIsImlzcyI6Imh0dHBzOi8vYXBpLmNlc2l1bS5jb20iLCJhdWQiOiIxLjE0OCBSZWxlYXNlIC0gRGVsZXRlIG9uIEZlYnJ1YXJ5IDEsIDIwMjciLCJpYXQiOjE3OTU1ODMzNTB9.1z-IwZ_e8nhCmU-rTFkN3gGwvBnWnTFHKA9G_6Gxf4o";

pub const DEFAULT_ION_SERVER: &str = "https://api.cesium.com/";

static DEFAULT_TOKEN_CREDIT: OnceLock<Credit> = OnceLock::new();

/// Cesium ion configuration and helper functions.
pub struct Ion;

impl Ion {
    /// Gets the default token credit if the provided key matches the default access token.
    pub fn get_default_token_credit(provided_key: Option<&str>) -> Option<Credit> {
        if provided_key != Some(DEFAULT_ION_ACCESS_TOKEN) {
            return None;
        }

        let credit = DEFAULT_TOKEN_CREDIT.get_or_init(|| {
            let message = "<b> \
                This application is using Cesium's default ion access token. Please assign <i>Cesium.Ion.defaultAccessToken</i> \
                with an access token from your ion account before making any Cesium API calls. \
                You can sign up for a free ion account at <a href=\"https://cesium.com\">https://cesium.com</a>.</b>";
            Credit::new(message, Some(true))
        });

        Some(credit.clone())
    }
}
