//! Provider, model and request configuration.
mod registry;
use crate::inference::Handle;
pub use crate::inference::retry_config::RetryConfig;
pub use registry::ModelRegistryConfig;
pub(crate) use registry::compile_request;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_aux::field_attributes::deserialize_bool_from_anything;

#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
#[serde(default)]
pub struct CommonModelFields {
    #[schemars(description = "Model ID (without provider prefix).")]
    #[parameter(skip)]
    pub model: String,
    #[serde(default)]
    #[schemars(description = "Fallback models tried in order if the primary fails.")]
    #[parameter(skip)]
    pub fallbacks: Vec<ModelGroupConfig>,
    #[serde(default)]
    #[schemars(description = "Maximum tokens to generate per response.")]
    #[parameter(
        bedrock = "inferenceConfig.maxTokens",
        open_ai_chat = "max_completion_tokens",
        responses = "max_output_tokens",
        gemini = "generationConfig.maxOutputTokens",
        ollama = "options.num_predict"
    )]
    pub max_tokens: Option<u64>,
    #[serde(default)]
    #[schemars(description = "Sampling temperature (0.0-2.0).")]
    #[parameter(
        bedrock = "inferenceConfig.temperature",
        gemini = "generationConfig.temperature",
        ollama = "options.temperature"
    )]
    pub temperature: Option<f64>,
    #[serde(default)]
    #[schemars(description = "Context window size override.")]
    #[parameter(skip)]
    pub context_window: Option<usize>,
    #[serde(default)]
    #[schemars(description = "Retry configuration for this model group.")]
    #[parameter(skip)]
    pub retry: RetryConfig,
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    #[schemars(description = "Additional native request parameters for the selected protocol.")]
    #[parameter(skip)]
    pub extra_params: serde_json::Map<String, serde_json::Value>,
}

#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
#[serde(default, deny_unknown_fields)]
pub struct AnthropicThinking {
    #[serde(rename = "type")]
    #[schemars(description = "'enabled' or 'disabled'.")]
    pub thinking_type: String,
    #[serde(default)]
    #[schemars(description = "Token budget for thinking (required when type is 'enabled').")]
    pub budget_tokens: Option<u64>,
}

#[serde_with::skip_serializing_none]
#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
pub struct OpenAICompatParams {
    pub top_p: Option<f64>,
    #[parameter(responses = false)]
    pub min_p: Option<f64>,
    #[parameter(responses = false)]
    pub frequency_penalty: Option<f64>,
    #[parameter(responses = false)]
    pub presence_penalty: Option<f64>,
    #[parameter(responses = false)]
    pub seed: Option<i64>,
    #[parameter(responses = "max_output_tokens")]
    pub max_completion_tokens: Option<u64>,
    #[schemars(description = "Reasoning effort level (e.g. 'low', 'medium', 'high').")]
    #[parameter(responses = "reasoning.effort")]
    pub reasoning_effort: Option<String>,
    #[parameter(responses = false)]
    pub logprobs: Option<bool>,
    pub top_logprobs: Option<u64>,
    #[parameter(responses = false)]
    pub stop: Option<Vec<String>>,
}

#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata)]
#[parameter(crate = "crate")]
#[serde(deny_unknown_fields)]
pub struct GeminiThinkingConfig {
    #[parameter(path = "thinkingBudget")]
    pub thinking_budget: u64,
    #[parameter(path = "includeThoughts")]
    pub include_thoughts: Option<bool>,
}

#[serde_with::skip_serializing_none]
#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
pub struct AnthropicParams {
    #[parameter(nested)]
    pub thinking: Option<AnthropicThinking>,
    pub top_p: Option<f64>,
    pub top_k: Option<u64>,
    pub stop_sequences: Option<Vec<String>>,
}

