//! Dump generated files for a sample manifest into ./dump-out.
//!
//! Used during development to feed the output into `cargo check` and verify
//! it compiles against the real rmcp.

fn main() {
    let m = mcpgen_core::Manifest {
        name: "weather-server".into(),
        version: "0.1.0".into(),
        description: Some("Weather over MCP".into()),
        transport: mcpgen_core::Transport::Stdio,
        tools: vec![mcpgen_core::Tool {
            name: "get_weather".into(),
            description: Some("Get the weather of a city".into()),
            input: serde_json::json!({
                "type": "object",
                "required": ["city"],
                "properties": {
                    "city": { "type": "string", "description": "City of interest" },
                    "date": { "type": "string" }
                }
            }),
            output: None,
        }],
        resources: vec![],
        prompts: vec![],
    };
    let files = mcpgen_gen::generate(mcpgen_gen::Language::Rust, &m);
    for f in &files {
        let p = std::path::Path::new("dump-out").join(&f.path);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&p, &f.contents).unwrap();
        println!("wrote {}", p.display());
    }
}
