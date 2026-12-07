use instant::Instant;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use warpui::{App, ViewHandle};

use super::*;
use crate::ai::agent::AIAgentInput;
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
    async fn wait_for_turn(app: &mut App, terminal: &ViewHandle<TerminalView>) -> String {
        let timeout = Instant::now() + Duration::from_secs(30);
        loop {
            let (running, status) = terminal.read(app, |view, _| {
                let pane = view.attended_pi.as_ref().unwrap();
                (pane.conversation.is_some(), pane.status.clone())
            });
            if !running {
                return status;
            }
            assert!(Instant::now() < timeout, "Pi timed out: {status}");
            async_io::Timer::after(Duration::from_millis(20)).await;
        }
    }

    async fn finish(app: &mut App, terminal: &ViewHandle<TerminalView>) {
        assert_eq!(wait_for_turn(app, terminal).await, "Pi · EndTurn");
    }

    App::test((), |mut app| async move {
        initialize_app_for_terminal_view(&mut app);
        let alpha = add_window_with_terminal(&mut app, None);
        let beta = add_window_with_terminal(&mut app, None);
        let source = PathBuf::from(std::env::var_os("WARP_PI_PROJECT_INSTRUCTIONS").unwrap());
        let root = source.parent().unwrap();
        let type_prompt = |app: &mut App, terminal: &ViewHandle<TerminalView>, task: &str| {
            let input = terminal.read(app, |view, _| view.input().clone());
            input.update(app, |input, ctx| {
                input.user_replace_editor_text(task, ctx);
                input.input_enter(ctx);
            });
        };
        let launch =
            |app: &mut App, terminal: &ViewHandle<TerminalView>, name: &str, task: &str| {
                terminal.update(app, |view, ctx| compose(view, root.join(name), ctx));
                type_prompt(app, terminal, task);
                terminal.read(app, |view, ctx| view.active_conversation_id(ctx).unwrap())
            };
        let queries = |app: &App, id| {
            app.read(|ctx| {
                BlocklistAIHistoryModel::as_ref(ctx)
                    .conversation(&id)
                    .unwrap()
                    .root_task_exchanges()
                    .flat_map(|exchange| exchange.input.iter())
                    .filter_map(|input| match input {
                        AIAgentInput::UserQuery { query, .. } => Some(query.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
        };
        let beta_session = |app: &App| {
            beta.read(app, |view, ctx| {
                let session = view
                    .attended_pi
                    .as_ref()
                    .unwrap()
                    .idle_session
                    .as_ref()
                    .unwrap();
                assert_eq!(view.active_conversation_id(ctx), Some(session.conversation));
                (session.conversation, session.id.clone(), session.child.id())
            })
        };
        let a = launch(&mut app, &alpha, "alpha", "alpha-private-task");
        let b = launch(&mut app, &beta, "beta", "beta-private-first-task");
        finish(&mut app, &beta).await;
        let first_session = beta_session(&app);
        assert_eq!(first_session.0, b);
        assert_ne!(a, b);
        let first_hash = format!("{:x}", Sha256::digest(std::fs::read(&source).unwrap()));
        let alpha_query = format!(
            "alpha-private-task\n\nProject context {}",
            &first_hash[..12]
        );
        let beta_query = format!(
            "beta-private-first-task\n\nProject context {}",
            &first_hash[..12]
        );
        assert_eq!(queries(&app, a), [alpha_query.as_str()]);
        assert_eq!(queries(&app, b), [beta_query.as_str()]);
        assert!(alpha.read(
            &app,
            |view, _| view.attended_pi.as_ref().unwrap().conversation == Some(a)
        ));

        std::fs::rename(root.join("next-instructions.md"), &source).unwrap();
        let second_hash = format!("{:x}", Sha256::digest(std::fs::read(&source).unwrap()));
        assert_ne!(first_hash, second_hash);
        type_prompt(&mut app, &beta, "beta-private-follow-up");
        finish(&mut app, &beta).await;
        assert_eq!(beta_session(&app), first_session);
        assert_eq!(
            queries(&app, b),
            [
                beta_query,
                format!(
                    "beta-private-follow-up\n\nProject context {}",
                    &second_hash[..12]
                ),
            ]
        );
        let exit = beta.update(&mut app, |view, _| {
            let child = &mut view
                .attended_pi
                .as_mut()
                .unwrap()
                .idle_session
                .as_mut()
                .unwrap()
                .child;
            child.kill().unwrap();
            child.status()
        });
        assert!(!exit.await.unwrap().success());
        let prior_queries = queries(&app, b);
        let session_map: Value = serde_json::from_slice(
            &std::fs::read(root.join("beta/.pi/pi-acp/session-map.json")).unwrap(),
        )
        .unwrap();
        let transcript = PathBuf::from(
            session_map["sessions"][&first_session.1]["sessionFile"]
                .as_str()
                .unwrap(),
        );
        let saved = root.join("saved-beta.jsonl");
        std::fs::rename(&transcript, &saved).unwrap();
        beta.update(&mut app, |view, ctx| {
            start_turn(
                view,
                Launch::FollowUp(b),
                "beta-private-missing-transcript",
                ctx,
            );
        });
        assert!(
            wait_for_turn(&mut app, &beta)
                .await
                .contains("Could not restore the previous Pi session")
        );
        assert_eq!(queries(&app, b), prior_queries);

        std::fs::rename(saved, transcript).unwrap();
        beta.update(&mut app, |view, ctx| {
            start_turn(view, Launch::FollowUp(b), "beta-private-recovered", ctx);
        });
        finish(&mut app, &beta).await;
        let recovered = beta_session(&app);
        assert_eq!(recovered.0, b);
        assert_eq!(recovered.1, first_session.1);
        assert_ne!(recovered.2, first_session.2);
        let mut expected = prior_queries;
        expected.push(format!(
            "beta-private-recovered\n\nProject context {}",
            &second_hash[..12]
        ));
        assert_eq!(queries(&app, b), expected);
        beta.update(&mut app, |view, ctx| {
            start_turn(view, Launch::FollowUp(b), "beta-private-interrupted", ctx);
        });
        let timeout = Instant::now() + Duration::from_secs(30);
        let pending_key = loop {
            if let Some(key) = beta.read(&app, |view, _| {
                let pending = view.attended_pi.as_ref()?.pending.front()?;
                assert!(pending.description.contains("Fixture write completed"));
                Some(pending.key.clone())
            }) {
                break key;
            }
            assert!(
                Instant::now() < timeout,
                "timed out waiting for held write result"
            );
            async_io::Timer::after(Duration::from_millis(20)).await;
        };
        assert_eq!(
            std::fs::read_to_string(root.join("beta/beta-private-marker.txt")).unwrap(),
            "beta-private-effect"
        );
        kill(
            Pid::from_raw(recovered.2.try_into().unwrap()),
            Signal::SIGKILL,
        )
        .unwrap();
        let status = wait_for_turn(&mut app, &beta).await;
        assert!(status.contains("tool outcome is unknown"), "{status}");
        app.read(|ctx| {
            let history = BlocklistAIHistoryModel::as_ref(ctx);
            let error = history
                .conversation(&b)
                .unwrap()
                .status_error_message()
                .unwrap();
            assert!(error.contains("tool outcome is unknown"), "{error}");
        });
        beta.update(&mut app, |view, ctx| {
            assert!(
                !view
                    .attended_pi
                    .as_mut()
                    .unwrap()
                    .answer(&pending_key, Decision::Allow)
            );
            start_turn(view, Launch::FollowUp(b), "beta-private-stale-retry", ctx);
        });
        expected.push(format!(
            "beta-private-interrupted\n\nProject context {}",
            &second_hash[..12]
        ));
        assert_eq!(queries(&app, b), expected);

        let handoff = |app: &mut App, id| {
            beta.update(app, |view, ctx| {
                handle_action(view, &Action::Handoff(id), ctx);
                handle_action(view, &Action::Handoff(id), ctx);
            });
        };
        let adapter = beta.update(&mut app, |view, _| {
            std::mem::replace(
                &mut view.attended_pi.as_mut().unwrap().adapter,
                root.join("missing-adapter"),
            )
        });
        handoff(&mut app, b);
        assert_eq!(
            beta.read(&app, |view, ctx| view.active_conversation_id(ctx)),
            Some(b)
        );
        assert_ne!(wait_for_turn(&mut app, &beta).await, "Pi · EndTurn");
        assert_eq!(
            beta.read(&app, |view, ctx| view.active_conversation_id(ctx)),
            Some(b)
        );
        beta.update(&mut app, |view, _| {
            view.attended_pi.as_mut().unwrap().adapter = adapter
        });
        handoff(&mut app, b);
        finish(&mut app, &beta).await;
        let idle = beta_session(&app);
        assert_ne!(idle.0, b);
        assert_ne!(idle.1, recovered.1);
        assert_eq!(queries(&app, b), expected);
        let opening = queries(&app, idle.0);
        assert_eq!(opening.len(), 1);
        assert!(opening[0].contains(&b.to_string()));
        assert!(opening[0].contains("COBALT-82"));

        handoff(&mut app, idle.0);
        let timeout = Instant::now() + Duration::from_secs(30);
        let streaming = loop {
            let active = beta
                .read(&app, |view, ctx| view.active_conversation_id(ctx))
                .unwrap();
            if active != idle.0 && app.read(|ctx| {
                BlocklistAIHistoryModel::as_ref(ctx).conversation(&active).unwrap().all_linearized_messages().iter().any(|m|
                    matches!(&m.message, Some(warp_multi_agent_api::message::Message::AgentOutput(o)) if o.text.contains("streaming-checkpoint")))
            }) { break active; }
            assert!(
                Instant::now() < timeout,
                "timed out waiting for streaming handoff output"
            );
            async_io::Timer::after(Duration::from_millis(20)).await;
        };
        handoff(&mut app, streaming);
        let timeout = Instant::now() + Duration::from_secs(30);
        let key = loop {
            if let Some(key) = beta.read(&app, |view, _| {
                view.attended_pi
                    .as_ref()?
                    .pending
                    .front()
                    .map(|p| p.key.clone())
            }) {
                break key;
            }
            assert!(
                Instant::now() < timeout,
                "timed out waiting for handoff permission"
            );
            async_io::Timer::after(Duration::from_millis(20)).await;
        };
        assert_ne!(key.conversation, streaming);
        handoff(&mut app, key.conversation);
        beta.update(&mut app, |view, _| {
            assert!(
                !view
                    .attended_pi
                    .as_mut()
                    .unwrap()
                    .answer(&key, Decision::Allow)
            )
        });
        finish(&mut app, &beta).await;
        let after_permission = beta_session(&app);
        assert_ne!(after_permission.0, key.conversation);
        assert_ne!(after_permission.1, key.session);
        assert_eq!(queries(&app, after_permission.0).len(), 1);
        let source_queries = queries(&app, key.conversation);
        type_prompt(&mut app, &beta, "continue");
        finish(&mut app, &beta).await;
        assert_eq!(beta_session(&app), after_permission);
        assert_eq!(
            queries(&app, after_permission.0)[1..],
            [format!(
                "continue\n\nProject context {}",
                &second_hash[..12]
            )]
        );
        beta.update(&mut app, |view, ctx| {
            handle_action(view, &Action::OpenSource(key.conversation), ctx)
        });
        assert_eq!(
            beta.read(&app, |view, ctx| view.active_conversation_id(ctx)),
            Some(key.conversation)
        );
        assert_eq!(queries(&app, key.conversation), source_queries);
        let fresh = launch(&mut app, &beta, "beta", "beta-private-second-task");
        finish(&mut app, &beta).await;
        assert_ne!(fresh, b);
        assert_ne!(beta_session(&app).1, first_session.1);
        assert_eq!(
            queries(&app, fresh),
            [format!(
                "beta-private-second-task\n\nProject context {}",
                &second_hash[..12]
            )]
        );
        finish(&mut app, &alpha).await;
        assert_eq!(queries(&app, a), [alpha_query]);
    });
}
