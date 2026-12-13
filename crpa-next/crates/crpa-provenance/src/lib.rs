//! Provenance primitives. Hash values are caller-supplied until canonical
//! serialization and the hashing implementation are introduced.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssessmentManifest {
    pub run_id: String,
    pub input_sha256: String,
    pub dataset_version: String,
    pub model_version: String,
    pub parameter_sha256: String,
    pub software_commit: String,
    pub random_seed: Option<u64>,
}
impl AssessmentManifest {
    pub fn validate(&self) -> Result<(), ManifestError> {
        for (field, value) in [
            ("run_id", self.run_id.as_str()),
            ("input_sha256", self.input_sha256.as_str()),
            ("dataset_version", self.dataset_version.as_str()),
            ("model_version", self.model_version.as_str()),
            ("parameter_sha256", self.parameter_sha256.as_str()),
            ("software_commit", self.software_commit.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(ManifestError::MissingField(field));
            }
        }
        if !is_sha256_hex(&self.input_sha256) {
            return Err(ManifestError::InvalidSha256("input_sha256"));
        }
        if !is_sha256_hex(&self.parameter_sha256) {
            return Err(ManifestError::InvalidSha256("parameter_sha256"));
        }
        Ok(())
    }
}
fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    MissingField(&'static str),
    InvalidSha256(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_complete_manifest() {
        let m = AssessmentManifest {
            run_id: "run-001".into(),
            input_sha256: "a".repeat(64),
            dataset_version: "dataset-v1".into(),
            model_version: "model-v1".into(),
            parameter_sha256: "b".repeat(64),
            software_commit: "deadbeef".into(),
            random_seed: Some(42),
        };
        assert_eq!(m.validate(), Ok(()));
    }
    #[test]
    fn rejects_bad_hash() {
        let m = AssessmentManifest {
            run_id: "run-001".into(),
            input_sha256: "bad".into(),
            dataset_version: "dataset-v1".into(),
            model_version: "model-v1".into(),
            parameter_sha256: "b".repeat(64),
            software_commit: "deadbeef".into(),
            random_seed: None,
        };
        assert_eq!(
            m.validate(),
            Err(ManifestError::InvalidSha256("input_sha256"))
        );
    }
}
