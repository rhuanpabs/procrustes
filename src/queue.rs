//! Estado da fila de vídeos, independente da interface.

use crate::job::{Outcome, Status};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum ItemState {
    Queued,
    Analyzing,
    Encoding {
        attempt: u32,
        progress: f32,
    },
    Done {
        before: u64,
        after: u64,
    },
    AlreadyFits {
        size: u64,
    },
    Failed(String),
    /// Cancelado pelo usuário; o original não foi alterado.
    Cancelled,
}

impl ItemState {
    /// Terminou, bem ou mal: pronto, já cabia, erro ou cancelado.
    pub fn is_finished(&self) -> bool {
        matches!(
            self,
            ItemState::Done { .. }
                | ItemState::AlreadyFits { .. }
                | ItemState::Failed(_)
                | ItemState::Cancelled
        )
    }

    /// Sendo analisado ou comprimido agora.
    pub fn is_running(&self) -> bool {
        matches!(self, ItemState::Analyzing | ItemState::Encoding { .. })
    }

    /// Pode voltar para a fila (deu erro ou foi cancelado).
    pub fn can_retry(&self) -> bool {
        matches!(self, ItemState::Failed(_) | ItemState::Cancelled)
    }
}

/// Contagem dos itens da fila, para a barra de status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    pub waiting: usize,
    pub running: usize,
    pub done: usize,
    pub already_fit: usize,
    pub failed: usize,
    pub cancelled: usize,
    /// Quanto os vídeos prontos encolheram, somado.
    pub saved_bytes: u64,
}

impl Summary {
    pub fn finished(&self) -> usize {
        self.done + self.already_fit + self.failed + self.cancelled
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u64,
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub state: ItemState,
}

#[derive(Debug, Default)]
pub struct Queue {
    items: Vec<Item>,
    next_id: u64,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

impl Queue {
    /// Coloca um arquivo na fila. Ignora se ele já está esperando ou rodando.
    pub fn add(&mut self, path: PathBuf) -> Option<u64> {
        if self
            .items
            .iter()
            .any(|i| i.path == path && !i.state.is_finished())
        {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        self.items.push(Item {
            id,
            name: file_name(&path),
            path,
            size,
            state: ItemState::Queued,
        });
        Some(id)
    }

    /// O próximo item que ainda não começou.
    pub fn next_queued(&self) -> Option<(u64, PathBuf)> {
        self.items
            .iter()
            .find(|i| i.state == ItemState::Queued)
            .map(|i| (i.id, i.path.clone()))
    }

    /// Algum item está sendo analisado ou comprimido.
    pub fn is_busy(&self) -> bool {
        self.items.iter().any(|i| i.state.is_running())
    }

    /// O item sendo analisado ou comprimido agora, se houver.
    pub fn running(&self) -> Option<&Item> {
        self.items.iter().find(|i| i.state.is_running())
    }

    /// Tira um item da lista. Não mexe no que está rodando (para isso,
    /// cancele primeiro).
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.id != id || i.state.is_running());
        self.items.len() != before
    }

    /// Põe de volta na fila um item que deu erro ou foi cancelado. Recusa se
    /// o mesmo arquivo já está esperando ou rodando em outro item.
    pub fn retry(&mut self, id: u64) -> bool {
        let Some(path) = self
            .items
            .iter()
            .find(|i| i.id == id && i.state.can_retry())
            .map(|i| i.path.clone())
        else {
            return false;
        };
        if self
            .items
            .iter()
            .any(|i| i.id != id && i.path == path && !i.state.is_finished())
        {
            return false;
        }
        let size = std::fs::metadata(&path).map(|m| m.len()).ok();
        let Some(item) = self.get_mut(id) else {
            return false;
        };
        if let Some(size) = size {
            item.size = size;
        }
        item.state = ItemState::Queued;
        true
    }

