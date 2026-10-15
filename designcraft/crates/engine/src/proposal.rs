//! An isolated edit draft. Only an explicit, conflict-checked commit changes the source.
use crate::{DocState, EngineError, HistoryEntry, Result, Session};
use designcraft_doc::Document;
use std::sync::Arc;

pub struct Proposal {
    pub source_uid: u64,
    pub source_revision: u64,
    pub original: Arc<Document>,
    pub draft_uid: u64,
}

impl Proposal {
    pub fn begin(source: &Session) -> Result<(Self, Session)> {
        let st = source.doc()?;
        if st.interaction.is_some() || st.preview_stash.is_some() {
            return Err(EngineError::Other("Conclua a edição atual antes de gerar uma proposta".into()));
        }
        let mut draft = Session::new();
        draft.prefs = source.prefs.clone();
        let mut state = DocState::new((*st.doc).clone(), None);
        state.doc = st.doc.clone();
        state.saved_doc = st.doc.clone();
        state.selection = st.selection.clone();
        state.active_layer = st.active_layer;
        state.editing_parents = st.editing_parents;
        state.fonts = st.fonts.clone();
        let proposal = Self { source_uid: st.uid, source_revision: st.revision, original: st.doc.clone(), draft_uid: state.uid };
        draft.add_document(state);
        Ok((proposal, draft))
    }

    pub fn check(&self, source: &Session) -> Result<()> {
        let st = source.doc()?;
        if st.uid != self.source_uid {
            return Err(EngineError::Other("Volte ao documento de origem da proposta".into()));
        }
        if st.revision != self.source_revision || !Arc::ptr_eq(&st.doc, &self.original) {
            return Err(EngineError::Other("O original mudou. Descarte e gere uma nova proposta".into()));
        }
        if st.interaction.is_some() || st.preview_stash.is_some() {
            return Err(EngineError::Other("Conclua a edição atual antes de aplicar".into()));
        }
        Ok(())
    }

    pub fn apply(&self, source: &mut Session, draft: &Session) -> Result<bool> {
        self.check(source)?;
        let proposed = draft.doc()?;
        if proposed.uid != self.draft_uid || proposed.interaction.is_some() || proposed.preview_stash.is_some() {
            return Err(EngineError::Other("Proposta inválida ou incompleta".into()));
        }
        if proposed.doc.as_ref() == self.original.as_ref() {
            return Ok(false);
        }
        let st = source.doc_mut()?;
        let revision = st.revision.checked_add(1).ok_or_else(|| EngineError::Other("Limite de revisões atingido".into()))?;
        let previous = HistoryEntry { label: "Aplicar proposta".into(), doc: st.doc.clone(), selection: st.selection.clone() };
        crate::record_undo(st, previous);
        st.doc = proposed.doc.clone();
        st.selection = proposed.selection.clone();
        st.revision = revision;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn source() -> Session {
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        s
    }
    #[test]
    fn draft_is_isolated_and_commit_is_one_undo_step() {
        let mut s = source();
        let original = s.doc().unwrap().doc.clone();
        let (p, mut draft) = Proposal::begin(&s).unwrap();
        let n = s.doc().unwrap().history.undo.len();
        draft.execute("frame.create", &json!({"rect":[0,0,100,100],"content":"text","text":"Proposta"})).unwrap();
        assert!(Arc::ptr_eq(&s.doc().unwrap().doc, &original));
        assert_eq!(s.doc().unwrap().history.undo.len(), n);
        assert!(p.apply(&mut s, &draft).unwrap());
        assert_eq!(s.doc().unwrap().history.undo.len(), n + 1);
        assert_eq!(s.doc().unwrap().doc, draft.doc().unwrap().doc);
        assert!(p.apply(&mut s, &draft).is_err());
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(s.doc().unwrap().doc, original);
        s.execute("edit.redo", &json!({})).unwrap();
        assert_eq!(s.doc().unwrap().doc, draft.doc().unwrap().doc);
    }
    #[test]
    fn changed_source_and_other_document_cannot_be_overwritten() {
        let mut s = source();
        let (p, draft) = Proposal::begin(&s).unwrap();
        s.execute("frame.create", &json!({"rect":[0,0,10,10]})).unwrap();
        let current = s.doc().unwrap().doc.clone();
        assert!(p.apply(&mut s, &draft).is_err());
        assert_eq!(s.doc().unwrap().doc, current);
        s.execute("file.new", &json!({})).unwrap();
        assert!(p.apply(&mut s, &draft).is_err());
    }
    #[test]
    fn unchanged_draft_does_not_touch_history_or_dirty_state() {
        let mut s = source();
        let (p, draft) = Proposal::begin(&s).unwrap();
        let n = s.doc().unwrap().history.undo.len();
        let dirty = s.doc().unwrap().is_dirty();
        assert!(!p.apply(&mut s, &draft).unwrap());
        assert_eq!(s.doc().unwrap().history.undo.len(), n);
        assert_eq!(s.doc().unwrap().is_dirty(), dirty);
    }
}
