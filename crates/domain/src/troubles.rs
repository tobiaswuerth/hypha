use crate::render::lists::number;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trouble {
    Deadlock,
    Marked,
    Stuck,
    Unmet,
    Unproven,
    Unverified,
    SelfVerified,
    Contradicted,
    Stale,
    Long,
    Settled,
    Untested,
    Behind,
    Idle,
}

pub const TROUBLES: [Trouble; 14] = [
    Trouble::Deadlock,
    Trouble::Marked,
    Trouble::Stuck,
    Trouble::Unmet,
    Trouble::Unproven,
    Trouble::Unverified,
    Trouble::SelfVerified,
    Trouble::Contradicted,
    Trouble::Stale,
    Trouble::Long,
    Trouble::Settled,
    Trouble::Untested,
    Trouble::Behind,
    Trouble::Idle,
];

impl Trouble {
    #[must_use]
    pub const fn handled(self) -> bool {
        matches!(self, Self::Settled | Self::Untested | Self::Behind | Self::Idle)
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Deadlock => "DEADLOCK",
            Self::Marked => "MARKED",
            Self::Stuck => "STUCK",
            Self::Unmet => "UNMET",
            Self::Unproven => "EVIDENCE",
            Self::Unverified => "VERIFY",
            Self::SelfVerified => "OWN TEST",
            Self::Contradicted => "CONTRADICT",
            Self::Stale => "STALE",
            Self::Long => "SPLIT",
            Self::Settled => "SETTLED",
            Self::Untested => "UNTESTED",
            Self::Behind => "SUMMARY",
            Self::Idle => "IDLE",
        }
    }

    #[must_use]
    pub fn counted(self, count: usize) -> String {
        let (one, many) = match self {
            Self::Deadlock => (
                "deadlock of tasks that wait on each other",
                "deadlocks of tasks that wait on each other",
            ),
            Self::Marked => ("node marked for review", "nodes marked for review"),
            Self::Stuck => (
                "task stuck after its runs and a planning round",
                "tasks stuck after their runs and a planning round",
            ),
            Self::Unmet => (
                "goal with all its tasks settled that two planning rounds left unmet",
                "goals with all their tasks settled that two planning rounds left unmet",
            ),
            Self::Unproven => ("finding without evidence", "findings without evidence"),
            Self::Unverified => (
                "finding of a done task not verified",
                "findings of done tasks not verified",
            ),
            Self::SelfVerified => (
                "finding verified by its author's test",
                "findings verified by their author's test",
            ),
            Self::Contradicted => ("node both supported and opposed", "nodes both supported and opposed"),
            Self::Stale => ("stale claim", "stale claims"),
            Self::Long => ("claim held over 2 h", "claims held over 2 h"),
            Self::Settled => (
                "open goal with all its tasks settled",
                "open goals with all their tasks settled",
            ),
            Self::Untested => ("hypothesis nothing tests", "hypotheses nothing tests"),
            Self::Behind => ("area behind its summary", "areas behind their summary"),
            Self::Idle => ("ready task nobody took for a day", "ready tasks nobody took for a day"),
        };
        number(count, one, many)
    }
}
