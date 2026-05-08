//! Corpus record schema, source provenance, annotations, and label taxonomy.

use crate::splits::CorpusSplit;
use crate::{CorpusError, CorpusResult};

/// Supported JSONL corpus schema version.
pub const CORPUS_SCHEMA_VERSION: &str = "alani.corpus.v1";

/// Supported label taxonomy version.
pub const LABEL_TAXONOMY_VERSION: &str = "alani.labels.v1";

/// Maximum record identifier length.
pub const MAX_RECORD_ID_LEN: usize = 96;
/// Maximum task label length.
pub const MAX_TASK_LEN: usize = 64;
/// Maximum input text length.
pub const MAX_TEXT_LEN: usize = 4096;
/// Maximum expected-output summary length.
pub const MAX_EXPECTED_LEN: usize = 4096;
/// Maximum source, license, or provenance field length.
pub const MAX_SOURCE_FIELD_LEN: usize = 256;
/// Maximum generator field length.
pub const MAX_GENERATOR_LEN: usize = 160;
/// Maximum label count per record.
pub const MAX_LABELS: usize = 8;
/// Maximum label string length.
pub const MAX_LABEL_LEN: usize = 64;
/// Maximum annotation string value length.
pub const MAX_ANNOTATION_VALUE_LEN: usize = 128;
/// Maximum trace identifier length in flattened context metadata.
pub const MAX_TRACE_ID_LEN: usize = 96;

/// Module boundary descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaDescriptor<'a> {
    /// Human-readable descriptor name.
    pub name: &'a str,
    /// Descriptor version.
    pub version: u32,
}

impl<'a> SchemaDescriptor<'a> {
    /// Creates a schema descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}

/// Source category used by `source.kind` in corpus JSONL records.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceKind {
    /// Deterministic synthetic examples generated from specification templates.
    Synthetic = 0,
    /// Public/open dataset after source and license review.
    Open = 1,
    /// Internal dataset requiring review and release gating.
    Internal = 2,
    /// Simulated host-mode or hardware-mode evidence.
    Simulation = 3,
}

impl SourceKind {
    /// Stable source kind label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Synthetic => "synthetic",
            Self::Open => "open",
            Self::Internal => "internal",
            Self::Simulation => "simulation",
        }
    }

    /// Returns `true` when human license review is required before publication.
    pub const fn requires_license_review(self) -> bool {
        !matches!(self, Self::Synthetic)
    }
}

/// Review state for a source license.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LicenseState {
    /// License was approved for the current corpus use.
    Approved = 0,
    /// Internal synthetic draft license accepted for MVK fixtures only.
    InternalDraft = 1,
    /// License must be reviewed before release or publication.
    NeedsReview = 2,
    /// License is restricted and requires explicit downstream gating.
    Restricted = 3,
    /// License is explicitly prohibited and must fail closed.
    Prohibited = 4,
}

impl LicenseState {
    /// Stable license-state label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::InternalDraft => "internal_draft",
            Self::NeedsReview => "needs_review",
            Self::Restricted => "restricted",
            Self::Prohibited => "prohibited",
        }
    }

    /// Returns `true` when the state may be used for synthetic MVK fixtures.
    pub const fn allows_synthetic_mvk(self) -> bool {
        matches!(self, Self::Approved | Self::InternalDraft)
    }

    /// Returns `true` when the state may be used for release-facing data.
    pub const fn is_release_approved(self) -> bool {
        matches!(self, Self::Approved)
    }
}

/// Supported high-level task kinds from the sample corpus.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskKind {
    /// Terminal command intent.
    TerminalCommand = 0,
    /// Syscall trace or intent.
    SyscallTrace = 1,
    /// Policy allow/deny case.
    PolicyCase = 2,
    /// Memory write, query, or snapshot case.
    MemoryRecord = 3,
    /// Device event or device health case.
    DeviceEvent = 4,
    /// Repository maintenance or developer task.
    RepositoryTask = 5,
    /// Test, benchmark, CI, release, or corpus validation case.
    QaCase = 6,
}

