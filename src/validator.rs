//! Corpus validation options, issue codes, and fixed-capacity reports.

use crate::schema::{
    is_known_label, AnnotationReview, CorpusRecord, CorpusSchema, LicenseState, SafetyClass,
    SourceKind, CORPUS_SCHEMA_VERSION,
};
use crate::{CorpusError, CorpusResult};

/// Module boundary descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatorDescriptor<'a> {
    /// Human-readable descriptor name.
    pub name: &'a str,
    /// Descriptor version.
    pub version: u32,
}

impl<'a> ValidatorDescriptor<'a> {
    /// Creates a validator descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}

/// Validation severity.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValidationSeverity {
    /// Informational issue.
    Info = 0,
    /// Warning issue.
    Warning = 1,
    /// Failing issue.
    Error = 2,
}

impl ValidationSeverity {
    /// Stable severity label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Validation issue code.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValidationCode {
    /// Required field is missing.
    MissingField = 0,
    /// Field exceeded a documented bound.
    FieldTooLong = 1,
    /// Schema name or version is unsupported.
    SchemaMismatch = 2,
    /// Source provenance is malformed.
    InvalidSource = 3,
    /// License review is missing or denied.
    LicenseReview = 4,
    /// Label is missing, duplicated, or unknown.
    InvalidLabel = 5,
    /// Annotation review state is invalid.
    InvalidAnnotation = 6,
    /// Sensitive content is not redacted.
    SensitiveUnredacted = 7,
    /// Split metadata is missing or invalid.
    SplitInvalid = 8,
    /// Record identifier appears more than once.
    DuplicateRecord = 9,
}

impl ValidationCode {
    /// Stable code label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::MissingField => "missing_field",
            Self::FieldTooLong => "field_too_long",
            Self::SchemaMismatch => "schema_mismatch",
            Self::InvalidSource => "invalid_source",
            Self::LicenseReview => "license_review",
            Self::InvalidLabel => "invalid_label",
            Self::InvalidAnnotation => "invalid_annotation",
            Self::SensitiveUnredacted => "sensitive_unredacted",
            Self::SplitInvalid => "split_invalid",
            Self::DuplicateRecord => "duplicate_record",
        }
    }
}

/// One validation issue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationIssue<'a> {
    /// Severity.
    pub severity: ValidationSeverity,
    /// Issue code.
    pub code: ValidationCode,
    /// Record identifier when available.
    pub record_id: &'a str,
    /// Field path in the flattened record view.
    pub field_path: &'static str,
    /// Stable short message.
    pub message: &'static str,
}

impl<'a> ValidationIssue<'a> {
    /// Creates one validation issue.
    pub const fn new(
        severity: ValidationSeverity,
        code: ValidationCode,
        record_id: &'a str,
        field_path: &'static str,
        message: &'static str,
    ) -> Self {
        Self {
            severity,
            code,
            record_id,
            field_path,
            message,
        }
    }

    /// Creates a failing validation issue.
    pub const fn error(
        code: ValidationCode,
        record_id: &'a str,
        field_path: &'static str,
        message: &'static str,
    ) -> Self {
        Self::new(
            ValidationSeverity::Error,
            code,
            record_id,
            field_path,
            message,
        )
    }
}

/// Fixed-capacity validation report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationReport<'a, const N: usize> {
    issues: [Option<ValidationIssue<'a>>; N],
    len: usize,
    error_count: usize,
    warning_count: usize,
}

impl<'a, const N: usize> ValidationReport<'a, N> {
    /// Creates an empty report.
    pub const fn new() -> Self {
        Self {
            issues: [None; N],
            len: 0,
            error_count: 0,
            warning_count: 0,
        }
    }

    /// Adds one issue.
    pub fn push(&mut self, issue: ValidationIssue<'a>) -> CorpusResult<()> {
        if self.len >= N {
            return Err(CorpusError::CapacityExceeded);
        }
        if issue.severity == ValidationSeverity::Error {
            self.error_count += 1;
        }
        if issue.severity == ValidationSeverity::Warning {
            self.warning_count += 1;
        }
        self.issues[self.len] = Some(issue);
        self.len += 1;
        Ok(())
    }

    /// Returns issue count.
    pub const fn len(self) -> usize {
        self.len
    }

    /// Returns `true` when no issues are present.
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Returns failing issue count.
    pub const fn error_count(self) -> usize {
        self.error_count
    }

    /// Returns warning issue count.
    pub const fn warning_count(self) -> usize {
        self.warning_count
    }

    /// Returns `true` when no errors were recorded.
    pub const fn is_valid(self) -> bool {
        self.error_count == 0
    }

    /// Returns an issue by index.
    pub const fn issue(self, index: usize) -> Option<ValidationIssue<'a>> {
        if index >= self.len {
            return None;
        }
        self.issues[index]
    }

    /// Converts a report to a validation result.
    pub const fn into_result(self) -> CorpusResult<()> {
        if self.error_count == 0 {
            Ok(())
        } else {
            Err(CorpusError::ValidationFailed)
        }
    }
}

