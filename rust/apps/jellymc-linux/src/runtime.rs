use std::future::Future;
use std::sync::OnceLock;
use std::time::Duration;

use gtk4::glib;
use gtk4::glib::prelude::*;
use jellymc_core::observe::Observers;

pub fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("jellymc-io")
            .enable_all()
            .build()
            .expect("the async runtime starts")
    })
}

pub fn handle() -> tokio::runtime::Handle {
    runtime().handle().clone()
}

pub fn run<T: Send + 'static>(future: impl Future<Output = T> + Send + 'static, done: impl FnOnce(T) + 'static) {
    let (sender, receiver) = async_channel::bounded(1);
    runtime().spawn(async move {
        let _ = sender.send(future.await).await;
    });
    glib::spawn_future_local(async move {
        if let Ok(value) = receiver.recv().await {
            done(value);
        }
    });
}

pub fn fire(future: impl Future<Output = ()> + Send + 'static) {
    runtime().spawn(future);
}

pub fn after(delay: Duration, action: impl FnOnce() + 'static) -> glib::SourceId {
    glib::timeout_add_local_once(delay, action)
}

pub fn watch<W: IsA<glib::Object>>(owner: &W, sources: &[&Observers], refresh: impl Fn(&W) + 'static) {
    let (sender, receiver) = async_channel::bounded::<()>(1);
    for source in sources {
        let sender = sender.clone();
        source.subscribe_while(move || !matches!(sender.try_send(()), Err(async_channel::TrySendError::Closed(_))));
    }
    refresh(owner);
    let weak = owner.downgrade();
    glib::spawn_future_local(async move {
        while receiver.recv().await.is_ok() {
            let Some(owner) = weak.upgrade() else {
                return;
            };
            refresh(&owner);
        }
    });
}
