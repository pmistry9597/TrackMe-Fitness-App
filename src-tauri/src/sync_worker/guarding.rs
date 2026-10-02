use tokio::sync::{Mutex, Notify};

// Prevent race between anything deleting appstate/data_store and sync worker
//    notably the signout which clears data
pub struct SyncGuard(pub Mutex<()>);

// Trigger sync cycle to occur earlier
pub struct TriggerSyncCycle(pub Notify);

// If an action needs to wait for a sync cycle to complete
pub struct SyncCycleCompleted(pub Notify);
impl SyncCycleCompleted {
    pub fn notify_guard(&self) -> NotifySyncCompleteGuard<'_> {
        NotifySyncCompleteGuard { trigger: self }
    }
}
pub struct NotifySyncCompleteGuard<'t> {
    trigger: &'t SyncCycleCompleted,
}
impl<'t> Drop for NotifySyncCompleteGuard<'t> {
    fn drop(&mut self) {
        self.trigger.0.notify_waiters();
    }
}