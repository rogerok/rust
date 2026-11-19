pub enum Connection {
    Idle,
    Connecting,
    Connected { address: String },
    Disconnected { reason: String },
}

impl Connection {
    pub fn status(&self) -> String {
        match self {
            Connection::Idle => String::from("Idle"),
            Connection::Connecting => String::from("Connecting"),
            Connection::Connected { address } => address.clone(),
            Connection::Disconnected { reason } => reason.clone(),
        }
    }
}