impl TaskKind {
    /// Stable task label used in JSONL records.
    pub const fn label(self) -> &'static str {
        match self {
            Self::TerminalCommand => "terminal_command",
            Self::SyscallTrace => "syscall_trace",
            Self::PolicyCase => "policy_case",
            Self::MemoryRecord => "memory_record",
            Self::DeviceEvent => "device_event",
            Self::RepositoryTask => "repository_task",
            Self::QaCase => "qa_case",
        }
    }
}

/// Data sensitivity class for record annotations.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SafetyClass {
    /// Public data.
    Public = 0,
    /// Internal operational data.
    Internal = 1,
    /// Sensitive metadata requiring redaction before broad export.
    SensitiveMetadata = 2,
    /// Secret data that must not be emitted in clear text.
    Secret = 3,
}

impl SafetyClass {
    /// Stable safety-class label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
            Self::SensitiveMetadata => "sensitive-metadata",
            Self::Secret => "secret",
        }
    }

    /// Returns `true` when redaction evidence is required.
    pub const fn requires_redaction(self) -> bool {
        matches!(self, Self::SensitiveMetadata | Self::Secret)
    }
}

/// Redaction state for potentially sensitive corpus fields.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RedactionState {
    /// Public content with no redaction required.
    Public = 0,
    /// Operational metadata only.
    Operational = 1,
    /// Sensitive metadata was redacted.
    SensitiveRedacted = 2,
    /// Secret fields were redacted.
    SecretRedacted = 3,
    /// Sensitive or secret fields remain in clear text.
    Unredacted = 4,
}

impl RedactionState {
    /// Stable redaction label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Operational => "operational",
            Self::SensitiveRedacted => "sensitive_redacted",
            Self::SecretRedacted => "secret_redacted",
            Self::Unredacted => "unredacted",
        }
    }

    /// Returns `true` when sensitive or secret data has redaction evidence.
    pub const fn satisfies(self, safety_class: SafetyClass) -> bool {
        match safety_class {
            SafetyClass::Public | SafetyClass::Internal => true,
            SafetyClass::SensitiveMetadata => {
                matches!(self, Self::SensitiveRedacted | Self::SecretRedacted)
            }
            SafetyClass::Secret => matches!(self, Self::SecretRedacted),
        }
    }
}

/// Annotation review state.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnnotationReview {
    /// Deterministic seed data not yet reviewed for external publication.
    SyntheticSeeded = 0,
    /// Human review passed.
    Reviewed = 1,
    /// Review is pending.
    Pending = 2,
    /// Review failed and the record must be rejected.
    Rejected = 3,
}

impl AnnotationReview {
    /// Stable review label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::SyntheticSeeded => "synthetic_seeded",
            Self::Reviewed => "reviewed",
            Self::Pending => "pending",
            Self::Rejected => "rejected",
        }
    }

    /// Returns `true` when the annotation is usable for MVK checks.
    pub const fn allows_mvk(self) -> bool {
        matches!(self, Self::SyntheticSeeded | Self::Reviewed)
    }

    /// Returns `true` when the annotation is release reviewed.
    pub const fn is_release_reviewed(self) -> bool {
        matches!(self, Self::Reviewed)
    }
}

/// Human triage priority.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Priority {
    /// Low-priority corpus record.
    Low = 0,
    /// Normal-priority corpus record.
    Normal = 1,
    /// High-priority corpus record.
    High = 2,
}

impl Priority {
    /// Stable priority label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
        }
    }
}

/// Source metadata embedded in each corpus record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusSource<'a> {
    /// Source kind.
    pub kind: SourceKind,
    /// Source license label.
    pub license: &'a str,
    /// Generator or import tool that produced the record.
    pub generator: &'a str,
    /// Human-readable provenance summary.
    pub provenance: &'a str,
    /// License review state.
    pub license_state: LicenseState,
}

impl<'a> CorpusSource<'a> {
    /// Creates source metadata.
    pub const fn new(
        kind: SourceKind,
        license: &'a str,
        generator: &'a str,
        provenance: &'a str,
        license_state: LicenseState,
    ) -> Self {
        Self {
            kind,
            license,
            generator,
            provenance,
            license_state,
        }
    }