#[serde_with::skip_serializing_none]
#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
#[parameter(prefix = "options")]
pub struct OllamaParams {
    #[parameter(root)]
    pub think: Option<bool>,
    pub num_ctx: Option<u64>,
    pub num_predict: Option<u64>,
    pub num_batch: Option<u64>,
    pub num_keep: Option<i64>,
    pub num_thread: Option<u64>,
    pub num_gpu: Option<u64>,
    pub top_k: Option<u64>,
    pub top_p: Option<f64>,
    pub min_p: Option<f64>,
    pub repeat_penalty: Option<f64>,
    pub repeat_last_n: Option<i64>,
    pub frequency_penalty: Option<f64>,
    pub presence_penalty: Option<f64>,
    pub mirostat: Option<u64>,
    pub mirostat_eta: Option<f64>,
    pub mirostat_tau: Option<f64>,
    pub tfs_z: Option<f64>,
    pub seed: Option<i64>,
    pub stop: Option<Vec<String>>,
    pub use_mmap: Option<bool>,
    pub use_mlock: Option<bool>,
}

#[serde_with::skip_serializing_none]
#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
#[parameter(prefix = "generationConfig")]
pub struct GeminiParams {
    #[parameter(path = "thinkingConfig", nested)]
    pub thinking_config: Option<GeminiThinkingConfig>,
    #[parameter(path = "topP")]
    pub top_p: Option<f64>,
    #[parameter(path = "topK")]
    pub top_k: Option<u64>,
    #[parameter(path = "stopSequences")]
    pub stop_sequences: Option<Vec<String>>,
    #[parameter(path = "candidateCount")]
    pub candidate_count: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OpenAiApi {
    #[default]
    ChatCompletions,
    Responses,
}

/// Stable request protocol names persisted in YAML and returned by authoring APIs.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, JsonSchema, PartialEq, Eq, Hash)]
pub enum ApiSurface {
    #[serde(
        rename = "completions",
        alias = "chat_completions",
        alias = "openai-chat-completions"
    )]
    Completions,
    #[serde(rename = "responses", alias = "openai-responses")]
    Responses,
    #[serde(rename = "anthropic-messages")]
    AnthropicMessages,
    #[serde(rename = "google-generate-content")]
    GoogleGenerateContent,
    #[serde(rename = "amazon-bedrock-converse")]
    AmazonBedrockConverse,
    #[serde(rename = "cohere-chat")]
    CohereChat,
    #[serde(rename = "ollama")]
    Ollama,
    #[serde(rename = "huggingface")]
    HuggingFace,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, JsonSchema, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum AdapterId {
    Openai,
    Anthropic,
    Gemini,
    Bedrock,
    Cohere,
    Ollama,
    Huggingface,
}

impl AdapterId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Openai => "openai",
            Self::Anthropic => "anthropic",
            Self::Gemini => "gemini",
            Self::Bedrock => "bedrock",
            Self::Cohere => "cohere",
            Self::Ollama => "ollama",
            Self::Huggingface => "huggingface",
        }
    }
}

impl From<OpenAiApi> for ApiSurface {
    fn from(value: OpenAiApi) -> Self {
        match value {
            OpenAiApi::ChatCompletions => Self::Completions,
            OpenAiApi::Responses => Self::Responses,
        }
    }
}

impl TryFrom<ApiSurface> for OpenAiApi {
    type Error = &'static str;

    fn try_from(value: ApiSurface) -> Result<Self, Self::Error> {
        match value {
            ApiSurface::Completions => Ok(Self::ChatCompletions),
            ApiSurface::Responses => Ok(Self::Responses),
            _ => Err("protocol is not an OpenAI request surface"),
        }
    }
}

#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "provider")]
pub enum ProviderModel {
    #[serde(rename = "bedrock")]
    Bedrock {
        #[serde(flatten)]
        params: BedrockParams,
    },
    #[serde(rename = "anthropic")]
    Anthropic {
        #[serde(flatten)]
        params: AnthropicParams,
    },
    #[serde(rename = "ollama")]
    Ollama {
        #[serde(flatten)]
        params: OllamaParams,
    },
    #[serde(rename = "openai")]
    OpenAI {
        api: Option<OpenAiApi>,
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "groq")]
    Groq {
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "openrouter")]
    OpenRouter {
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "deepseek")]
    DeepSeek {
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "xai")]
    XAI {
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "together")]
    Together {
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "hyperbolic")]
    Hyperbolic {
        #[serde(flatten)]
        params: OpenAICompatParams,
    },
    #[serde(rename = "gemini")]
    Gemini {
        #[serde(flatten)]
        params: GeminiParams,
    },
    #[serde(rename = "generic")]
    #[default]
    Generic,
    #[serde(skip)]
    #[schemars(skip)]
    Custom { name: String },
}

