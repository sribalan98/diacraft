//! What a shape does: the roles of the Select by Type dialog's heading ("shapes, connectors or containers", Q6 of the spec).

/// What a shape does: the roles of the Select by Type dialog's heading ("shapes, connectors or containers", Q6 of the spec).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Connector,
    Container,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Connector, Role::Container];

    pub const fn word(self) -> &'static str {
        match self {
            Role::Connector => "connector",
            Role::Container => "container",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Role::Connector => "Connectors",
            Role::Container => "Containers",
        }
    }

    pub fn from_word(word: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.word().eq_ignore_ascii_case(word.trim()))
    }
}
