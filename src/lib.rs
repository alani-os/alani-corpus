#![cfg_attr(not(feature = "std"), no_std)]

//! Dependency-free corpus contracts for the Alani MVK.
//!
//! This crate owns the public skeleton for corpus schemas, source provenance,
//! labeling taxonomy, validation reports, split manifests, and deterministic
//! synthetic fixtures. Sibling repositories remain represented as Cargo
//! metadata until their public APIs stabilize.

pub mod generator;
pub mod schema;
pub mod splits;
pub mod validator;

pub use generator::{
    GeneratedPlan, GenerationConfig, GeneratorDescriptor, SyntheticFixture, SyntheticGenerator,
    DEFAULT_SYNTHETIC_FIXTURES, GENERATOR_NAME, SYNTHETIC_LICENSE, SYNTHETIC_PROVENANCE,
};
pub use schema::{
    is_known_label, AnnotationReview, CorpusAnnotations, CorpusExpected, CorpusInput, CorpusLabels,
    CorpusRecord, CorpusSchema, CorpusSource, LabelDefinition, LabelTaxonomy, LicenseState,
    Priority, RedactionState, SafetyClass, SchemaDescriptor, SourceKind, TaskKind, BUILTIN_LABELS,
    CORPUS_SCHEMA, CORPUS_SCHEMA_VERSION, LABEL_TAXONOMY, LABEL_TAXONOMY_VERSION,
    MAX_ANNOTATION_VALUE_LEN, MAX_EXPECTED_LEN, MAX_GENERATOR_LEN, MAX_LABELS, MAX_LABEL_LEN,
    MAX_RECORD_ID_LEN, MAX_SOURCE_FIELD_LEN, MAX_TASK_LEN, MAX_TEXT_LEN, MAX_TRACE_ID_LEN,
};
pub use splits::{
    CorpusSplit, DeterministicSplitter, SplitAssignment, SplitDescriptor, SplitManifest,
    SplitRatio, SplitSummary, BASIS_POINTS,
};
pub use validator::{
    CorpusValidator, ValidationCode, ValidationIssue, ValidationOptions, ValidationReport,
    ValidationSeverity, ValidatorDescriptor,
};

/// Repository name.
pub const REPOSITORY: &str = "alani-corpus";

/// Crate version.
pub const VERSION: &str = "0.1.0";

/// Public module names exposed by this crate.
pub const MODULES: &[&str] = &["schema", "validator", "splits", "generator"];

/// Feature bit for schema and record contracts.
pub const CORPUS_FEATURE_SCHEMA: u64 = 1 << 0;
/// Feature bit for provenance and license metadata.
pub const CORPUS_FEATURE_PROVENANCE: u64 = 1 << 1;
/// Feature bit for validation reports.
pub const CORPUS_FEATURE_VALIDATOR: u64 = 1 << 2;
/// Feature bit for split manifests.
pub const CORPUS_FEATURE_SPLITS: u64 = 1 << 3;
/// Feature bit for deterministic synthetic generation.
pub const CORPUS_FEATURE_GENERATOR: u64 = 1 << 4;
/// Feature bit for labeling taxonomy metadata.
pub const CORPUS_FEATURE_LABEL_TAXONOMY: u64 = 1 << 5;

/// All corpus feature bits known by this crate version.
pub const CORPUS_KNOWN_FEATURES: u64 = CORPUS_FEATURE_SCHEMA
    | CORPUS_FEATURE_PROVENANCE
    | CORPUS_FEATURE_VALIDATOR
    | CORPUS_FEATURE_SPLITS
    | CORPUS_FEATURE_GENERATOR
    | CORPUS_FEATURE_LABEL_TAXONOMY;

/// Result alias used by corpus validation and fixture APIs.
pub type CorpusResult<T> = Result<T, CorpusError>;

/// Error taxonomy for corpus schemas, records, validation, splits, and fixtures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorpusError {
    /// Required field was omitted.
    MissingField,
    /// String metadata exceeded a documented maximum.
    FieldTooLong,
    /// Schema name or version was not the supported corpus contract.
    InvalidSchema,
    /// Source provenance, generator, or data-source metadata was invalid.
    InvalidSource,
    /// License state is not acceptable for the requested use.
    InvalidLicense,
    /// License is explicitly prohibited and must fail closed.
    LicenseProhibited,
    /// Label metadata was empty, unknown, duplicated, or malformed.
    InvalidLabel,
    /// Label already exists in a bounded label collection.
    DuplicateLabel,
    /// Annotation metadata or review status was invalid.
    InvalidAnnotation,
    /// Sensitive or secret content was present without a redacted state.
    SensitiveData,
    /// Split name, ratio, assignment, or manifest metadata was invalid.
    InvalidSplit,
    /// Record identifier already exists in a bounded collection or manifest.
    DuplicateRecord,
    /// Fixed-capacity collection is full.
    CapacityExceeded,
    /// Synthetic generation metadata or selected fixture was invalid.
    InvalidGeneration,
    /// Validation report detected at least one failing issue.
    ValidationFailed,
    /// Internal invariant failed.
    Internal,
}

