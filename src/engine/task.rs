//! Exécution d'un travail en arrière-plan, avec progression et annulation.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Progress {
    cancel: AtomicBool,
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    /// Total d'octets attendu ; 0 tant qu'il est inconnu.
    pub total_bytes: AtomicU64,
    stage: Mutex<&'static str>,
}

impl Progress {
    pub fn cancel(&self) {
        self.cancel.store(true, Relaxed);
    }

    /// Oublie une demande d'arrêt qui ne concernait que l'étape terminée.
    pub fn resume(&self) {
        self.cancel.store(false, Relaxed);
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Relaxed)
    }

    pub fn add(&self, files: u64, bytes: u64) {
        self.files.fetch_add(files, Relaxed);
        self.bytes.fetch_add(bytes, Relaxed);
    }

    /// Passe à une nouvelle étape et remet les compteurs à zéro.
    pub fn begin_stage(&self, name: &'static str, total_bytes: u64) {
        self.files.store(0, Relaxed);
        self.bytes.store(0, Relaxed);
        self.total_bytes.store(total_bytes, Relaxed);
        *self.stage.lock().unwrap() = name;
    }

    pub fn stage(&self) -> &'static str {
        *self.stage.lock().unwrap()
    }
}

pub enum Poll<T> {
    Pending,
    Done(T),
    /// Le thread s'est arrêté sans rendre de résultat (panique).
    Crashed,
}

pub struct Task<T> {
    rx: Receiver<T>,
    pub progress: Arc<Progress>,
}

/// Retire la tâche de sa place si elle est finie, et donne son résultat : `Some(None)`
/// si elle s'est arrêtée sur une erreur interne.
pub fn take_finished<T: Send + 'static>(slot: &mut Option<Task<T>>) -> Option<Option<T>> {
    let result = match slot.as_ref()?.poll() {
        Poll::Pending => return None,
        Poll::Done(value) => Some(value),
        Poll::Crashed => None,
    };
    *slot = None;
    Some(result)
}

impl<T: Send + 'static> Task<T> {
    /// `wake` est appelé à la fin du travail, pour réveiller l'interface.
    pub fn spawn(
        wake: impl FnOnce() + Send + 'static,
        work: impl FnOnce(&Progress) -> T + Send + 'static,
    ) -> Self {
        let (tx, rx) = channel();
        let progress = Arc::new(Progress::default());
        let shared = progress.clone();
        std::thread::spawn(move || {
            // Si l'interface est déjà fermée, le résultat n'intéresse plus personne.
            let _ = tx.send(work(&shared));
            wake();
        });
        Self { rx, progress }
    }

    pub fn poll(&self) -> Poll<T> {
        match self.rx.try_recv() {
            Ok(value) => Poll::Done(value),
            Err(TryRecvError::Empty) => Poll::Pending,
            Err(TryRecvError::Disconnected) => Poll::Crashed,
        }
    }
}