impl From<&str> for ProviderModel {
    fn from(name: &str) -> Self {
        Self::from_name(name)
    }
}

impl From<String> for ProviderModel {
    fn from(name: String) -> Self {
        Self::from_name(&name)
    }
}

impl ProviderModel {
    pub fn from_name(name: &str) -> Self {
        match name {
            "bedrock" => Self::Bedrock {
                params: Default::default(),
            },
            "anthropic" => Self::Anthropic {
                params: Default::default(),
            },
            "ollama" => Self::Ollama {
                params: Default::default(),
            },
            "openai" => Self::OpenAI {
                api: None,
                params: Default::default(),
            },
            "groq" => Self::Groq {
                params: Default::default(),
            },
            "openrouter" => Self::OpenRouter {
                params: Default::default(),
            },
            "deepseek" => Self::DeepSeek {
                params: Default::default(),
            },
            "xai" => Self::XAI {
                params: Default::default(),
            },
            "together" => Self::Together {
                params: Default::default(),
            },
            "hyperbolic" => Self::Hyperbolic {
                params: Default::default(),
            },
            "gemini" => Self::Gemini {
                params: Default::default(),
            },
            "generic" => Self::Generic,
            name => Self::Custom {
                name: name.to_string(),
            },
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Bedrock { .. } => "bedrock",
            Self::Anthropic { .. } => "anthropic",
            Self::Ollama { .. } => "ollama",
            Self::OpenAI { .. } => "openai",
            Self::Groq { .. } => "groq",
            Self::OpenRouter { .. } => "openrouter",
            Self::DeepSeek { .. } => "deepseek",
            Self::XAI { .. } => "xai",
            Self::Together { .. } => "together",
            Self::Hyperbolic { .. } => "hyperbolic",
            Self::Gemini { .. } => "gemini",
            Self::Generic => "generic",
            Self::Custom { name } => name,
        }
    }
}

#[serde_with::skip_serializing_none]
#[derive(
    Debug, Clone, Default, Deserialize, Serialize, JsonSchema, frona_derive::ParameterMetadata,
)]
#[parameter(crate = "crate")]
#[serde(default, deny_unknown_fields)]
#[parameter(prefix = "inferenceConfig")]
pub struct BedrockParams {
    #[parameter(path = "topP")]
    pub top_p: Option<f64>,
    #[parameter(path = "stopSequences")]
    pub stop_sequences: Option<Vec<String>>,
}

#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct ModelSettings {
    pub thinking: Option<AnthropicThinking>,
    pub top_p: Option<f64>,
    pub top_k: Option<u64>,
    pub stop_sequences: Option<Vec<String>>,
    pub think: Option<bool>,
    pub num_ctx: Option<u64>,
    pub num_predict: Option<u64>,
    pub num_batch: Option<u64>,
    pub num_keep: Option<i64>,
    pub num_thread: Option<u64>,
    pub num_gpu: Option<u64>,
    pub min_p: Option<f64>,
    pub repeat_penalty: Option<f64>,
    pub repeat_last_n: Option<i64>,
    pub frequency_penalty: Option<f64>,
    pub presence_penalty: Option<f64>,
    pub mirostat: Option<u64>,
    pub mirostat_eta: Option<f64>,
    pub mirostat_tau: Option<f64>,
    pub tfs_z: Option<f64>,
    pub seed: Option<i64>,
    pub stop: Option<Vec<String>>,
    pub use_mmap: Option<bool>,
    pub use_mlock: Option<bool>,
    pub max_completion_tokens: Option<u64>,
    pub reasoning_effort: Option<String>,
    pub logprobs: Option<bool>,
    pub top_logprobs: Option<u64>,
    pub thinking_config: Option<GeminiThinkingConfig>,
    pub candidate_count: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ModelGroupConfig {
    pub provider: Handle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api: Option<ApiSurface>,
    #[serde(flatten)]
    pub common: CommonModelFields,
    #[serde(flatten)]
    pub settings: ModelSettings,
}