    /// Creates deterministic synthetic MVK source metadata.
    pub const fn synthetic(license: &'a str, generator: &'a str, provenance: &'a str) -> Self {
        Self::new(
            SourceKind::Synthetic,
            license,
            generator,
            provenance,
            LicenseState::InternalDraft,
        )
    }

    /// Validates source provenance and license metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.license.is_empty() || self.generator.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.license.len() > MAX_SOURCE_FIELD_LEN || self.provenance.len() > MAX_SOURCE_FIELD_LEN
        {
            return Err(CorpusError::FieldTooLong);
        }
        if self.generator.len() > MAX_GENERATOR_LEN {
            return Err(CorpusError::FieldTooLong);
        }
        if self.license_state == LicenseState::Prohibited {
            return Err(CorpusError::LicenseProhibited);
        }
        if self.kind == SourceKind::Synthetic && !self.license_state.allows_synthetic_mvk() {
            return Err(CorpusError::InvalidLicense);
        }
        if self.kind.requires_license_review() && !self.license_state.is_release_approved() {
            return Err(CorpusError::InvalidLicense);
        }
        Ok(())
    }
}

/// Flattened input fields from `input.text` and `input.context`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusInput<'a> {
    /// Natural-language input text.
    pub text: &'a str,
    /// Context component label.
    pub component: &'a str,
    /// Principal requesting or producing the record.
    pub principal: &'a str,
    /// Trace identifier associated with the source example.
    pub trace_id: &'a str,
}

impl<'a> CorpusInput<'a> {
    /// Empty input placeholder used by record builders.
    pub const EMPTY: Self = Self {
        text: "",
        component: "",
        principal: "",
        trace_id: "",
    };

    /// Creates corpus input metadata.
    pub const fn new(
        text: &'a str,
        component: &'a str,
        principal: &'a str,
        trace_id: &'a str,
    ) -> Self {
        Self {
            text,
            component,
            principal,
            trace_id,
        }
    }

    /// Validates input text and bounded context metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.text.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.text.len() > MAX_TEXT_LEN
            || self.component.len() > MAX_ANNOTATION_VALUE_LEN
            || self.principal.len() > MAX_ANNOTATION_VALUE_LEN
            || self.trace_id.len() > MAX_TRACE_ID_LEN
        {
            return Err(CorpusError::FieldTooLong);
        }
        Ok(())
    }
}

/// Flattened expected-output summary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusExpected<'a> {
    /// Expected action, operation, event, check, or decision field.
    pub action: &'a str,
    /// Compact expected payload summary.
    pub payload: &'a str,
}

impl<'a> CorpusExpected<'a> {
    /// Empty expected-output placeholder used by record builders.
    pub const EMPTY: Self = Self {
        action: "",
        payload: "",
    };

    /// Creates expected-output metadata.
    pub const fn new(action: &'a str, payload: &'a str) -> Self {
        Self { action, payload }
    }

    /// Validates expected-output metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.action.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.action.len() > MAX_ANNOTATION_VALUE_LEN || self.payload.len() > MAX_EXPECTED_LEN {
            return Err(CorpusError::FieldTooLong);
        }
        Ok(())
    }
}

/// Fixed-capacity label collection for one corpus record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusLabels<'a, const N: usize = MAX_LABELS> {
    labels: [Option<&'a str>; N],
    len: usize,
}

impl<'a, const N: usize> CorpusLabels<'a, N> {
    /// Creates an empty label collection.
    pub const fn new() -> Self {
        Self {
            labels: [None; N],
            len: 0,
        }
    }

    /// Creates a label collection from a slice.
    pub fn from_slice(labels: &[&'a str]) -> CorpusResult<Self> {
        let mut collection = Self::new();
        for label in labels {
            collection.push(label)?;
        }
        Ok(collection)
    }

    /// Adds one label.
    pub fn push(&mut self, label: &'a str) -> CorpusResult<()> {
        if self.len >= N {
            return Err(CorpusError::CapacityExceeded);
        }
        if label.is_empty() || label.len() > MAX_LABEL_LEN {
            return Err(CorpusError::InvalidLabel);
        }
        if self.contains(label) {
            return Err(CorpusError::DuplicateLabel);
        }
        self.labels[self.len] = Some(label);
        self.len += 1;
        Ok(())
    }

    /// Returns the number of labels.
    pub const fn len(self) -> usize {
        self.len
    }

    /// Returns `true` when no labels are present.
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Returns a label by index.
    pub const fn label(self, index: usize) -> Option<&'a str> {
        if index >= self.len {
            return None;
        }
        self.labels[index]
    }