impl<'a, const N: usize> Default for ValidationReport<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Validator behavior flags.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationOptions {
    /// Require release-reviewed annotations.
    pub require_reviewed_annotations: bool,
    /// Require non-synthetic licenses to be fully approved.
    pub require_approved_license: bool,
    /// Require every label to exist in the built-in taxonomy.
    pub require_known_labels: bool,
    /// Allow sensitive or secret data without redaction evidence.
    pub allow_unredacted_sensitive: bool,
}

impl ValidationOptions {
    /// MVK validation defaults for deterministic synthetic seed data.
    pub const MVK: Self = Self {
        require_reviewed_annotations: false,
        require_approved_license: true,
        require_known_labels: true,
        allow_unredacted_sensitive: false,
    };

    /// Release-facing validation defaults.
    pub const RELEASE: Self = Self {
        require_reviewed_annotations: true,
        require_approved_license: true,
        require_known_labels: true,
        allow_unredacted_sensitive: false,
    };
}

impl Default for ValidationOptions {
    fn default() -> Self {
        Self::MVK
    }
}

/// Corpus validator using a schema contract and validation options.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusValidator<'a> {
    /// Schema contract.
    pub schema: CorpusSchema<'a>,
    /// Validation options.
    pub options: ValidationOptions,
}

impl<'a> CorpusValidator<'a> {
    /// Creates a validator.
    pub const fn new(schema: CorpusSchema<'a>, options: ValidationOptions) -> Self {
        Self { schema, options }
    }

    /// MVK validator for synthetic seed data.
    pub const fn mvk() -> Self {
        Self::new(CorpusSchema::CURRENT, ValidationOptions::MVK)
    }

    /// Release-facing validator.
    pub const fn release() -> Self {
        Self::new(CorpusSchema::CURRENT, ValidationOptions::RELEASE)
    }

    /// Validates one record and returns a fixed-capacity issue report.
    pub fn validate_record<'record, const LABELS: usize, const ISSUES: usize>(
        self,
        record: CorpusRecord<'record, LABELS>,
    ) -> CorpusResult<ValidationReport<'record, ISSUES>> {
        let mut report = ValidationReport::new();

        if record.record_id.is_empty() {
            report.push(ValidationIssue::error(
                ValidationCode::MissingField,
                record.record_id,
                "record_id",
                "record id is required",
            ))?;
        }
        if record.schema_version != CORPUS_SCHEMA_VERSION {
            report.push(ValidationIssue::error(
                ValidationCode::SchemaMismatch,
                record.record_id,
                "schema_version",
                "schema version is unsupported",
            ))?;
        }
        if record.source.license.is_empty() || record.source.generator.is_empty() {
            report.push(ValidationIssue::error(
                ValidationCode::MissingField,
                record.record_id,
                "source",
                "source license and generator are required",
            ))?;
        }
        if record.source.license_state == LicenseState::Prohibited {
            report.push(ValidationIssue::error(
                ValidationCode::LicenseReview,
                record.record_id,
                "source.license",
                "source license is prohibited",
            ))?;
        }
        if self.options.require_approved_license
            && record.source.kind != SourceKind::Synthetic
            && !record.source.license_state.is_release_approved()
        {
            report.push(ValidationIssue::error(
                ValidationCode::LicenseReview,
                record.record_id,
                "source.license",
                "non-synthetic license is not approved",
            ))?;
        }
        if record.input.text.is_empty() {
            report.push(ValidationIssue::error(
                ValidationCode::MissingField,
                record.record_id,
                "input.text",
                "input text is required",
            ))?;
        }
        if record.expected.action.is_empty() {
            report.push(ValidationIssue::error(
                ValidationCode::MissingField,
                record.record_id,
                "expected",
                "expected action is required",
            ))?;
        }
        if record.labels.is_empty() {
            report.push(ValidationIssue::error(
                ValidationCode::InvalidLabel,
                record.record_id,
                "labels",
                "at least one label is required",
            ))?;
        }
        self.validate_labels(record, &mut report)?;
        if record.annotations.intent.is_empty() {
            report.push(ValidationIssue::error(
                ValidationCode::MissingField,
                record.record_id,
                "annotations.intent",
                "annotation intent is required",
            ))?;
        }
        if record.annotations.review_status == AnnotationReview::Rejected
            || (!record.annotations.review_status.allows_mvk()
                && !self.options.require_reviewed_annotations)
            || (self.options.require_reviewed_annotations
                && !record.annotations.review_status.is_release_reviewed())
        {
            report.push(ValidationIssue::error(
                ValidationCode::InvalidAnnotation,
                record.record_id,
                "annotations.review_status",
                "annotation review state is not accepted",
            ))?;
        }
        if !self.options.allow_unredacted_sensitive
            && record.annotations.safety_class != SafetyClass::Public
            && !record
                .annotations
                .redaction
                .satisfies(record.annotations.safety_class)
        {
            report.push(ValidationIssue::error(
                ValidationCode::SensitiveUnredacted,
                record.record_id,
                "annotations.safety_class",
                "sensitive content is not redacted",
            ))?;
        }

        if report.is_valid() {
            if let Err(error) = self.schema.validate_record(record) {
                report.push(issue_for_error(record.record_id, error))?;
            }
        }
        Ok(report)
    }

    /// Validates a fixed-size record batch, including duplicate identifiers.
    pub fn validate_records<
        'record,
        const RECORDS: usize,
        const LABELS: usize,
        const ISSUES: usize,
    >(
        self,
        records: &[CorpusRecord<'record, LABELS>; RECORDS],
    ) -> CorpusResult<ValidationReport<'record, ISSUES>> {
        let mut report = ValidationReport::new();
        let mut index = 0;
        while index < RECORDS {
            let record_report = self.validate_record::<LABELS, ISSUES>(records[index])?;
            let mut issue_index = 0;
            while issue_index < record_report.len() {
                if let Some(issue) = record_report.issue(issue_index) {
                    report.push(issue)?;
                }
                issue_index += 1;
            }

            let mut compare = index + 1;
            while compare < RECORDS {
                if !records[index].record_id.is_empty()
                    && records[index].record_id == records[compare].record_id
                {
                    report.push(ValidationIssue::error(
                        ValidationCode::DuplicateRecord,
                        records[index].record_id,
                        "record_id",
                        "record id appears more than once",
                    ))?;
                }
                compare += 1;
            }
            index += 1;
        }
        Ok(report)
    }

    fn validate_labels<'record, const LABELS: usize, const ISSUES: usize>(
        self,
        record: CorpusRecord<'record, LABELS>,
        report: &mut ValidationReport<'record, ISSUES>,
    ) -> CorpusResult<()> {
        let mut index = 0;
        while index < record.labels.len() {
            let Some(label) = record.labels.label(index) else {
                report.push(ValidationIssue::error(
                    ValidationCode::InvalidLabel,
                    record.record_id,
                    "labels",
                    "label slot is empty",
                ))?;
                index += 1;
                continue;
            };
            if self.options.require_known_labels && !is_known_label(label) {
                report.push(ValidationIssue::error(
                    ValidationCode::InvalidLabel,
                    record.record_id,
                    "labels",
                    "label is not in the taxonomy",
                ))?;
            }
            index += 1;
        }
        Ok(())
    }
}

