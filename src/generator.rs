//! Deterministic synthetic fixture contracts.

use crate::schema::{
    AnnotationReview, CorpusAnnotations, CorpusExpected, CorpusInput, CorpusLabels, CorpusRecord,
    CorpusSource, Priority, RedactionState, SafetyClass, SourceKind, TaskKind,
};
use crate::splits::{CorpusSplit, DeterministicSplitter, SplitRatio};
use crate::{CorpusError, CorpusResult};

/// Generator path named by the specification bundle.
pub const GENERATOR_NAME: &str = "corpus/scripts/generate_synthetic_corpus.py";

/// Synthetic corpus draft license string from bundled samples.
pub const SYNTHETIC_LICENSE: &str = "Alani synthetic corpus draft - review before publication";

/// Synthetic corpus provenance string from bundled samples.
pub const SYNTHETIC_PROVENANCE: &str =
    "Deterministic synthetic examples generated from specification templates.";

/// Module boundary descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratorDescriptor<'a> {
    /// Human-readable descriptor name.
    pub name: &'a str,
    /// Descriptor version.
    pub version: u32,
}

impl<'a> GeneratorDescriptor<'a> {
    /// Creates a generator descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}

/// Synthetic generation configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GenerationConfig {
    /// Source metadata used for generated records.
    pub source: CorpusSource<'static>,
    /// Split ratio.
    pub ratio: SplitRatio,
    /// Requested record count.
    pub count: usize,
    /// Deterministic seed.
    pub seed: u64,
    /// Created-at timestamp.
    pub created_at: &'static str,
}

impl GenerationConfig {
    /// Creates a generation configuration.
    pub const fn new(
        source: CorpusSource<'static>,
        ratio: SplitRatio,
        count: usize,
        seed: u64,
        created_at: &'static str,
    ) -> Self {
        Self {
            source,
            ratio,
            count,
            seed,
            created_at,
        }
    }

    /// Current deterministic MVK generation configuration.
    pub const fn synthetic_mvk(count: usize, seed: u64, created_at: &'static str) -> Self {
        Self::new(
            CorpusSource::synthetic(SYNTHETIC_LICENSE, GENERATOR_NAME, SYNTHETIC_PROVENANCE),
            SplitRatio::DEFAULT,
            count,
            seed,
            created_at,
        )
    }

    /// Validates generation configuration.
    pub fn validate(self) -> CorpusResult<()> {
        if self.count == 0 {
            return Err(CorpusError::InvalidGeneration);
        }
        if self.source.kind != SourceKind::Synthetic && self.source.kind != SourceKind::Simulation {
            return Err(CorpusError::InvalidGeneration);
        }
        self.source.validate()?;
        self.ratio.validate()?;
        Ok(())
    }
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self::synthetic_mvk(DEFAULT_SYNTHETIC_FIXTURES.len(), 42, "2026-04-30T21:27:04Z")
    }
}

/// One static fixture template that can be materialized as a corpus record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SyntheticFixture<'a> {
    /// Stable fixture record identifier.
    pub record_id: &'a str,
    /// Split used by the bundled sample data.
    pub split: CorpusSplit,
    /// Task kind.
    pub task: TaskKind,
    /// Input text.
    pub input_text: &'a str,
    /// Context component label.
    pub component: &'a str,
    /// Principal label.
    pub principal: &'a str,
    /// Trace identifier.
    pub trace_id: &'a str,
    /// Expected action or operation.
    pub expected_action: &'a str,
    /// Expected payload summary.
    pub expected_payload: &'a str,
    /// Up to three taxonomy labels.
    pub labels: [&'a str; 3],
    /// Number of active labels.
    pub label_count: usize,
    /// Intent annotation.
    pub intent: &'a str,
    /// Safety classification.
    pub safety_class: SafetyClass,
    /// Priority.
    pub priority: Priority,
    /// Whether a capability is required.
    pub requires_capability: bool,
    /// Redaction state.
    pub redaction: RedactionState,
}

