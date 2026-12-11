use super::app_error::render_chain;
use super::*;

const ALL_CODES: &[&str] = &[
    "request.invalid_json",
    "request.invalid_body",
    "request.body_unreadable",
    "request.unsupported_media_type",
    "request.invalid_path",
    "request.invalid_query",
    "request.validation_failed",
    "request.too_large",
    "request.timeout",
    "request.rejected",
    "route.not_found",
    "route.method_not_allowed",
    "auth.email_taken",
    "auth.invalid_credentials",
    "auth.unauthenticated",
    "task.not_found",
    "task.version_conflict",
    "database.unavailable",
    "internal",
];

fn io_error() -> std::io::Error {
    std::io::Error::other("secret internal detail")
}

#[test]
fn every_variant_maps_to_the_documented_status_and_code() {
    let cases: Vec<(AppError, u16, &str)> = vec![
        (
            AppError::BadRequest {
                code: "request.invalid_json",
                detail: "x".into(),
            },
            400,
            "request.invalid_json",
        ),
        (AppError::TooLarge, 413, "request.too_large"),
        (
            AppError::Validation(vec![]),
            422,
            "request.validation_failed",
        ),
        (
            AppError::Unauthorized {
                code: "auth.unauthenticated",
            },
            401,
            "auth.unauthenticated",
        ),
        (
            AppError::NotFound {
                code: "task.not_found",
            },
            404,
            "task.not_found",
        ),
        (
            AppError::Conflict {
                code: "task.version_conflict",
                detail: "x".into(),
            },
            409,
            "task.version_conflict",
        ),
        (
            AppError::Unavailable {
                code: "database.unavailable",
                source: Box::new(io_error()),
            },
            503,
            "database.unavailable",
        ),
        (AppError::internal(io_error()), 500, "internal"),
    ];
    for (error, status, code) in cases {
        let problem = error.problem();
        assert_eq!(problem.status, status, "status for {code}");
        assert_eq!(problem.code, code);
        assert!(ALL_CODES.contains(&code), "{code} missing from ALL_CODES");
    }
}

#[test]
fn server_errors_never_leak_internals_to_the_client() {
    for error in [
        AppError::internal(io_error()),
        AppError::Unavailable {
            code: "database.unavailable",
            source: Box::new(io_error()),
        },
    ] {
        let body = serde_json::to_string(&error.problem()).expect("serialisable");
        assert!(!body.contains("secret internal detail"), "{body}");
        assert!(error.problem().detail.is_none());
    }
}

#[test]
fn cause_chain_is_rendered_for_the_log() {
    let error = AppError::internal(io_error());
    let chain = render_chain(&error);
    assert!(chain.contains("secret internal detail"), "{chain}");
}

#[test]
fn errors_md_documents_every_code() {
    let doc = include_str!("../../../docs/ERRORS.md");
    for code in ALL_CODES {
        assert!(
            doc.contains(&format!("`{code}`")),
            "docs/ERRORS.md does not document `{code}`"
        );
    }
}
