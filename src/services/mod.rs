mod claude_code;

pub use claude_code::ClaudeCode;

use std::future::Future;

use serde_json::Value;

use crate::support::Result;

pub trait ModelClient: Send + Sync {
    fn complete(
        &self,
        model: &str,
        system: &str,
        user: &str,
        schema: &Value,
    ) -> impl Future<Output = Result<Value>> + Send;
}