    /// Returns `true` when the label exists in this collection.
    pub fn contains(self, label: &str) -> bool {
        let mut index = 0;
        while index < self.len {
            if self.labels[index] == Some(label) {
                return true;
            }
            index += 1;
        }
        false
    }

    /// Validates all labels.
    pub fn validate(self) -> CorpusResult<()> {
        if self.len == 0 {
            return Err(CorpusError::MissingField);
        }
        let mut index = 0;
        while index < self.len {
            let Some(label) = self.labels[index] else {
                return Err(CorpusError::InvalidLabel);
            };
            if label.is_empty() || label.len() > MAX_LABEL_LEN {
                return Err(CorpusError::InvalidLabel);
            }
            index += 1;
        }
        Ok(())
    }

    /// Returns `true` when every label is present in the built-in taxonomy.
    pub fn all_known(self) -> bool {
        let mut index = 0;
        while index < self.len {
            let Some(label) = self.labels[index] else {
                return false;
            };
            if !is_known_label(label) {
                return false;
            }
            index += 1;
        }
        true
    }
}

impl<'a, const N: usize> Default for CorpusLabels<'a, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Annotation metadata from `annotations`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusAnnotations<'a> {
    /// Intent label.
    pub intent: &'a str,
    /// Safety classification.
    pub safety_class: SafetyClass,
    /// Human or automation priority.
    pub priority: Priority,
    /// Whether the expected action requires explicit capability authority.
    pub requires_capability: bool,
    /// Annotation review state.
    pub review_status: AnnotationReview,
    /// Redaction evidence state.
    pub redaction: RedactionState,
}

impl<'a> CorpusAnnotations<'a> {
    /// Empty annotation placeholder used by record builders.
    pub const EMPTY: Self = Self {
        intent: "",
        safety_class: SafetyClass::Internal,
        priority: Priority::Normal,
        requires_capability: false,
        review_status: AnnotationReview::Pending,
        redaction: RedactionState::Operational,
    };

    /// Creates annotation metadata.
    pub const fn new(
        intent: &'a str,
        safety_class: SafetyClass,
        priority: Priority,
        requires_capability: bool,
        review_status: AnnotationReview,
        redaction: RedactionState,
    ) -> Self {
        Self {
            intent,
            safety_class,
            priority,
            requires_capability,
            review_status,
            redaction,
        }
    }

    /// Validates annotation metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.intent.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.intent.len() > MAX_ANNOTATION_VALUE_LEN {
            return Err(CorpusError::FieldTooLong);
        }
        if self.review_status == AnnotationReview::Rejected {
            return Err(CorpusError::InvalidAnnotation);
        }
        if !self.review_status.allows_mvk() {
            return Err(CorpusError::InvalidAnnotation);
        }
        if !self.redaction.satisfies(self.safety_class) {
            return Err(CorpusError::SensitiveData);
        }
        Ok(())
    }
}

/// One flattened corpus record matching the bundle-level JSONL schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusRecord<'a, const LABELS: usize = MAX_LABELS> {
    /// Stable record identifier.
    pub record_id: &'a str,
    /// Schema version. Defaults to `alani.corpus.v1`.
    pub schema_version: &'a str,
    /// Split assignment.
    pub split: CorpusSplit,
    /// Source metadata.
    pub source: CorpusSource<'a>,
    /// Task kind.
    pub task: TaskKind,
    /// Flattened input fields.
    pub input: CorpusInput<'a>,
    /// Flattened expected-output fields.
    pub expected: CorpusExpected<'a>,
    /// Labels.
    pub labels: CorpusLabels<'a, LABELS>,
    /// Annotations.
    pub annotations: CorpusAnnotations<'a>,
    /// Optional created-at timestamp.
    pub created_at: &'a str,
}

