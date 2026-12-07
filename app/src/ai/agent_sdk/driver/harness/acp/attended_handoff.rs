use std::collections::VecDeque;
use std::fmt::Write as _;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use warp_multi_agent_api::message::Message;

use super::{Pane, Source, TurnPrompt};
use crate::ai::agent::conversation::AIConversation;
use crate::ai::agent::conversation_yaml::{write_tool_call_args, write_tool_call_result_content};
use crate::ai::agent::task::helper::ToolExt as _;

fn excerpt(text: &str, limit: usize) -> String {
    let text = text.trim();
    if let Some((end, _)) = text.char_indices().nth(limit) {
        format!("{}…", &text[..end])
    } else {
        text.to_owned()
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub(super) struct Brief {
    notes: VecDeque<String>,
    latest_request: String,
    outstanding: Vec<String>,
    unresolved: Option<String>,
}

impl Brief {
    pub(super) fn mark_interrupted(&mut self) {
        self.unresolved = Some(super::INTERRUPTED_STATUS.into());
    }
}

pub(super) fn snapshot(
    source: &Source,
    history: &AIConversation,
    pane: &Pane,
) -> Result<TurnPrompt> {
    let messages = history.all_linearized_messages();
    let cutoff = messages
        .last()
        .map_or("before first message", |m| m.id.as_str());
    let mut text = format!(
        "Continue the task from Warp conversation {} at {}.\nGoal: {}",
        source.id,
        cutoff,
        excerpt(&source.goal, 600)
    );
    let mut brief = source.brief.clone();
    let recent = messages
        .into_iter()
        .rev()
        .filter(|m| {
            matches!(
                m.message.as_ref(),
                Some(Message::AgentOutput(_) | Message::ToolCall(_) | Message::ToolCallResult(_))
            )
        })
        .take(6)
        .collect::<Vec<_>>();
    for message in recent.into_iter().rev() {
        let line = match message.message.as_ref() {
            Some(Message::AgentOutput(output)) => {
                format!("Progress: {}", excerpt(&output.text, 320))
            }
            Some(Message::ToolCall(call)) => {
                let Some(tool) = &call.tool else { continue };
                let mut args = String::new();
                write_tool_call_args(&mut args, tool);
                format!(
                    "Tool {} ({}): {}",
                    tool.name(),
                    call.tool_call_id,
                    excerpt(&args, 240)
                )
            }
            Some(Message::ToolCallResult(result)) => {
                let mut outcome = String::new();
                if let Some(value) = &result.result {
                    write_tool_call_result_content(&mut outcome, value);
                }
                format!(
                    "Reported result ({}): {}",
                    result.tool_call_id,
                    excerpt(&outcome, 240)
                )
            }
            _ => continue,
        };
        if brief.notes.len() == 6 {
            brief.notes.pop_front();
        }
        brief.notes.push_back(line);
    }
    if let Some(latest) = history.latest_user_query()
        && !latest.starts_with("Continue the task from Warp conversation ")
    {
        brief.latest_request = excerpt(&latest, 500);
    }
    if !brief.latest_request.is_empty() {
        write!(text, "\nLatest request: {}", brief.latest_request).unwrap();
    }
    for note in &brief.notes {
        write!(text, "\n{note}").unwrap();
    }
    if let Some(todos) = history.active_todo_list() {
        brief.outstanding = todos
            .pending_items()
            .iter()
            .take(4)
            .map(|todo| excerpt(&todo.title, 160))
            .collect();
    }
    for item in &brief.outstanding {
        write!(text, "\nOutstanding: {item}").unwrap();
    }
    if let Some(error) = history.status_error_message() {
        brief.unresolved = Some(excerpt(&error, 360));
    }
    if let Some(pending) = pane.pending.front() {
        brief.unresolved = Some(format!(
            "Approval was pending at cutoff: {}. Verify the tool outcome.",
            excerpt(&pending.description, 240)
        ));
    }
    if let Some(error) = &brief.unresolved {
        write!(text, "\nUnresolved: {error}").unwrap();
    }
    if pane.conversation.is_some() || brief.unresolved.is_some() {
        text.push_str(
            "\nInspect the workspace for any unconfirmed tool effects before continuing.",
        );
    }
    let mut prompt = TurnPrompt::pin(&text, pane.instructions_path.as_deref())?;
    prompt.brief = Some(brief);
    prompt.display.clone_from(&prompt.text);
    Ok(prompt)
}