impl Default for ModelGroupConfig {
    fn default() -> Self {
        Self {
            provider: Handle::const_validated("generic"),
            api: None,
            common: CommonModelFields::default(),
            settings: ModelSettings::default(),
        }
    }
}

impl ModelGroupConfig {
    pub fn common(&self) -> &CommonModelFields {
        &self.common
    }

    pub fn provider_name(&self) -> &str {
        self.provider.as_str()
    }
}

#[derive(Clone, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct ModelProviderConfig {
    #[schemars(description = "API key for this provider. Supports ${ENV_VAR} references.")]
    pub api_key: Option<String>,
    #[schemars(description = "Custom base URL for this provider's API.")]
    pub base_url: Option<String>,
    #[serde(
        default = "serde_aux::prelude::bool_true",
        deserialize_with = "deserialize_bool_from_anything"
    )]
    #[schemars(description = "Whether this provider is enabled.")]
    pub enabled: bool,
    #[schemars(description = "Provider brand. Legacy entries infer it from the map key.")]
    pub provider: Option<String>,
    #[schemars(description = "Compiled logical adapter used for dynamic or direct-YAML brands.")]
    pub adapter: Option<AdapterId>,
    pub aws_profile: Option<String>,
    pub aws_region: Option<String>,
    pub azure_credential: Option<String>,
    #[serde(flatten)]
    pub attributes: serde_json::Map<String, serde_json::Value>,
}

impl std::fmt::Debug for ModelProviderConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ModelProviderConfig")
            .field("provider", &self.provider)
            .field("adapter", &self.adapter)
            .field("enabled", &self.enabled)
            .field("api_key", &self.api_key.as_ref().map(|_| "[REDACTED]"))
            .finish_non_exhaustive()
    }
}

impl Default for ModelProviderConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: None,
            enabled: true,
            provider: None,
            adapter: None,
            aws_profile: None,
            aws_region: None,
            azure_credential: None,
            attributes: serde_json::Map::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct InferenceConfig {
    #[schemars(description = "Maximum number of tool-use turns per inference loop.")]
    pub max_tool_turns: usize,
    #[schemars(
        description = "Maximum concurrent tool calls per response. Defaults to available CPUs clamped to 2–8. Set to 1 for sequential execution."
    )]
    pub max_concurrent_tool_calls: std::num::NonZeroUsize,
    #[schemars(
        description = "Milliseconds to wait for remaining tool calls after the first result in a batch. A lone call waits until completion or steering."
    )]
    #[serde(alias = "tool_max_wait_ms")]
    pub tool_batch_grace_ms: u64,
    #[schemars(description = "Default max tokens when not specified by model group.")]
    pub default_max_tokens: u64,
    #[schemars(description = "Percentage of context window usage that triggers compaction.")]
    pub compaction_trigger_pct: usize,
    #[schemars(description = "Percentage of history to keep after truncation.")]
    pub history_truncation_pct: usize,
    #[schemars(
        description = "Model ids to force as vision-capable, overriding the catalog. Matches the model id (e.g. \"deepseek-v4-flash\"), a \"provider/model\" pair, or a vendor-prefixed suffix."
    )]
    pub vision_models: Vec<String>,
    #[schemars(
        description = "Model ids to force as text-only (no image input), overriding the catalog. Same matching as vision_models. Wins over the catalog and over vision_models."
    )]
    pub text_only_models: Vec<String>,
    #[schemars(
        description = "When a model's image support is unknown (absent from the catalog and both override lists), treat it as text-only so images are transcribed or stripped instead of risking a provider 404. Default false."
    )]
    pub transcribe_when_vision_unknown: bool,
    #[schemars(
        description = "Most model calls one run may make: one chat turn, or every turn of a task. 0 = unlimited. A backstop against runaway loops; max_tool_turns is the per-loop limit."
    )]
    pub max_model_calls: u64,
    #[schemars(
        description = "Most tool calls one run may make: one chat turn, or every turn of a task. 0 = unlimited."
    )]
    pub max_tool_calls: u64,
    #[schemars(
        description = "Most tokens one run may use, counting every call's input and output: one chat turn, or every turn of a task. Long histories on large-context models count in full each call, so this needs to be generous. 0 = unlimited."
    )]
    pub max_run_tokens: u64,
}

