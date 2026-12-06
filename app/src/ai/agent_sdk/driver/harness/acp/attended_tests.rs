use super::*;

fn request(
    pane: &mut Pane,
    conversation: AIConversationId,
) -> (RequestKey, oneshot::Receiver<Decision>) {
    let key = RequestKey {
        conversation,
        session: "fixture".into(),
        request: InboundRequestId::new(&json!(1)),
        occurrence: Uuid::new_v4(),
    };
    let (answer, wait) = oneshot::channel();
    pane.pending.push_back(Pending {
        key: key.clone(),
        description: "write".into(),
        allow: Some("yes".into()),
        answer,
    });
    (key, wait)
}

#[test]
fn late_allow_after_cancel_cannot_resolve_a_sibling_request() {
    let mut alpha = Pane::new(PathBuf::new());
    let mut beta = Pane::new(PathBuf::new());
    let (a, mut first) = request(&mut alpha, AIConversationId::new());
    let (b, mut second) = request(&mut beta, AIConversationId::new());
    assert!(alpha.answer(&a, Decision::Cancel));
    assert!(matches!(first.try_recv(), Ok(Some(Decision::Cancel))));
    assert!(!alpha.answer(&a, Decision::Allow));
    assert!(!beta.answer(&a, Decision::Allow));
    assert!(matches!(second.try_recv(), Ok(None)));
    assert!(beta.answer(&b, Decision::Allow));
    assert!(matches!(second.try_recv(), Ok(Some(Decision::Allow))));
    assert!(!beta.answer(&b, Decision::Allow));
}

#[test]
fn reused_wire_id_requires_a_fresh_decision() {
    let mut pane = Pane::new(PathBuf::new());
    let conversation = AIConversationId::new();
    let (old, _first) = request(&mut pane, conversation);
    assert!(pane.answer(&old, Decision::Deny));
    let (new, mut second) = request(&mut pane, conversation);
    assert!(!pane.answer(&old, Decision::Allow));
    assert!(pane.answer(&new, Decision::Deny));
    assert!(matches!(second.try_recv(), Ok(Some(Decision::Deny))));
}
