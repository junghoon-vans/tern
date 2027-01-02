//! The window-to-native-chat messages used for plugin-owned prompts.

use std::io::{self, Write};

use serde::{Deserialize, Serialize};

/// Native ACP chat advertises tracked submission on the current terminal.
pub const CAPABILITY: &str = "tern_acp_tracked_prompts";
/// The TSP event that submits a tracked prompt instead of a composer draft.
pub const SEND: &str = "tern_acp_tracked_send";
/// Tracked completion reports. Each update carries the submitting window's
/// token.
pub const RESULT: &str = "tern_acp_tracked_result";

/// Whether the JSON prompt fits in a host-to-chat event before queueing it.
pub fn prompt_fits(text: &str) -> bool {
	// The fixed ACP surface and composer IDs, session reference, token and
	// TSP framing (including ConPTY's OSC prefix) together fit in 1 KiB.
	const TEXT_LIMIT: usize = tern_sdk::input::MAX_MESSAGE - 1024;

	// A byte takes at most six bytes in a JSON string, plus the quotes.
	if text.len() <= (TEXT_LIMIT - 2) / 6 {
		return true;
	}
	if text.len() > TEXT_LIMIT - 2 {
		return false;
	}

	struct Budget(usize);

	impl Write for Budget {
		fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
			self.0 = self
				.0
				.checked_sub(bytes.len())
				.ok_or(io::ErrorKind::InvalidData)?;
			Ok(bytes.len())
		}

		fn flush(&mut self) -> io::Result<()> {
			Ok(())
		}
	}

	serde_json::to_writer(Budget(TEXT_LIMIT), text).is_ok()
}

/// The prompt and the exact conversation that may receive it.
#[derive(Deserialize, Serialize)]
pub struct Submit {
	/// An opaque id allocated by the window before admission.
	pub turn_id: String,
	/// The ACP `<agent>:<session>` reference.
	pub session: String,
	/// Text submitted without taking the interactive composer's draft.
	pub text:    String,
}

/// How the exact prompt ended, without falling back to pane state.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Outcome {
	/// The prompt completed, possibly without emitting assistant text.
	Completed {
		/// Text belonging to this prompt only.
		#[serde(skip_serializing_if = "Option::is_none")]
		reply: Option<String>,
	},
	/// The prompt failed after delivery.
	Failed {
		/// Why it failed.
		error: String,
	},
	/// The prompt was cancelled while running.
	Cancelled,
	/// The prompt was not delivered to the requested chat.
	Undelivered,
}

/// A report carries the id even when the prompt never reached the agent.
#[derive(Deserialize, Serialize)]
pub struct Finished<'a> {
	/// The opaque id from the window.
	pub turn_id: &'a str,
	/// How the turn ended.
	#[serde(flatten)]
	pub outcome: Outcome,
}