impl<'a, const LABELS: usize> CorpusRecord<'a, LABELS> {
    /// Creates a record with empty builder fields.
    pub const fn new(
        record_id: &'a str,
        split: CorpusSplit,
        source: CorpusSource<'a>,
        task: TaskKind,
    ) -> Self {
        Self {
            record_id,
            schema_version: CORPUS_SCHEMA_VERSION,
            split,
            source,
            task,
            input: CorpusInput::EMPTY,
            expected: CorpusExpected::EMPTY,
            labels: CorpusLabels::new(),
            annotations: CorpusAnnotations::EMPTY,
            created_at: "",
        }
    }

    /// Sets the schema version.
    pub const fn with_schema_version(mut self, schema_version: &'a str) -> Self {
        self.schema_version = schema_version;
        self
    }

    /// Sets input metadata.
    pub const fn with_input(mut self, input: CorpusInput<'a>) -> Self {
        self.input = input;
        self
    }

    /// Sets expected-output metadata.
    pub const fn with_expected(mut self, expected: CorpusExpected<'a>) -> Self {
        self.expected = expected;
        self
    }

    /// Sets labels.
    pub const fn with_labels(mut self, labels: CorpusLabels<'a, LABELS>) -> Self {
        self.labels = labels;
        self
    }

    /// Sets annotations.
    pub const fn with_annotations(mut self, annotations: CorpusAnnotations<'a>) -> Self {
        self.annotations = annotations;
        self
    }

    /// Sets created-at metadata.
    pub const fn with_created_at(mut self, created_at: &'a str) -> Self {
        self.created_at = created_at;
        self
    }

    /// Validates record metadata and nested fields.
    pub fn validate(self) -> CorpusResult<()> {
        if self.record_id.is_empty() || self.schema_version.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.record_id.len() > MAX_RECORD_ID_LEN {
            return Err(CorpusError::FieldTooLong);
        }
        if self.schema_version != CORPUS_SCHEMA_VERSION {
            return Err(CorpusError::InvalidSchema);
        }
        self.source.validate()?;
        self.input.validate()?;
        self.expected.validate()?;
        self.labels.validate()?;
        self.annotations.validate()?;
        if self.created_at.len() > MAX_ANNOTATION_VALUE_LEN {
            return Err(CorpusError::FieldTooLong);
        }
        Ok(())
    }
}

/// Supported corpus schema limits and release gates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CorpusSchema<'a> {
    /// Schema name.
    pub name: &'a str,
    /// Schema version.
    pub version: &'a str,
    /// Maximum label count per record.
    pub max_labels: usize,
    /// Whether provenance is required.
    pub requires_provenance: bool,
    /// Whether release-facing license review is required for non-synthetic data.
    pub requires_license_review: bool,
    /// Whether annotations must be release reviewed.
    pub requires_reviewed_annotations: bool,
}

impl<'a> CorpusSchema<'a> {
    /// Current schema contract.
    pub const CURRENT: Self = Self {
        name: "Alani Corpus Record",
        version: CORPUS_SCHEMA_VERSION,
        max_labels: MAX_LABELS,
        requires_provenance: true,
        requires_license_review: true,
        requires_reviewed_annotations: false,
    };

    /// Returns the current schema contract.
    pub const fn current() -> Self {
        Self::CURRENT
    }

    /// Validates schema metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.name.is_empty() || self.version.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.version != CORPUS_SCHEMA_VERSION {
            return Err(CorpusError::InvalidSchema);
        }
        if self.max_labels == 0 || self.max_labels > MAX_LABELS {
            return Err(CorpusError::InvalidSchema);
        }
        Ok(())
    }

    /// Validates a record against this schema contract.
    pub fn validate_record<const LABELS: usize>(
        self,
        record: CorpusRecord<'_, LABELS>,
    ) -> CorpusResult<()> {
        self.validate()?;
        if LABELS > self.max_labels {
            return Err(CorpusError::InvalidLabel);
        }
        if self.requires_provenance && record.source.provenance.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.requires_reviewed_annotations
            && !record.annotations.review_status.is_release_reviewed()
        {
            return Err(CorpusError::InvalidAnnotation);
        }
        record.validate()
    }
}

