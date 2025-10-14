use http_body_util::BodyExt;
use hyper::{Request, StatusCode};
use pass_secura_analyzer::domain::dtos::request::PasswordValidationRequest;
use pass_secura_analyzer::{build_app, domain::dtos::response::PasswordValidationResponse};
use tower::ServiceExt;

#[tokio::test]
async fn validate_responds_200() {
    let body = PasswordValidationRequest {
        password: "Val!dP@s$w0rd1!".into(),
    };

    let body = serde_json::to_string(&body).unwrap();

    let app = build_app();
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/validate")
                .header("Content-type", "application/json")
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body_string = String::from_utf8(body_bytes.to_vec()).unwrap();
    let body_response = serde_json::from_str::<PasswordValidationResponse>(&body_string).unwrap();

    assert_eq!(body_response, PasswordValidationResponse::new(true, None));
}

#[tokio::test]
async fn validate_responds_400() {
    let body = PasswordValidationRequest {
        password: "invalid".into(),
    };

    let body = serde_json::to_string(&body).unwrap();

    let app = build_app();
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/validate")
                .header("Content-type", "application/json")
                .body(body)
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body_string = String::from_utf8(body_bytes.to_vec()).unwrap();
    let body_string = body_string.replace('\u{2068}', "").replace('\u{2069}', ""); // Remove LRI and PDI characters
    let body_response = serde_json::from_str::<PasswordValidationResponse>(&body_string).unwrap();

    assert_eq!(
        body_response,
        PasswordValidationResponse::new(
            false,
            Some("The password must contain at least 8 character(s)".to_owned())
        )
    );
}
