//! The slash commands an ACP session advertises
//! (`available_commands_update`): the builtins the session engine executes,
//! then the session's prompt templates and skills. Builtins that drive the
//! terminal UI (`/model`, `/settings`, ...) do nothing in a prompt, so they
//! are left out.

use std::sync::Arc;

use pa_types::daemon::DaemonCommand;
use pa_types::slash_commands::{SlashCommandExecution, SlashCommandRegistry};
use serde_json::{Map, Value};

use super::daemon::DaemonLink;
use super::meta::PrimeAgentEventPhase;
use super::producer::UpdateProducer;
use super::types::{AcpSessionUpdate, AvailableCommand, AvailableCommandInput};

/// A skill always wants the user's request text.
const SKILL_INPUT_HINT: &str = "your request";

/// Fetch the session's commands and publish them as one update: a client
/// may read only the first list, so the builtins go out alone only when the
/// fetch fails.
pub(super) async fn publish_available_commands(
    link: Arc<DaemonLink>,
    daemon_session_id: String,
    producer: Arc<UpdateProducer>,
) {
    let session_commands = link
        .request(DaemonCommand::GetCommands {
            id: None,
            active_session_id: daemon_session_id,
            rest: Map::default(),
        })
        .await
        .ok()
        .filter(|response| response.success)
        .and_then(|response| response.data)
        .unwrap_or(Value::Null);
    let update = AcpSessionUpdate::AvailableCommandsUpdate {
        available_commands: available_commands(&session_commands),
    };
    let _ = producer
        .publish(&update, 0, PrimeAgentEventPhase::Event, None)
        .await;
}

/// The advertised list for one `get_commands` response.
fn available_commands(session_commands: &Value) -> Vec<AvailableCommand> {
    let advertised = |name: &str, description: &str, hint: Option<&str>| AvailableCommand {
        name: name.to_string(),
        description: description.to_string(),
        input: hint.map(|hint| AvailableCommandInput {
            hint: hint.to_string(),
        }),
    };
    let builtins = SlashCommandRegistry::builtin_cached()
        .all()
        .iter()
        .filter(|command| command.execution == SlashCommandExecution::Session)
        .map(|command| advertised(command.name, command.description, command.argument_hint));
    let session = session_commands["commands"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let hint = match entry["source"].as_str() {
                Some("skill") => Some(SKILL_INPUT_HINT),
                _ => entry["argumentHint"].as_str(),
            };
            Some(advertised(
                entry["name"].as_str()?,
                entry["description"].as_str().unwrap_or_default(),
                hint,
            ))
        });
    builtins.chain(session).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn session_builtins_precede_prompt_templates_and_skills() {
        let commands = available_commands(&json!({ "commands": [
            { "name": "review", "source": "prompt", "argumentHint": "<path>", "description": "Review a file" },
            { "name": "skill:pdf", "source": "skill" },
        ] }));
        let names: Vec<&str> = commands
            .iter()
            .map(|command| command.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "compact",
                "refine",
                "goal",
                "autonomous",
                "review",
                "skill:pdf"
            ]
        );
        assert_eq!(
            serde_json::to_value(&commands[4..]).unwrap(),
            json!([
                { "name": "review", "description": "Review a file", "input": { "hint": "<path>" } },
                { "name": "skill:pdf", "description": "", "input": { "hint": "your request" } },
            ])
        );
    }
}
