use std::fmt;

#[derive(Debug, Clone)]
pub enum Outcome {
    Registered,
    Waitlisted,
    AlreadySelected,
    AlreadyRegistered,
    NoPriority,
    InstructorPermission,
    Closed,
    Failed(String),
}

impl Outcome {
    pub fn is_failure(&self) -> bool {
        matches!(self, Outcome::Failed(_))
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Outcome::Registered | Outcome::Waitlisted => "OK",
            Outcome::Failed(_) => "!!",
            _ => "--",
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Registered => write!(f, "registered"),
            Outcome::Waitlisted => write!(f, "waitlisted"),
            Outcome::AlreadySelected => write!(f, "already selected"),
            Outcome::AlreadyRegistered => write!(f, "already registered"),
            Outcome::NoPriority => write!(f, "not in current priority"),
            Outcome::InstructorPermission => write!(f, "instructor permission required"),
            Outcome::Closed => write!(f, "no open section"),
            Outcome::Failed(why) => write!(f, "FAILED: {why}"),
        }
    }
}
