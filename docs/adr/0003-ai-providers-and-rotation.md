# AI Providers use one of three protocols and rotate on failure

Each AI Provider is configured with a name, a protocol (OpenAI-compatible chat completions, Anthropic Messages, or Google Gemini), a base URL, a model and a key. Providers are ordered by priority. A Provider Mode setting chooses Failover (first working provider, next on error), Round robin (each working provider in turn), or Every N calls (switch after N calls). If all providers fail, the rules reply is used.

OpenAI-compatible covers Freebuff, OpenAI, OpenRouter, Groq, DeepSeek, Ollama and LM Studio.
