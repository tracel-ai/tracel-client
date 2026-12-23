use reqwest::StatusCode;
use serde::{Deserialize, Deserializer};
use std::fmt::{Display, Formatter};
use thiserror::Error;

/// A machine-readable error code, displayed the way the server spells it.
#[derive(Clone, Debug, Deserialize, strum::Display)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ApiErrorCode {
    ProjectAlreadyExists,
    Namespace,
    UnsupportedSdkVersion,
    LimitReached,
    Project,
    Experiment,
    ExperimentArtifact,
    InvalidMetric,
    InvalidStepRange,
    InvalidBucketCount,
    InvalidPointCount,
    Dataset,
    DatasetVersion,
    Model,
    ModelVersion,
    ModelAlias,
    ModelVersionNotReady,
    ModelVersionDeleted,
    ModelVersionFailed,
    ModelVersionUploadIncomplete,
    MultipartUploadIncomplete,
    ObjectStorageFile,
    ModelVersionConflict,
    ModelCollection,
    ModelCollectionConflict,
    InvalidModelCollectionName,
    ComputeProvider,
    ComputeProviderGroup,
    ComputeProviderJob,
    InvalidMetabolicClusterKeyName,
    InvalidMetabolicNodeName,
    MetabolicNodeNameTaken,
    MetabolicNodeBench,
    MetabolicTunedProgram,
    JobLog,
    Unauthenticated,
    CredentialNotAllowed,
    ApiKeyOutsideItsNamespace,
    // ...
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize, Debug)]
pub struct ApiErrorBody {
    #[serde(
        default = "unknown_api_error_code",
        deserialize_with = "read_a_null_code_as_unknown"
    )]
    pub code: ApiErrorCode,
    pub message: String,
}

fn unknown_api_error_code() -> ApiErrorCode {
    ApiErrorCode::Unknown
}

fn read_a_null_code_as_unknown<'de, D>(deserializer: D) -> Result<ApiErrorCode, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<ApiErrorCode>::deserialize(deserializer)?.unwrap_or(ApiErrorCode::Unknown))
}

impl Default for ApiErrorBody {
    fn default() -> Self {
        ApiErrorBody {
            code: ApiErrorCode::Unknown,
            message: "An unknown error occurred".to_string(),
        }
    }
}

impl Display for ApiErrorBody {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ClientError {
    #[error("Resource not found")]
    NotFound,
    #[error("Resource not found: {0}")]
    NotFoundWithCode(ApiErrorCode),
    #[error("The credential was not accepted: it is invalid, expired or revoked")]
    Unauthenticated,
    #[error("This credential cannot be used for this request")]
    CredentialNotAllowed,
    #[error("{0}")]
    ApiKeyOutsideItsNamespace(String),
    #[error("The app session has ended or was signed out; sign in again")]
    AppSessionEnded,
    #[error("{0}")]
    SessionStore(String),
    #[error("Internal server error")]
    InternalServerError,
    #[error("Api error {status}: {body}")]
    ApiError {
        status: StatusCode,
        body: ApiErrorBody,
    },
    #[error(transparent)]
    Serialization(#[from] serde_json::Error),
    #[error("Unknown Error: {0}")]
    UnknownError(String),
}

impl ClientError {
    pub fn is_not_found(&self) -> bool {
        matches!(
            self,
            ClientError::NotFound | ClientError::NotFoundWithCode(_)
        )
    }

    pub fn is_conflict(&self) -> bool {
        matches!(
            self,
            ClientError::ApiError { status, .. } if *status == StatusCode::CONFLICT
        )
    }

    pub fn code(&self) -> Option<ApiErrorCode> {
        match self {
            ClientError::ApiError { body, .. } => Some(body.code.clone()),
            ClientError::NotFoundWithCode(code) => Some(code.clone()),
            _ => None,
        }
    }

    pub fn is_login_error(&self) -> bool {
        matches!(
            self,
            ClientError::Unauthenticated | ClientError::AppSessionEnded
        )
    }
}

impl From<reqwest::Error> for ClientError {
    fn from(error: reqwest::Error) -> Self {
        match error.status() {
            Some(status) => ClientError::ApiError {
                status,
                body: ApiErrorBody {
                    code: ApiErrorCode::Unknown,
                    message: error.to_string(),
                },
            },
            None => ClientError::UnknownError(error.to_string()),
        }
    }
}
