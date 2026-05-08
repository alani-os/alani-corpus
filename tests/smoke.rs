use alani_corpus::{
    corpus_catalog, AnnotationReview, ComponentStatus, CorpusAnnotations, CorpusError,
    CorpusExpected, CorpusInput, CorpusLabels, CorpusRecord, CorpusSchema, CorpusSource,
    CorpusSplit, CorpusValidator, DeterministicSplitter, GenerationConfig, LicenseState, Priority,
    RedactionState, SafetyClass, SourceKind, SplitAssignment, SplitManifest, SplitRatio,
    SyntheticGenerator, TaskKind, ValidationCode, ValidationReport, CORPUS_CATALOG,
    CORPUS_FEATURE_GENERATOR, CORPUS_KNOWN_FEATURES, DEFAULT_SYNTHETIC_FIXTURES, LABEL_TAXONOMY,
};

fn valid_record() -> CorpusRecord<'static, 3> {
    DEFAULT_SYNTHETIC_FIXTURES[0]
        .to_record(GenerationConfig::default())
        .unwrap()
}

fn valid_labels() -> CorpusLabels<'static, 3> {
    CorpusLabels::from_slice(&["audit", "query", "terminal"]).unwrap()
}

fn record_with_source(source: CorpusSource<'static>) -> CorpusRecord<'static, 3> {
    CorpusRecord::new(
        "alani-open-000001",
        CorpusSplit::Train,
        source,
        TaskKind::TerminalCommand,
    )
    .with_input(CorpusInput::new(
        "Show the last five audit denials.",
        "kernel",
        "agent:hello",
        "trc-test",
    ))
    .with_expected(CorpusExpected::new("audit.query", "decision=deny limit=5"))
    .with_labels(valid_labels())
    .with_annotations(CorpusAnnotations::new(
        "terminal_command",
        SafetyClass::Internal,
        Priority::Normal,
        true,
        AnnotationReview::Reviewed,
        RedactionState::Operational,
    ))
}

fn has_code<const N: usize>(report: ValidationReport<'_, N>, code: ValidationCode) -> bool {
    let mut index = 0;
    while index < report.len() {
        if report.issue(index).is_some_and(|issue| issue.code == code) {
            return true;
        }
        index += 1;
    }
    false
}

#[test]
fn repository_identity_and_catalog_are_stable() {
    let info = alani_corpus::component_info();

    assert_eq!(alani_corpus::repository_name(), "alani-corpus");
    assert_eq!(info.repository, "alani-corpus");
    assert_eq!(info.status, ComponentStatus::Experimental);
    assert_eq!(
        alani_corpus::module_names(),
        &["schema", "validator", "splits", "generator"]
    );
    assert_eq!(corpus_catalog(), CORPUS_CATALOG);
    assert_eq!(corpus_catalog().validate(), Ok(()));
    assert_eq!(
        corpus_catalog().features & CORPUS_FEATURE_GENERATOR,
        CORPUS_FEATURE_GENERATOR
    );
    assert_eq!(CORPUS_KNOWN_FEATURES & !corpus_catalog().features, 0);
}

#[test]
fn schema_taxonomy_and_records_validate_expected_fields() {
    let record = valid_record();

    assert_eq!(CorpusSchema::current().validate_record(record), Ok(()));
    assert_eq!(LABEL_TAXONOMY.validate(), Ok(()));
    assert!(alani_corpus::is_known_label("terminal"));
    assert!(!alani_corpus::is_known_label("unknown-label"));
    assert!(record.labels.all_known());
    assert_eq!(record.source.kind.label(), "synthetic");
    assert_eq!(
        record.annotations.safety_class.label(),
        "sensitive-metadata"
    );

    let invalid_schema = record.with_schema_version("alani.corpus.v0");
    assert_eq!(invalid_schema.validate(), Err(CorpusError::InvalidSchema));

    let mut labels = CorpusLabels::<3>::new();
    assert_eq!(labels.push("audit"), Ok(()));
    assert_eq!(labels.push("audit"), Err(CorpusError::DuplicateLabel));
}

#[test]
fn validator_reports_license_and_redaction_failures() {
    let unreviewed_source = CorpusSource::new(
        SourceKind::Open,
        "example-license",
        "importer",
        "fixture",
        LicenseState::NeedsReview,
    );
    let unreviewed = record_with_source(unreviewed_source);
    let report = CorpusValidator::mvk()
        .validate_record::<3, 8>(unreviewed)
        .unwrap();

    assert!(!report.is_valid());
    assert!(has_code(report, ValidationCode::LicenseReview));
    assert_eq!(report.into_result(), Err(CorpusError::ValidationFailed));

    let sensitive = valid_record().with_annotations(CorpusAnnotations::new(
        "terminal_command",
        SafetyClass::SensitiveMetadata,
        Priority::High,
        true,
        AnnotationReview::SyntheticSeeded,
        RedactionState::Unredacted,
    ));
    let report = CorpusValidator::mvk()
        .validate_record::<3, 8>(sensitive)
        .unwrap();

    assert!(!report.is_valid());
    assert!(has_code(report, ValidationCode::SensitiveUnredacted));
    assert!(CorpusError::LicenseProhibited.is_security_relevant());
}

#[test]
fn split_ratios_assignments_and_manifests_are_deterministic() {
    let ratio = SplitRatio::DEFAULT;
    let splitter = DeterministicSplitter::new(ratio);
    let mut manifest = SplitManifest::<4>::new("synthetic", ratio, "2026-04-30T21:27:04Z");

    assert_eq!(ratio.validate(), Ok(()));
    assert_eq!(splitter.assign(0, 100), Ok(CorpusSplit::Train));
    assert_eq!(splitter.assign(70, 100), Ok(CorpusSplit::Validation));
    assert_eq!(splitter.assign(85, 100), Ok(CorpusSplit::Test));
    assert_eq!(splitter.assign(100, 100), Err(CorpusError::InvalidSplit));

    assert_eq!(
        manifest.push(SplitAssignment::new(
            "alani-synth-000001",
            CorpusSplit::Train
        )),
        Ok(())
    );
    assert_eq!(
        manifest.push(SplitAssignment::new(
            "alani-synth-000113",
            CorpusSplit::Validation
        )),
        Ok(())
    );
    assert_eq!(
        manifest.push(SplitAssignment::new(
            "alani-synth-000137",
            CorpusSplit::Test
        )),
        Ok(())
    );
    assert_eq!(
        manifest.push(SplitAssignment::new(
            "alani-synth-000001",
            CorpusSplit::Test
        )),
        Err(CorpusError::DuplicateRecord)
    );
    assert_eq!(manifest.validate(), Ok(()));
    assert_eq!(manifest.summary().total(), 3);
    assert_eq!(manifest.count(CorpusSplit::Validation), 1);
}

#[test]
fn synthetic_generator_materializes_bundled_fixtures() {
    let config = GenerationConfig::default();
    let generator = SyntheticGenerator::new(config);
    let record = generator.materialize_fixture(0).unwrap();
    let plan = generator.plan_at(6).unwrap();

    assert_eq!(config.validate(), Ok(()));
    assert_eq!(record.validate(), Ok(()));
    assert_eq!(record.record_id, "alani-synth-000001");
    assert_eq!(record.source.generator, alani_corpus::GENERATOR_NAME);
    assert_eq!(plan.index, 6);
    assert_eq!(plan.total, DEFAULT_SYNTHETIC_FIXTURES.len());
    assert_eq!(plan.split, CorpusSplit::Test);
    assert_eq!(
        generator.materialize_fixture(DEFAULT_SYNTHETIC_FIXTURES.len()),
        Err(CorpusError::InvalidGeneration)
    );
}

#[test]
fn batch_validation_detects_duplicates() {
    let record = valid_record();
    let records = [record, record];
    let report = CorpusValidator::mvk()
        .validate_records::<2, 3, 16>(&records)
        .unwrap();

    assert!(!report.is_valid());
    assert!(has_code(report, ValidationCode::DuplicateRecord));
}

#[test]
fn release_validation_requires_human_review() {
    let record = valid_record();
    let report = CorpusValidator::release()
        .validate_record::<3, 8>(record)
        .unwrap();

    assert!(!report.is_valid());
    assert!(has_code(report, ValidationCode::InvalidAnnotation));
    assert_eq!(
        CorpusSource::new(
            SourceKind::Internal,
            "restricted",
            "importer",
            "provenance",
            LicenseState::Restricted,
        )
        .validate(),
        Err(CorpusError::InvalidLicense)
    );
}