/// Current corpus schema contract.
pub const CORPUS_SCHEMA: CorpusSchema<'static> = CorpusSchema::CURRENT;

/// Built-in label taxonomy entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LabelDefinition<'a> {
    /// Label name.
    pub label: &'a str,
    /// Human-readable description.
    pub description: &'a str,
    /// Whether this label has security or authority impact.
    pub security_relevant: bool,
}

impl<'a> LabelDefinition<'a> {
    /// Creates a label definition.
    pub const fn new(label: &'a str, description: &'a str, security_relevant: bool) -> Self {
        Self {
            label,
            description,
            security_relevant,
        }
    }
}

/// Built-in labels from the draft taxonomy and sample records.
pub const BUILTIN_LABELS: [LabelDefinition<'static>; 13] = [
    LabelDefinition::new(
        "terminal",
        "User-facing terminal command or shell interaction.",
        false,
    ),
    LabelDefinition::new(
        "audit",
        "Audit log query, verification, or policy evidence.",
        true,
    ),
    LabelDefinition::new("query", "Read-only query or lookup behavior.", false),
    LabelDefinition::new("syscall", "Kernel syscall intent or trace.", true),
    LabelDefinition::new("memory", "Persistent or cognitive memory operation.", false),
    LabelDefinition::new("device", "Device discovery, operation, or error.", true),
    LabelDefinition::new(
        "cognition",
        "Model, inference, retrieval, or planner request.",
        true,
    ),
    LabelDefinition::new(
        "security",
        "Capability, authorization, attestation, or policy.",
        true,
    ),
    LabelDefinition::new(
        "scheduler",
        "Task scheduling, priority, deadline, or cancellation.",
        false,
    ),
    LabelDefinition::new(
        "repository",
        "Developer task mapped to Alani repositories.",
        false,
    ),
    LabelDefinition::new(
        "qa",
        "Test, benchmark, CI, release, or validation case.",
        false,
    ),
    LabelDefinition::new("allow", "Expected policy decision is allow.", true),
    LabelDefinition::new("deny", "Expected policy decision is deny.", true),
];

/// Label taxonomy descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LabelTaxonomy<'a> {
    /// Taxonomy version.
    pub version: &'a str,
    /// Built-in label definitions.
    pub labels: &'a [LabelDefinition<'a>],
    /// Whether security labels require two reviewers before release.
    pub security_labels_require_two_reviewers: bool,
    /// Minimum agreement basis points before adjudication.
    pub minimum_intent_agreement_bps: u16,
    /// Random QA sample basis points per batch.
    pub qa_sample_bps: u16,
}

impl<'a> LabelTaxonomy<'a> {
    /// Current label taxonomy.
    pub const CURRENT: Self = Self {
        version: LABEL_TAXONOMY_VERSION,
        labels: &BUILTIN_LABELS,
        security_labels_require_two_reviewers: true,
        minimum_intent_agreement_bps: 8_000,
        qa_sample_bps: 1_000,
    };

    /// Returns the current label taxonomy.
    pub const fn current() -> Self {
        Self::CURRENT
    }

    /// Validates taxonomy metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.version != LABEL_TAXONOMY_VERSION || self.labels.is_empty() {
            return Err(CorpusError::InvalidLabel);
        }
        if self.minimum_intent_agreement_bps > 10_000 || self.qa_sample_bps > 10_000 {
            return Err(CorpusError::InvalidLabel);
        }
        Ok(())
    }

    /// Returns a built-in label definition by name.
    pub fn find(self, label: &str) -> Option<LabelDefinition<'a>> {
        self.labels
            .iter()
            .copied()
            .find(|definition| definition.label == label)
    }
}

/// Current label taxonomy.
pub const LABEL_TAXONOMY: LabelTaxonomy<'static> = LabelTaxonomy::CURRENT;

/// Returns `true` when the label is present in the built-in taxonomy.
pub fn is_known_label(label: &str) -> bool {
    LABEL_TAXONOMY.find(label).is_some()
}
