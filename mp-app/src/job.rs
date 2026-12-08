//! Wykonywanie analiz w tle (wątek roboczy) — GUI pozostaje płynne,
//! a obliczenia wykorzystują wszystkie rdzenie CPU (rayon w mp-core).

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};

pub struct Job<T> {
    rx: Receiver<T>,
}

impl<T: Send + 'static> Job<T> {
    /// Uruchamia obliczenie w tle; wynik trafia do kanału.
    pub fn spawn<F: FnOnce() -> T + Send + 'static>(f: F) -> Job<T> {
        let (tx, rx): (Sender<T>, Receiver<T>) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = f();
            let _ = tx.send(r);
        });
        Job { rx }
    }

    /// Sprawdza, czy wynik jest gotowy (nie blokuje).
    pub fn poll(&self) -> Option<T> {
        match self.rx.recv_timeout(std::time::Duration::from_millis(0)) {
            Ok(v) => Some(v),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => None,
        }
    }

    /// Czeka aktywnie na wynik (używane przy testach/synchronizacji).
    #[allow(dead_code)]
    pub fn wait(self) -> Option<T> {
        self.rx.recv().ok()
    }
}
