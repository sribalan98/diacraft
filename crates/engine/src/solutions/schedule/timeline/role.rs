//! What a master is to a timeline.

/// What a master is to a timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Timeline,
    Expanded,
    Milestone,
    SyncMilestone,
    Interval,
    SyncInterval,
    Today,
    Elapsed,
}

impl Role {
    pub(crate) fn of(id: &str) -> Option<Role> {
        let kind = id.strip_prefix("timeline.")?;
        Some(match kind {
            "expanded-timeline" => Role::Expanded,
            "synchronized-milestone" => Role::SyncMilestone,
            "synchronized-interval" => Role::SyncInterval,
            "today-marker" => Role::Today,
            "elapsed-time" => Role::Elapsed,
            _ if kind.ends_with("-timeline") => Role::Timeline,
            _ if kind.ends_with("-milestone") => Role::Milestone,
            _ if kind.contains("-interval") => Role::Interval,
            _ => return None,
        })
    }

    pub(super) fn is_timeline(self) -> bool {
        matches!(self, Role::Timeline | Role::Expanded)
    }

    pub(super) fn is_milestone(self) -> bool {
        matches!(self, Role::Milestone | Role::SyncMilestone)
    }

    pub(super) fn is_interval(self) -> bool {
        matches!(self, Role::Interval | Role::SyncInterval)
    }
}

/// The word of a role, as the dialog's kind.
pub(crate) fn role_word(role: Role) -> &'static str {
    match role {
        Role::Timeline | Role::Expanded => "timeline",
        Role::Milestone | Role::SyncMilestone => "milestone",
        Role::Interval | Role::SyncInterval => "interval",
        Role::Today => "today_marker",
        Role::Elapsed => "elapsed_time",
    }
}
