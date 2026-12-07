use std::fmt::Write as _;

use warp_multi_agent_api::message::Message;

use super::*;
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

pub(super) fn snapshot(source: &Source, history: &AIConversation, pane: &Pane) -> Result<TurnPrompt> {
    let messages = history.all_linearized_messages();
    let cutoff = messages.last().map_or("before first message", |m| m.id.as_str());
    let mut text = format!(
        "Continue the task from Warp conversation {} at {}.\nGoal: {}",
        source.id, cutoff, excerpt(&source.goal, 600)
    );
    let mut notes = VecDeque::new();
    for message in messages {
        let line = match message.message.as_ref() {
            Some(Message::AgentOutput(output)) => format!("Progress: {}", excerpt(&output.text, 320)),
            Some(Message::ToolCall(call)) => {
                let Some(tool) = &call.tool else { continue };
                let mut args = String::new();
                write_tool_call_args(&mut args, tool);
                format!("Tool {} ({}): {}", tool.name(), call.tool_call_id, excerpt(&args, 240))
            }
            Some(Message::ToolCallResult(result)) => {
                let mut outcome = String::new();
                if let Some(value) = &result.result {
                    write_tool_call_result_content(&mut outcome, value);
                }
                format!("Reported result ({}): {}", result.tool_call_id, excerpt(&outcome, 240))
            }
            _ => continue,
        };
        if notes.len() == 6 { notes.pop_front(); }
        notes.push_back(line);
    }
    if let Some(latest) = history.latest_user_query()
        && !latest.starts_with("Continue the task from Warp conversation ")
    {
        writeln!(text).unwrap();
        write!(text, "Latest request: {}", excerpt(&latest, 500)).unwrap();
    }
    for note in notes { write!(text, "\n{note}").unwrap(); }
    if let Some(todos) = history.active_todo_list() {
        for todo in todos.pending_items().iter().take(4) {
            write!(text, "\nOutstanding: {}", excerpt(&todo.title, 160)).unwrap();
        }
    }
    if let Some(error) = history.status_error_message() {
        write!(text, "\nSource error: {}", excerpt(&error, 360)).unwrap();
    }
    if pane.conversation.is_some() || history.status_error().is_some() {
        text.push_str("\nInspect the workspace for any unconfirmed tool effects before continuing.");
    }
    let mut prompt = TurnPrompt::pin(&text, pane.instructions_path.as_deref())?;
    prompt.display.clone_from(&prompt.text);
    Ok(prompt)
}