    pub fn summary(&self) -> Summary {
        let mut s = Summary::default();
        for item in &self.items {
            match &item.state {
                ItemState::Queued => s.waiting += 1,
                ItemState::Analyzing | ItemState::Encoding { .. } => s.running += 1,
                ItemState::Done { before, after } => {
                    s.done += 1;
                    s.saved_bytes += before.saturating_sub(*after);
                }
                ItemState::AlreadyFits { .. } => s.already_fit += 1,
                ItemState::Failed(_) => s.failed += 1,
                ItemState::Cancelled => s.cancelled += 1,
            }
        }
        s
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn set_status(&mut self, id: u64, status: Status) {
        if let Some(item) = self.get_mut(id) {
            item.state = match status {
                Status::Analyzing => ItemState::Analyzing,
                Status::Encoding { attempt, progress } => ItemState::Encoding { attempt, progress },
            };
        }
    }

    pub fn apply_outcome(&mut self, id: u64, outcome: Outcome) {
        let Some(item) = self.get_mut(id) else {
            return;
        };
        item.state = match outcome {
            Outcome::Done {
                before,
                after,
                final_path,
            } => {
                item.name = file_name(&final_path);
                item.path = final_path;
                ItemState::Done { before, after }
            }
            Outcome::AlreadyFits { size } => ItemState::AlreadyFits { size },
            Outcome::Failed(m) => ItemState::Failed(m),
            Outcome::Cancelled => ItemState::Cancelled,
        };
    }

    /// Marca todos os itens que ainda não começaram como falha (por exemplo,
    /// sem FFmpeg nenhum vídeo pode ser comprimido).
    pub fn fail_queued(&mut self, msg: &str) {
        for item in &mut self.items {
            if item.state == ItemState::Queued {
                item.state = ItemState::Failed(msg.to_string());
            }
        }
    }

    /// Tira da lista os itens prontos, os que já cabiam, os que deram erro e
    /// os cancelados.
    pub fn clear_finished(&mut self) {
        self.items.retain(|i| !i.state.is_finished());
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue_with(paths: &[&str]) -> (Queue, Vec<u64>) {
        let mut q = Queue::default();
        let ids = paths
            .iter()
            .map(|p| q.add(PathBuf::from(p)).unwrap())
            .collect();
        (q, ids)
    }

    fn state(q: &Queue, id: u64) -> &ItemState {
        &q.items().iter().find(|i| i.id == id).unwrap().state
    }

    #[test]
    fn ignora_arquivo_repetido_ainda_pendente() {
        let (mut q, _) = queue_with(&["a.mp4"]);
        assert_eq!(q.add(PathBuf::from("a.mp4")), None);
        assert_eq!(q.items().len(), 1);
    }

    #[test]
    fn cancelado_vira_estado_proprio() {
        let (mut q, ids) = queue_with(&["a.mp4"]);
        q.set_status(ids[0], Status::Analyzing);
        q.apply_outcome(ids[0], Outcome::Cancelled);
        assert_eq!(state(&q, ids[0]), &ItemState::Cancelled);
        assert_eq!(q.summary().cancelled, 1);
    }

    #[test]
    fn remove_nao_tira_o_que_esta_rodando() {
        let (mut q, ids) = queue_with(&["a.mp4", "b.mp4"]);
        q.set_status(ids[0], Status::Analyzing);
        assert!(!q.remove(ids[0]));
        assert!(q.remove(ids[1]));
        assert_eq!(q.items().len(), 1);
        assert_eq!(q.running().map(|i| i.id), Some(ids[0]));
    }

    #[test]
    fn retry_devolve_para_a_fila() {
        let (mut q, ids) = queue_with(&["a.mp4"]);
        q.apply_outcome(ids[0], Outcome::Failed("x".into()));
        assert!(q.retry(ids[0]));
        assert_eq!(state(&q, ids[0]), &ItemState::Queued);
        assert_eq!(q.next_queued().map(|(id, _)| id), Some(ids[0]));
    }

    #[test]
    fn retry_recusa_item_pronto_ou_duplicado() {
        let (mut q, ids) = queue_with(&["a.mp4"]);
        q.apply_outcome(ids[0], Outcome::Cancelled);
        let again = q.add(PathBuf::from("a.mp4")).unwrap();
        assert!(!q.retry(ids[0]), "o mesmo arquivo já está na fila");
        q.apply_outcome(
            again,
            Outcome::Done {
                before: 10,
                after: 4,
                final_path: PathBuf::from("a.mp4"),
            },
        );
        assert!(!q.retry(again), "item pronto não volta");
    }

    #[test]
    fn resumo_soma_a_economia() {
        let (mut q, ids) = queue_with(&["a.mp4", "b.mp4", "c.mp4", "d.mp4"]);
        let done = |before, after| Outcome::Done {
            before,
            after,
            final_path: PathBuf::from("x.mp4"),
        };
        q.apply_outcome(ids[0], done(100, 40));
        q.apply_outcome(ids[1], done(50, 20));
        q.apply_outcome(ids[2], Outcome::AlreadyFits { size: 5 });
        let s = q.summary();
        assert_eq!(s.done, 2);
        assert_eq!(s.already_fit, 1);
        assert_eq!(s.waiting, 1);
        assert_eq!(s.saved_bytes, 90);
        assert_eq!(s.finished(), 3);
    }
}