impl<'a> SyntheticFixture<'a> {
    /// Validates fixture metadata.
    pub fn validate(self) -> CorpusResult<()> {
        if self.record_id.is_empty()
            || self.input_text.is_empty()
            || self.expected_action.is_empty()
            || self.intent.is_empty()
        {
            return Err(CorpusError::MissingField);
        }
        if self.label_count == 0 || self.label_count > self.labels.len() {
            return Err(CorpusError::InvalidLabel);
        }
        if !self.redaction.satisfies(self.safety_class) {
            return Err(CorpusError::SensitiveData);
        }
        Ok(())
    }

    /// Materializes this fixture as a validated corpus record.
    pub fn to_record(self, config: GenerationConfig) -> CorpusResult<CorpusRecord<'a, 3>> {
        self.validate()?;
        config.validate()?;

        let mut labels = CorpusLabels::<3>::new();
        let mut index = 0;
        while index < self.label_count {
            labels.push(self.labels[index])?;
            index += 1;
        }

        let record = CorpusRecord::new(self.record_id, self.split, config.source, self.task)
            .with_input(CorpusInput::new(
                self.input_text,
                self.component,
                self.principal,
                self.trace_id,
            ))
            .with_expected(CorpusExpected::new(
                self.expected_action,
                self.expected_payload,
            ))
            .with_labels(labels)
            .with_annotations(CorpusAnnotations::new(
                self.intent,
                self.safety_class,
                self.priority,
                self.requires_capability,
                AnnotationReview::SyntheticSeeded,
                self.redaction,
            ))
            .with_created_at(config.created_at);
        record.validate()?;
        Ok(record)
    }
}

/// Built-in deterministic fixtures derived from the bundle samples.
pub const DEFAULT_SYNTHETIC_FIXTURES: [SyntheticFixture<'static>; 7] = [
    SyntheticFixture {
        record_id: "alani-synth-000001",
        split: CorpusSplit::Train,
        task: TaskKind::TerminalCommand,
        input_text: "Show the last five audit denials.",
        component: "kernel",
        principal: "task:runtime-init",
        trace_id: "trc-0001",
        expected_action: "audit.query",
        expected_payload: "decision=deny limit=5",
        labels: ["audit", "query", "terminal"],
        label_count: 3,
        intent: "terminal_command",
        safety_class: SafetyClass::SensitiveMetadata,
        priority: Priority::Normal,
        requires_capability: true,
        redaction: RedactionState::SensitiveRedacted,
    },
    SyntheticFixture {
        record_id: "alani-synth-000002",
        split: CorpusSplit::Train,
        task: TaskKind::SyscallTrace,
        input_text: "task runtime-init called sys_info",
        component: "runtime",
        principal: "agent:hello",
        trace_id: "trc-0002",
        expected_action: "sys_info",
        expected_payload: "status=ok",
        labels: ["audit", "syscall", ""],
        label_count: 2,
        intent: "syscall_trace",
        safety_class: SafetyClass::Public,
        priority: Priority::High,
        requires_capability: true,
        redaction: RedactionState::Public,
    },
    SyntheticFixture {
        record_id: "alani-synth-000003",
        split: CorpusSplit::Train,
        task: TaskKind::PolicyCase,
        input_text: "Agent requests model mock-default with cognition.infer capability.",
        component: "audit",
        principal: "task:runtime-init",
        trace_id: "trc-0003",
        expected_action: "policy.allow",
        expected_payload: "capability=cognition.infer",
        labels: ["allow", "cognition", "security"],
        label_count: 3,
        intent: "policy_case",
        safety_class: SafetyClass::Public,
        priority: Priority::High,
        requires_capability: true,
        redaction: RedactionState::Public,
    },
    SyntheticFixture {
        record_id: "alani-synth-000004",
        split: CorpusSplit::Train,
        task: TaskKind::MemoryRecord,
        input_text: "Store fact: mock-model supports deterministic responses.",
        component: "kernel",
        principal: "service:cognition",
        trace_id: "trc-0004",
        expected_action: "memory.put",
        expected_payload: "key=model/mock-default/capability",
        labels: ["cognition", "memory", ""],
        label_count: 2,
        intent: "memory_record",
        safety_class: SafetyClass::Public,
        priority: Priority::Low,
        requires_capability: true,
        redaction: RedactionState::Public,
    },
    SyntheticFixture {
        record_id: "alani-synth-000005",
        split: CorpusSplit::Train,
        task: TaskKind::DeviceEvent,
        input_text: "Mock console device registered.",
        component: "runtime",
        principal: "agent:hello",
        trace_id: "trc-0005",
        expected_action: "device.register",
        expected_payload: "device_class=console",
        labels: ["allow", "device", ""],
        label_count: 2,
        intent: "device_event",
        safety_class: SafetyClass::SensitiveMetadata,
        priority: Priority::High,
        requires_capability: true,
        redaction: RedactionState::SensitiveRedacted,
    },
    SyntheticFixture {
        record_id: "alani-synth-000116",
        split: CorpusSplit::Validation,
        task: TaskKind::RepositoryTask,
        input_text: "Add terminal command for trace display.",
        component: "kernel",
        principal: "operator:dev",
        trace_id: "trc-0005",
        expected_action: "repository.update",
        expected_payload: "doc=40 repo=alani-terminal",
        labels: ["audit", "repository", "terminal"],
        label_count: 3,
        intent: "repository_task",
        safety_class: SafetyClass::Internal,
        priority: Priority::Low,
        requires_capability: true,
        redaction: RedactionState::Operational,
    },
    SyntheticFixture {
        record_id: "alani-synth-000140",
        split: CorpusSplit::Test,
        task: TaskKind::QaCase,
        input_text: "Benchmark report records syscall latency units.",
        component: "audit",
        principal: "agent:hello",
        trace_id: "trc-0029",
        expected_action: "benchmark.schema",
        expected_payload: "expected=pass",
        labels: ["qa", "syscall", ""],
        label_count: 2,
        intent: "qa_case",
        safety_class: SafetyClass::Internal,
        priority: Priority::Low,
        requires_capability: false,
        redaction: RedactionState::Operational,
    },
];

