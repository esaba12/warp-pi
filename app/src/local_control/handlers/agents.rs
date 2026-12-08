//! Local control for pane-bound attended Pi conversations.

use ::local_control::{Action, ControlError};
use serde_json::Value;
use warpui::ModelContext;

use crate::local_control::LocalControlBridge;

#[cfg(not(all(debug_assertions, unix)))]
pub(in crate::local_control) fn handle(
    _: &Action,
    _: &mut ModelContext<LocalControlBridge>,
) -> Result<Value, ControlError> {
    Err(ControlError::new(
        ::local_control::ErrorCode::UnsupportedAction,
        "attended Pi requires a Unix debug build",
    ))
}

#[cfg(all(debug_assertions, unix))]
pub(in crate::local_control) fn handle(
    action: &Action,
    ctx: &mut ModelContext<LocalControlBridge>,
) -> Result<Value, ControlError> {
    use ::local_control::protocol::{AgentReadParams, AgentSendParams, AgentTurnParams};
    use ::local_control::{ActionKind, ErrorCode};
    use ai_types::AIConversationId;
    use serde_json::json;

    use crate::ai::agent_sdk::driver::harness::acp::attended;
    use crate::terminal::view::TerminalView;

    let views = ctx
        .window_ids()
        .flat_map(|window| {
            ctx.views_of_type::<TerminalView>(window)
                .into_iter()
                .flatten()
                .map(move |view| (window, view))
        })
        .collect::<Vec<_>>();
    let sessions = views.iter().filter_map(|(window, handle)| {
        handle.read(ctx, |view, ctx| {
            let mut session = attended::local_session(view, ctx)?;
            session["window_id"] = json!(window.to_string());
            session["terminal_view_id"] = json!(handle.id().to_string());
            Some((handle, session))
        })
    });

    enum Operation {
        Read(usize),
        Send(AgentSendParams),
        Status(AgentTurnParams),
        Stop(AgentTurnParams),
    }
    let (id, operation) = match action.kind {
        ActionKind::AgentList => {
            let sessions = sessions.map(|(_, session)| session).collect::<Vec<_>>();
            return Ok(json!({ "sessions": sessions }));
        }
        ActionKind::AgentRead => {
            let params = action.params_as::<AgentReadParams>()?;
            (params.conversation_id, Operation::Read(params.offset))
        }
        ActionKind::AgentSend => {
            let params = action.params_as::<AgentSendParams>()?;
            (params.conversation_id, Operation::Send(params))
        }
        ActionKind::AgentStatus | ActionKind::AgentStop => {
            let params = action.params_as::<AgentTurnParams>()?;
            let id = params.conversation_id;
            let operation = if action.kind == ActionKind::AgentStop {
                Operation::Stop(params)
            } else {
                Operation::Status(params)
            };
            (id, operation)
        }
        _ => unreachable!("attended Pi action"),
    };
    let id = AIConversationId::try_from(id.to_string())
        .map_err(|_| ControlError::new(ErrorCode::InvalidParams, "invalid conversation ID"))?;
    let mut matches = sessions.filter(|(_, data)| data["conversation_id"] == json!(id));
    let (terminal, session) = matches.next().ok_or_else(|| {
        ControlError::new(
            ErrorCode::MissingTarget,
            "attended Pi conversation is not bound to a pane",
        )
    })?;
    if matches.next().is_some() {
        return Err(ControlError::new(
            ErrorCode::AmbiguousTarget,
            "attended Pi conversation is bound to multiple panes",
        ));
    }
    match operation {
        Operation::Read(offset) => attended::local_read(id, offset, session, ctx),
        Operation::Send(params) => terminal.update(ctx, |view, ctx| {
            attended::local_send(view, id, params.request_id, &params.message, ctx)
        }),
        Operation::Status(params) => terminal.read(ctx, |view, _| {
            attended::local_turn_status(view, id, params.turn_id)
        }),
        Operation::Stop(params) => terminal.update(ctx, |view, ctx| {
            attended::local_stop(view, id, params.turn_id, ctx)
        }),
    }
}
