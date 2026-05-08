//! Split labels, deterministic assignment, and fixed-capacity manifests.

use crate::schema::MAX_RECORD_ID_LEN;
use crate::{CorpusError, CorpusResult};

/// Basis-point denominator used for split ratios.
pub const BASIS_POINTS: u16 = 10_000;

/// Module boundary descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitDescriptor<'a> {
    /// Human-readable descriptor name.
    pub name: &'a str,
    /// Descriptor version.
    pub version: u32,
}

impl<'a> SplitDescriptor<'a> {
    /// Creates a split descriptor.
    pub const fn new(name: &'a str, version: u32) -> Self {
        Self { name, version }
    }
}

/// Corpus split labels from the JSONL schema.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorpusSplit {
    /// Training data.
    Train = 0,
    /// Validation data.
    Validation = 1,
    /// Test data.
    Test = 2,
    /// Reserved holdout data for future evaluation.
    Holdout = 3,
}

impl CorpusSplit {
    /// Stable split label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Validation => "validation",
            Self::Test => "test",
            Self::Holdout => "holdout",
        }
    }

    /// Returns `true` for non-training evaluation splits.
    pub const fn is_evaluation(self) -> bool {
        matches!(self, Self::Validation | Self::Test | Self::Holdout)
    }

    /// Parses a stable split label.
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "train" => Some(Self::Train),
            "validation" => Some(Self::Validation),
            "test" => Some(Self::Test),
            "holdout" => Some(Self::Holdout),
            _ => None,
        }
    }
}

/// Train/validation/test/holdout ratio in basis points.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SplitRatio {
    /// Training basis points.
    pub train_bps: u16,
    /// Validation basis points.
    pub validation_bps: u16,
    /// Test basis points.
    pub test_bps: u16,
    /// Holdout basis points.
    pub holdout_bps: u16,
}

impl SplitRatio {
    /// Ratio used by the bundled synthetic corpus: 70/15/15.
    pub const DEFAULT: Self = Self {
        train_bps: 7_000,
        validation_bps: 1_500,
        test_bps: 1_500,
        holdout_bps: 0,
    };

    /// Creates a ratio.
    pub const fn new(train_bps: u16, validation_bps: u16, test_bps: u16, holdout_bps: u16) -> Self {
        Self {
            train_bps,
            validation_bps,
            test_bps,
            holdout_bps,
        }
    }

    /// Validates the ratio.
    pub const fn validate(self) -> CorpusResult<()> {
        let total = self.train_bps as u32
            + self.validation_bps as u32
            + self.test_bps as u32
            + self.holdout_bps as u32;
        if total != BASIS_POINTS as u32 {
            return Err(CorpusError::InvalidSplit);
        }
        if self.train_bps == 0 || self.validation_bps == 0 || self.test_bps == 0 {
            return Err(CorpusError::InvalidSplit);
        }
        Ok(())
    }

    /// Returns the split for a position represented in basis points.
    pub const fn split_for_bps(self, position_bps: u16) -> CorpusSplit {
        let validation_start = self.train_bps;
        let test_start = validation_start + self.validation_bps;
        let holdout_start = test_start + self.test_bps;

        if position_bps < validation_start {
            CorpusSplit::Train
        } else if position_bps < test_start {
            CorpusSplit::Validation
        } else if position_bps < holdout_start {
            CorpusSplit::Test
        } else {
            CorpusSplit::Holdout
        }
    }
}

impl Default for SplitRatio {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Deterministic split selector using only index, total, and ratio.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeterministicSplitter {
    /// Split ratio.
    pub ratio: SplitRatio,
}

impl DeterministicSplitter {
    /// Creates a deterministic splitter.
    pub const fn new(ratio: SplitRatio) -> Self {
        Self { ratio }
    }

    /// Assigns an item by zero-based index and total count.
    pub fn assign(self, index: usize, total: usize) -> CorpusResult<CorpusSplit> {
        self.ratio.validate()?;
        if total == 0 || index >= total {
            return Err(CorpusError::InvalidSplit);
        }
        let position = ((index as u128 * BASIS_POINTS as u128) / total as u128) as u16;
        Ok(self.ratio.split_for_bps(position))
    }
}

impl Default for DeterministicSplitter {
    fn default() -> Self {
        Self::new(SplitRatio::DEFAULT)
    }
}

/// One manifest assignment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SplitAssignment<'a> {
    /// Corpus record identifier.
    pub record_id: &'a str,
    /// Assigned split.
    pub split: CorpusSplit,
    /// Optional sampling weight in basis points.
    pub weight_bps: u16,
}

