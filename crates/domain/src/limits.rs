use crate::policy::{Unit, seconds};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fixed {
    pub name: &'static str,
    pub value: usize,
    pub unit: Unit,
    pub meaning: &'static str,
}

impl Fixed {
    #[must_use]
    pub fn seconds(&self) -> i64 {
        seconds(self.value)
    }
}

pub const TIDIED: Fixed = Fixed {
    name: "tidied",
    value: 20,
    unit: Unit::Count,
    meaning: "nodes one tidy run may change",
};

pub const SUMMARY_AFTER: Fixed = Fixed {
    name: "summary_after",
    value: 10,
    unit: Unit::Count,
    meaning: "nodes an area gains after its summary before the tidy role writes a new one",
};

pub const IDLE_SECONDS: Fixed = Fixed {
    name: "idle_seconds",
    value: 86_400,
    unit: Unit::Seconds,
    meaning: "time an open task or an agent may lie untouched before it is called idle",
};

pub const LONG_SECONDS: Fixed = Fixed {
    name: "long_seconds",
    value: 7_200,
    unit: Unit::Seconds,
    meaning: "time a claim may be held before it is called long",
};

pub const PLAN_SECONDS: Fixed = Fixed {
    name: "plan_seconds",
    value: 600,
    unit: Unit::Seconds,
    meaning: "time a planning round holds the planner's lease",
};

pub const PROOF_SECONDS: Fixed = Fixed {
    name: "proof_seconds",
    value: 60,
    unit: Unit::Seconds,
    meaning: "time between two runs of a goal's check",
};

pub const FIXED: [Fixed; 6] = [
    TIDIED,
    SUMMARY_AFTER,
    IDLE_SECONDS,
    LONG_SECONDS,
    PLAN_SECONDS,
    PROOF_SECONDS,
];
