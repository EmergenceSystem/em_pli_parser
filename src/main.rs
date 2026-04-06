use em_filter::{async_trait, AgentConfig, EmFilterError, Filter, FilterRunner};
use serde_json::{json, Value};

struct PliParserAgent;

#[async_trait]
impl Filter for PliParserAgent {
    async fn handle(&mut self, body: &str) -> Result<Value, EmFilterError> {
        tracing::info!(len = body.len(), "parsing pli source");
        let tree = pliparser::parse(body.to_string());
        let tree_val = serde_json::to_value(&tree)?;
        Ok(json!([{
            "type": "aleph_tree",
            "properties": {
                "source_language": "pli",
                "tree": tree_val
            }
        }]))
    }

    fn capabilities(&self) -> Vec<String> {
        vec!["parser".into(), "pli".into()]
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    FilterRunner::new("em_pli_parser", PliParserAgent, AgentConfig::default())
        .run()
        .await
        .unwrap();
}