impl<'a> SplitAssignment<'a> {
    /// Creates one split assignment.
    pub const fn new(record_id: &'a str, split: CorpusSplit) -> Self {
        Self {
            record_id,
            split,
            weight_bps: BASIS_POINTS,
        }
    }

    /// Sets a sampling weight.
    pub const fn with_weight_bps(mut self, weight_bps: u16) -> Self {
        self.weight_bps = weight_bps;
        self
    }

    /// Validates an assignment.
    pub fn validate(self) -> CorpusResult<()> {
        if self.record_id.is_empty() {
            return Err(CorpusError::MissingField);
        }
        if self.record_id.len() > MAX_RECORD_ID_LEN {
            return Err(CorpusError::FieldTooLong);
        }
        if self.weight_bps == 0 || self.weight_bps > BASIS_POINTS {
            return Err(CorpusError::InvalidSplit);
        }
        Ok(())
    }
}

/// Split counts for a manifest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SplitSummary {
    /// Training assignments.
    pub train: usize,
    /// Validation assignments.
    pub validation: usize,
    /// Test assignments.
    pub test: usize,
    /// Holdout assignments.
    pub holdout: usize,
}

impl SplitSummary {
    /// Empty summary.
    pub const EMPTY: Self = Self {
        train: 0,
        validation: 0,
        test: 0,
        holdout: 0,
    };

    /// Total assignments.
    pub const fn total(self) -> usize {
        self.train + self.validation + self.test + self.holdout
    }
}

/// Fixed-capacity split manifest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SplitManifest<'a, const N: usize> {
    /// Manifest name.
    pub name: &'a str,
    /// Expected split ratio.
    pub ratio: SplitRatio,
    /// Creation timestamp or release evidence pointer.
    pub created_at: &'a str,
    assignments: [Option<SplitAssignment<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> SplitManifest<'a, N> {
    /// Creates an empty split manifest.
    pub const fn new(name: &'a str, ratio: SplitRatio, created_at: &'a str) -> Self {
        Self {
            name,
            ratio,
            created_at,
            assignments: [None; N],
            len: 0,
        }
    }

    /// Adds one assignment.
    pub fn push(&mut self, assignment: SplitAssignment<'a>) -> CorpusResult<()> {
        if self.len >= N {
            return Err(CorpusError::CapacityExceeded);
        }
        assignment.validate()?;
        if self.contains_record(assignment.record_id) {
            return Err(CorpusError::DuplicateRecord);
        }
        self.assignments[self.len] = Some(assignment);
        self.len += 1;
        Ok(())
    }

    /// Returns assignment count.
    pub const fn len(self) -> usize {
        self.len
    }

    /// Returns `true` when the manifest is empty.
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Returns an assignment by index.
    pub const fn assignment(self, index: usize) -> Option<SplitAssignment<'a>> {
        if index >= self.len {
            return None;
        }
        self.assignments[index]
    }

    /// Returns `true` when a record is already assigned.
    pub fn contains_record(self, record_id: &str) -> bool {
        let mut index = 0;
        while index < self.len {
            if self.assignments[index].is_some_and(|assignment| assignment.record_id == record_id) {
                return true;
            }
            index += 1;
        }
        false
    }

    /// Counts records by split.
    pub fn count(self, split: CorpusSplit) -> usize {
        let mut count = 0;
        let mut index = 0;
        while index < self.len {
            if self.assignments[index].is_some_and(|assignment| assignment.split == split) {
                count += 1;
            }
            index += 1;
        }
        count
    }

    /// Summarizes records by split.
    pub fn summary(self) -> SplitSummary {
        SplitSummary {
            train: self.count(CorpusSplit::Train),
            validation: self.count(CorpusSplit::Validation),
            test: self.count(CorpusSplit::Test),
            holdout: self.count(CorpusSplit::Holdout),
        }
    }

    /// Validates manifest metadata and assignments.
    pub fn validate(self) -> CorpusResult<()> {
        if self.name.is_empty() {
            return Err(CorpusError::MissingField);
        }
        self.ratio.validate()?;
        if self.len == 0 {
            return Err(CorpusError::InvalidSplit);
        }
        let mut index = 0;
        while index < self.len {
            let Some(assignment) = self.assignments[index] else {
                return Err(CorpusError::Internal);
            };
            assignment.validate()?;
            index += 1;
        }
        Ok(())
    }
}
