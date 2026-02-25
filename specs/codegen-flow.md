# Codegen Flow

```mermaid
%%{init: {'flowchart': {'nodeSpacing': 20, 'rankSpacing': 30, 'htmlLabels': true, 'useMaxWidth': false, 'wrappingWidth': 300}}}%%
flowchart TD
    A["Start: cargo run --bin codegen<br><code>codegen::main</code>"]
    B["Read WOODPECKER_SERVER env<br><code>api::get_server_url</code>"]
    C["GET /version<br><code>api::fetch_version</code>"]
    D["GET /swagger/doc.json<br><code>api::fetch_swagger</code>"]
    E["Parse Swagger JSON<br><code>codegen::parse_swagger</code>"]
    F["Extract target definitions<br><code>codegen::extract_definitions</code>"]
    G["Generate Rust types<br><code>codegen::generate_rust_code</code>"]
    H["Generate settings schema<br><code>codegen::generate_settings_help</code>"]
    I["Write src/schema.rs<br><code>codegen::write_file</code>"]
    J["Write src/settings-schema.yaml<br><code>codegen::write_settings_schema_file</code>"]
    K["Print summary<br><code>codegen::main</code>"]
    L["Done"]

    A --> B --> C --> D --> E --> F
    F --> G --> I --> K
    F --> H --> J --> K
    K --> L
```
