//! How the list is ordered: by the data sets' tabs, or by name (the heading Data Source).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Order {
    #[default]
    Tabs,
    Name,
    NameBackwards,
}

impl Order {
    pub(super) fn next(self) -> Order {
        match self {
            Order::Tabs => Order::Name,
            Order::Name => Order::NameBackwards,
            Order::NameBackwards => Order::Tabs,
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Order::Tabs => "tabs",
            Order::Name => "name",
            Order::NameBackwards => "name_backwards",
        }
    }
}
