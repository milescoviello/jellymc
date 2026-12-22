use std::cell::Cell;
use std::rc::Rc;

use gtk4::gio;
use gtk4::gio::prelude::*;
use jellymc_core::preferences::NetworkKind;

pub struct Reachability {
    monitor: gio::NetworkMonitor,
    state: Rc<Cell<(bool, bool)>>,
}

fn read(monitor: &gio::NetworkMonitor) -> (bool, bool) {
    (monitor.is_network_available(), monitor.is_network_metered())
}

fn kind((online, metered): (bool, bool)) -> NetworkKind {
    match (online, metered) {
        (false, _) => NetworkKind::Offline,
        (true, true) => NetworkKind::Cellular,
        (true, false) => NetworkKind::Wifi,
    }
}

impl Reachability {
    pub fn new() -> Self {
        let monitor = gio::NetworkMonitor::default();
        let state = Rc::new(Cell::new(read(&monitor)));
        Self { monitor, state }
    }

    pub fn network(&self) -> NetworkKind {
        kind(self.state.get())
    }

    pub fn on_network_change(&self, changed: impl Fn() + 'static) {
        let changed = Rc::new(changed);
        let update = {
            let state = self.state.clone();
            move |monitor: &gio::NetworkMonitor| {
                let previous = kind(state.get());
                state.set(read(monitor));
                if kind(state.get()) != previous {
                    changed();
                }
            }
        };
        let on_change = update.clone();
        self.monitor
            .connect_network_changed(move |monitor, _| on_change(monitor));
        self.monitor
            .connect_network_metered_notify(move |monitor| update(monitor));
    }
}
