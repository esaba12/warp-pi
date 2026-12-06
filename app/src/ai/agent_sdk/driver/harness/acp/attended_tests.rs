use instant::Instant;
use warpui::{App, ViewHandle};

use super::*;
use crate::ai::blocklist::BlocklistAIHistoryModel;
use crate::test_util::add_window_with_terminal;
use crate::test_util::terminal::initialize_app_for_terminal_view;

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

#[test]
fn configured_context_must_be_readable_before_a_turn_can_start() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("instructions.md");
    assert!(TurnPrompt::pin("task", Some(&path)).is_err());
    std::fs::write(&path, "  \n").unwrap();
    assert!(TurnPrompt::pin("task", Some(&path)).is_err());
}

#[test]
#[ignore = "run via research/scripts/pi-acp-context.cjs with the pinned local Pi packages"]
fn shared_context_reaches_independent_pi_conversations() {
    async fn finish(app: &mut App, terminal: &ViewHandle<TerminalView>) {
        let timeout = Instant::now() + Duration::from_secs(30);
        loop {
            let (running, status) = terminal.read(app, |view, _| {
                let pane = view.attended_pi.as_ref().unwrap();
                (pane.conversation.is_some(), pane.status.clone())
            });
            if !running {
                assert_eq!(status, "Pi · EndTurn");
                return;
            }
            assert!(Instant::now() < timeout, "Pi timed out: {status}");
            async_io::Timer::after(Duration::from_millis(20)).await;
        }
    }

    App::test((), |mut app| async move {
        initialize_app_for_terminal_view(&mut app);
        let alpha = add_window_with_terminal(&mut app, None);
        let beta = add_window_with_terminal(&mut app, None);
        let source = PathBuf::from(std::env::var_os("WARP_PI_PROJECT_INSTRUCTIONS").unwrap());
        let root = source.parent().unwrap();
        let launch =
            |app: &mut App, terminal: &ViewHandle<TerminalView>, name: &str, task: &str| {
                terminal.update(app, |view, ctx| {
                    start_in_directory(view, root.join(name), task, ctx);
                    view.active_conversation_id(ctx)
                        .expect("fixture conversation")
                })
            };
        let revision = |app: &App, id| {
            app.read(|ctx| {
                BlocklistAIHistoryModel::as_ref(ctx)
                    .conversation(&id)
                    .unwrap()
                    .initial_user_query()
                    .expect("displayed user query")
            })
        };
        let a = launch(&mut app, &alpha, "alpha", "alpha-private-task");
        let b1 = launch(&mut app, &beta, "beta", "beta-private-first-task");
        finish(&mut app, &beta).await;
        let first = std::fs::read(&source).unwrap();
        let first_hash = format!("{:x}", Sha256::digest(first));
        assert_eq!(
            revision(&app, a),
            format!(
                "alpha-private-task\n\nProject context {}",
                &first_hash[..12]
            )
        );
        assert_eq!(
            revision(&app, b1),
            format!(
                "beta-private-first-task\n\nProject context {}",
                &first_hash[..12]
            )
        );
        assert!(alpha.read(
            &app,
            |view, _| view.attended_pi.as_ref().unwrap().conversation == Some(a)
        ));

        std::fs::rename(root.join("next-instructions.md"), &source).unwrap();
        let b2 = launch(&mut app, &beta, "beta", "beta-private-second-task");
        finish(&mut app, &beta).await;
        finish(&mut app, &alpha).await;
        let second_hash = format!("{:x}", Sha256::digest(std::fs::read(&source).unwrap()));
        assert_ne!(a, b1);
        assert_ne!(b1, b2);
        assert_ne!(first_hash, second_hash);
        assert_eq!(
            revision(&app, a),
            format!(
                "alpha-private-task\n\nProject context {}",
                &first_hash[..12]
            )
        );
        assert_eq!(
            revision(&app, b2),
            format!(
                "beta-private-second-task\n\nProject context {}",
                &second_hash[..12]
            )
        );
    });
}
