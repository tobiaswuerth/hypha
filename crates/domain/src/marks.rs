use crate::statuses::Status;

#[must_use]
pub const fn gone(status: Status) -> bool {
    matches!(status, Status::Retracted | Status::Superseded | Status::Dropped)
}