impl InferenceConfig {
    /// The admission limits for one run. `0` disables a dimension.
    pub fn budget_limits(&self) -> crate::harness::budget::BudgetLimits {
        let limit = |value: u64| (value > 0).then_some(value);
        crate::harness::budget::BudgetLimits {
            model_attempts: limit(self.max_model_calls),
            tool_calls: limit(self.max_tool_calls),
            tokens: limit(self.max_run_tokens),
            ..crate::harness::budget::BudgetLimits::default()
        }
    }
}

impl Default for InferenceConfig {
    fn default() -> Self {
        Self {
            max_tool_turns: 200,
            max_concurrent_tool_calls: default_tool_concurrency(),
            tool_batch_grace_ms: 30_000,
            default_max_tokens: 8192,
            compaction_trigger_pct: 80,
            history_truncation_pct: 90,
            vision_models: Vec::new(),
            text_only_models: Vec::new(),
            transcribe_when_vision_unknown: false,
            // The engine's own defaults (64 calls, 256 tools, 1M tokens) cut off
            // ordinary long turns: with a large-context model each call carries
            // the whole history, so a few calls spend a million tokens. These
            // stay finite so a loop that never converges is still stopped.
            max_model_calls: 500,
            max_tool_calls: 2_000,
            max_run_tokens: 50_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CredentialMethod {
    ApiKey,
    Oauth,
    Aws,
    AzureEntra,
    Anonymous,
}

impl CredentialMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ApiKey => "api_key",
            Self::Oauth => "oauth",
            Self::Aws => "aws",
            Self::AzureEntra => "azure_entra",
            Self::Anonymous => "anonymous",
        }
    }
}

/// Tool work is commonly I/O-bound: allow overlap even on one CPU, but cap the
/// default fan-out on large hosts. Explicit configuration may exceed this cap.
pub fn default_tool_concurrency() -> std::num::NonZeroUsize {
    std::num::NonZeroUsize::new(
        std::thread::available_parallelism()
            .map_or(2, |cpus| cpus.get())
            .clamp(2, 8),
    )
    .unwrap()
}

#[cfg(test)]
mod budget_limit_tests {
    use super::*;

    #[test]
    fn a_run_may_use_far_more_than_the_engines_built_in_allowance() {
        let defaults = crate::harness::budget::BudgetLimits::default();
        let limits = InferenceConfig::default().budget_limits();
        // A few calls on a large-context model carry the whole history each time;
        // the engine's own 1M-token allowance ended ordinary turns.
        assert!(limits.tokens.unwrap() > defaults.tokens.unwrap() * 10);
        assert!(limits.model_attempts.unwrap() > defaults.model_attempts.unwrap());
        assert!(limits.tool_calls.unwrap() > defaults.tool_calls.unwrap());
        // The per-loop turn limit still applies first.
        assert!(limits.model_attempts.unwrap() > InferenceConfig::default().max_tool_turns as u64);
    }

    #[test]
    fn zero_disables_a_limit_and_a_value_sets_it() {
        let config = InferenceConfig {
            max_model_calls: 0,
            max_tool_calls: 7,
            max_run_tokens: 0,
            ..InferenceConfig::default()
        };
        let limits = config.budget_limits();
        assert_eq!(limits.model_attempts, None);
        assert_eq!(limits.tool_calls, Some(7));
        assert_eq!(limits.tokens, None);
    }

    #[test]
    fn the_limits_load_from_a_model_groups_inference_section() {
        let config: InferenceConfig =
            serde_yaml::from_str("max_run_tokens: 123\nmax_model_calls: 9").unwrap();
        assert_eq!(config.max_run_tokens, 123);
        assert_eq!(config.max_model_calls, 9);
        assert_eq!(
            config.max_tool_calls,
            InferenceConfig::default().max_tool_calls
        );
    }
}