/// Deterministic generation plan for an ordinal in a generated batch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GeneratedPlan<'a> {
    /// Zero-based ordinal.
    pub index: usize,
    /// Total requested records.
    pub total: usize,
    /// Selected fixture template.
    pub fixture: SyntheticFixture<'a>,
    /// Deterministic split assignment for the ordinal.
    pub split: CorpusSplit,
}

impl<'a> GeneratedPlan<'a> {
    /// Returns `true` when the selected split differs from the fixture seed split.
    pub const fn overrides_fixture_split(self) -> bool {
        self.split as u8 != self.fixture.split as u8
    }
}

/// Deterministic fixture selector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SyntheticGenerator {
    /// Generation configuration.
    pub config: GenerationConfig,
}

impl SyntheticGenerator {
    /// Creates a deterministic generator.
    pub const fn new(config: GenerationConfig) -> Self {
        Self { config }
    }

    /// Selects a fixture for a generated ordinal.
    pub fn fixture_at(self, index: usize) -> CorpusResult<SyntheticFixture<'static>> {
        self.config.validate()?;
        if index >= self.config.count {
            return Err(CorpusError::InvalidGeneration);
        }
        let fixture_index = (self.config.seed.wrapping_add(index as u64)
            % DEFAULT_SYNTHETIC_FIXTURES.len() as u64) as usize;
        Ok(DEFAULT_SYNTHETIC_FIXTURES[fixture_index])
    }

    /// Returns the deterministic generation plan for an ordinal.
    pub fn plan_at(self, index: usize) -> CorpusResult<GeneratedPlan<'static>> {
        let fixture = self.fixture_at(index)?;
        let split =
            DeterministicSplitter::new(self.config.ratio).assign(index, self.config.count)?;
        Ok(GeneratedPlan {
            index,
            total: self.config.count,
            fixture,
            split,
        })
    }

    /// Materializes one built-in fixture by fixture index.
    pub fn materialize_fixture(
        self,
        fixture_index: usize,
    ) -> CorpusResult<CorpusRecord<'static, 3>> {
        self.config.validate()?;
        let Some(fixture) = DEFAULT_SYNTHETIC_FIXTURES.get(fixture_index).copied() else {
            return Err(CorpusError::InvalidGeneration);
        };
        fixture.to_record(self.config)
    }
}

impl Default for SyntheticGenerator {
    fn default() -> Self {
        Self::new(GenerationConfig::default())
    }
}
