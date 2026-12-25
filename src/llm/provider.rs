//! LLM provider resolution based on environment configuration.
//!
//! The provider factory selects between mock and real LLM implementations
//! based on the `FEOTEST_LLM_MODE` environment variable. This enables
//! the same test code to run against either a cost-free mock (for
//! framework demonstration) or real LLM providers (for production baselines).

use crate::llm::ChatLlm;
use std::sync::OnceLock;

use crate::llm::real::RoutingChatLlm;
use mavai_mock_lm::{Config, Server};

/// The resolved LLM operating mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmMode {
    /// Use the loopback mock server (default). No API keys required.
    Mock,
    /// Use real LLM providers. Requires API keys in environment variables.
    Real,
}

impl std::fmt::Display for LlmMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mock => write!(f, "mock"),
            Self::Real => write!(f, "real"),
        }
    }
}

/// Factory for creating LLM instances based on environment configuration.
///
/// Resolution order:
/// 1. Environment variable `FEOTEST_LLM_MODE`
/// 2. Default: `mock`
///
/// # Examples
///
/// ```
/// use feotest_examples::llm::{ChatLlmProvider, LlmMode};
///
/// // In default configuration, resolves to mock mode
/// let mode = ChatLlmProvider::resolved_mode();
/// // mode is Mock unless FEOTEST_LLM_MODE=real is set
///
/// let llm = ChatLlmProvider::resolve();
/// let response = llm.chat("system", "hello", "gpt-4o-mini", 0.3);
/// assert!(!response.content().is_empty());
/// ```
pub struct ChatLlmProvider;

impl ChatLlmProvider {
    /// Resolves the configured LLM mode.
    ///
    /// # Panics
    /// Panics if a non-empty mode is neither mock nor real.
    #[must_use]
    pub fn resolved_mode() -> LlmMode {
        match std::env::var("FEOTEST_LLM_MODE") {
            Ok(mode) if mode.eq_ignore_ascii_case("real") => LlmMode::Real,
            Ok(mode) if mode.is_empty() || mode.eq_ignore_ascii_case("mock") => LlmMode::Mock,
            Err(std::env::VarError::NotPresent) => LlmMode::Mock,
            _ => panic!("FEOTEST_LLM_MODE must be mock or real"),
        }
    }

    /// Whether the resolved mode is mock.
    ///
    /// # Panics
    /// Panics on an invalid mode, as does [`Self::resolved_mode`].
    #[must_use]
    pub fn is_mock_mode() -> bool {
        Self::resolved_mode() == LlmMode::Mock
    }

    /// Whether the resolved mode is real.
    ///
    /// # Panics
    /// Panics on an invalid mode, as does [`Self::resolved_mode`].
    #[must_use]
    pub fn is_real_mode() -> bool {
        Self::resolved_mode() == LlmMode::Real
    }

    /// Creates a new LLM instance based on the resolved mode.
    ///
    /// - **Mock mode**: uses the seeded shopping-basket model on loopback.
    /// - **Real mode**: returns a [`RoutingChatLlm`] that routes to
    ///   `OpenAI` or Anthropic based on model name.
    ///
    /// # Panics
    ///
    /// Panics if the mode, mock endpoint, server or HTTP client cannot be configured.
    #[must_use]
    pub fn resolve() -> Box<dyn ChatLlm> {
        match Self::resolved_mode() {
            LlmMode::Mock => {
                static SERVER: OnceLock<Server> = OnceLock::new();
                let endpoint = std::env::var("MAVAI_LLM_ENDPOINT").unwrap_or_else(|_| {
                    let server = SERVER.get_or_init(Self::start_mock);
                    format!("{}/v1/chat/completions", server.url())
                });
                Self::mock_at(&endpoint)
            }
            LlmMode::Real => Box::new(RoutingChatLlm::new()),
        }
    }

    /// Starts an isolated server with the same seeded configuration as the examples.
    ///
    /// # Panics
    /// Panics if the packaged fixture is invalid or the loopback listener cannot start.
    #[must_use]
    pub fn start_mock() -> Server {
        let config = Config::from_text(include_str!("../../examples/mock-models.yaml"))
            .expect("invalid shopping-basket mock configuration");
        Server::start(config).expect("cannot start mavai-mock-lm on loopback")
    }

    /// Constructs a chat client bound to an existing loopback mock endpoint.
    ///
    /// # Panics
    /// Panics if the endpoint is not an HTTP loopback URL or the client cannot start.
    #[must_use]
    pub fn mock_at(endpoint: &str) -> Box<dyn ChatLlm> {
        Box::new(RoutingChatLlm::for_mock(endpoint))
    }
}