impl Default for CorpusValidator<'static> {
    fn default() -> Self {
        Self::mvk()
    }
}

fn issue_for_error(record_id: &str, error: CorpusError) -> ValidationIssue<'_> {
    match error {
        CorpusError::MissingField => ValidationIssue::error(
            ValidationCode::MissingField,
            record_id,
            "record",
            "required field is missing",
        ),
        CorpusError::FieldTooLong => ValidationIssue::error(
            ValidationCode::FieldTooLong,
            record_id,
            "record",
            "field exceeds maximum length",
        ),
        CorpusError::InvalidSchema => ValidationIssue::error(
            ValidationCode::SchemaMismatch,
            record_id,
            "schema_version",
            "schema version is unsupported",
        ),
        CorpusError::InvalidSource => ValidationIssue::error(
            ValidationCode::InvalidSource,
            record_id,
            "source",
            "source metadata is invalid",
        ),
        CorpusError::InvalidLicense | CorpusError::LicenseProhibited => ValidationIssue::error(
            ValidationCode::LicenseReview,
            record_id,
            "source.license",
            "license state is not accepted",
        ),
        CorpusError::InvalidLabel | CorpusError::DuplicateLabel => ValidationIssue::error(
            ValidationCode::InvalidLabel,
            record_id,
            "labels",
            "label metadata is invalid",
        ),
        CorpusError::InvalidAnnotation => ValidationIssue::error(
            ValidationCode::InvalidAnnotation,
            record_id,
            "annotations",
            "annotation metadata is invalid",
        ),
        CorpusError::SensitiveData => ValidationIssue::error(
            ValidationCode::SensitiveUnredacted,
            record_id,
            "annotations.safety_class",
            "sensitive content is not redacted",
        ),
        CorpusError::InvalidSplit => ValidationIssue::error(
            ValidationCode::SplitInvalid,
            record_id,
            "split",
            "split metadata is invalid",
        ),
        CorpusError::DuplicateRecord => ValidationIssue::error(
            ValidationCode::DuplicateRecord,
            record_id,
            "record_id",
            "record id appears more than once",
        ),
        CorpusError::CapacityExceeded
        | CorpusError::InvalidGeneration
        | CorpusError::ValidationFailed
        | CorpusError::Internal => ValidationIssue::error(
            ValidationCode::InvalidSource,
            record_id,
            "record",
            "record validation failed",
        ),
    }
}