impl CorpusError {
    /// Stable reason label for diagnostics and tests.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::MissingField => "missing_field",
            Self::FieldTooLong => "field_too_long",
            Self::InvalidSchema => "invalid_schema",
            Self::InvalidSource => "invalid_source",
            Self::InvalidLicense => "invalid_license",
            Self::LicenseProhibited => "license_prohibited",
            Self::InvalidLabel => "invalid_label",
            Self::DuplicateLabel => "duplicate_label",
            Self::InvalidAnnotation => "invalid_annotation",
            Self::SensitiveData => "sensitive_data",
            Self::InvalidSplit => "invalid_split",
            Self::DuplicateRecord => "duplicate_record",
            Self::CapacityExceeded => "capacity_exceeded",
            Self::InvalidGeneration => "invalid_generation",
            Self::ValidationFailed => "validation_failed",
            Self::Internal => "internal",
        }
    }

    /// Returns `true` when this error represents a fail-closed trust boundary.
    pub const fn is_security_relevant(self) -> bool {
        matches!(
            self,
            Self::InvalidLicense
                | Self::LicenseProhibited
                | Self::SensitiveData
                | Self::InvalidSource
                | Self::ValidationFailed
        )
    }
}

/// Implementation maturity marker for generated repository metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentStatus {
    /// API is present as a draft skeleton.
    Draft,
    /// API is implemented enough for host-mode experimentation.
    Experimental,
    /// API is compatible and stable.
    Stable,
}

/// Stable component identity record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentInfo {
    /// Repository name.
    pub repository: &'static str,
    /// Crate version.
    pub version: &'static str,
    /// Current implementation status.
    pub status: ComponentStatus,
}

/// Returns stable component identity metadata.
pub const fn component_info() -> ComponentInfo {
    ComponentInfo {
        repository: REPOSITORY,
        version: VERSION,
        status: ComponentStatus::Experimental,
    }
}

/// Returns the repository name.
pub const fn repository_name() -> &'static str {
    REPOSITORY
}

/// Returns public module names.
pub fn module_names() -> &'static [&'static str] {
    MODULES
}

/// Compact root view of the corpus crate contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusCatalog {
    /// Repository name.
    pub repository: &'static str,
    /// Crate version.
    pub version: &'static str,
    /// Feature bitmap.
    pub features: u64,
    /// Supported JSONL schema version.
    pub schema_version: &'static str,
    /// Supported label taxonomy version.
    pub label_taxonomy_version: &'static str,
    /// Built-in label count.
    pub built_in_labels: usize,
    /// Built-in synthetic fixture count.
    pub synthetic_fixtures: usize,
}

impl CorpusCatalog {
    /// Current corpus catalog.
    pub const CURRENT: Self = Self {
        repository: REPOSITORY,
        version: VERSION,
        features: CORPUS_KNOWN_FEATURES,
        schema_version: CORPUS_SCHEMA_VERSION,
        label_taxonomy_version: LABEL_TAXONOMY_VERSION,
        built_in_labels: BUILTIN_LABELS.len(),
        synthetic_fixtures: DEFAULT_SYNTHETIC_FIXTURES.len(),
    };

    /// Returns the current catalog.
    pub const fn current() -> Self {
        Self::CURRENT
    }

    /// Validates catalog metadata.
    pub const fn validate(self) -> CorpusResult<()> {
        if self.repository.is_empty()
            || self.version.is_empty()
            || self.schema_version.is_empty()
            || self.label_taxonomy_version.is_empty()
        {
            return Err(CorpusError::MissingField);
        }
        if self.features & !CORPUS_KNOWN_FEATURES != 0 {
            return Err(CorpusError::InvalidSchema);
        }
        if self.built_in_labels == 0 || self.synthetic_fixtures == 0 {
            return Err(CorpusError::InvalidGeneration);
        }
        Ok(())
    }
}

/// Current corpus catalog.
pub const CORPUS_CATALOG: CorpusCatalog = CorpusCatalog::CURRENT;

/// Returns the current corpus catalog.
pub const fn corpus_catalog() -> CorpusCatalog {
    CorpusCatalog::CURRENT
}
