use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

type Listener = Arc<dyn Fn() -> bool + Send + Sync>;

#[derive(Default)]
pub struct Observers {
    next: AtomicU64,
    listeners: Mutex<Vec<(u64, Listener)>>,
}

impl Observers {
    pub fn subscribe(&self, listener: impl Fn() + Send + Sync + 'static) -> u64 {
        self.subscribe_while(move || {
            listener();
            true
        })
    }

    pub fn subscribe_while(&self, listener: impl Fn() -> bool + Send + Sync + 'static) -> u64 {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.listeners.lock().unwrap().push((id, Arc::new(listener)));
        id
    }

    pub fn unsubscribe(&self, id: u64) {
        self.listeners.lock().unwrap().retain(|(existing, _)| *existing != id);
    }

    pub fn notify(&self) {
        let listeners: Vec<(u64, Listener)> = self.listeners.lock().unwrap().clone();
        let finished: Vec<u64> = listeners
            .into_iter()
            .filter(|(_, listener)| !listener())
            .map(|(id, _)| id)
            .collect();
        if !finished.is_empty() {
            self.listeners.lock().unwrap().retain(|(id, _)| !finished.contains(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn listeners_hear_each_change_until_they_leave() {
        let observers = Observers::default();
        let heard = Arc::new(AtomicUsize::new(0));
        let counter = heard.clone();
        let id = observers.subscribe(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        observers.notify();
        observers.notify();
        observers.unsubscribe(id);
        observers.notify();
        assert_eq!(heard.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_listener_can_leave_by_answering_false() {
        let observers = Observers::default();
        let heard = Arc::new(AtomicUsize::new(0));
        let counter = heard.clone();
        observers.subscribe_while(move || counter.fetch_add(1, Ordering::SeqCst) < 1);
        observers.notify();
        observers.notify();
        observers.notify();
        assert_eq!(heard.load(Ordering::SeqCst), 2);
    }
}
