use serde::{Deserialize, Serialize};

// Testing untagged enum serialization
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum TestStatus {
    Started,
    Failed { message: String },
    ToolUseLimitReached,
}

// Testing tagged enum 
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum TestStatusTagged {
    Started,
    Failed { message: String },
    ToolUseLimitReached,
}

fn main() {
    // Test untagged
    let s1 = TestStatus::Started;
    println\!("Untagged Started: {}", serde_json::to_string(&s1).unwrap_or("FAILED".to_string()));
    
    let s2 = TestStatus::ToolUseLimitReached;
    println\!("Untagged ToolUseLimitReached: {}", serde_json::to_string(&s2).unwrap_or("FAILED".to_string()));
    
    // Test tagged
    let s3 = TestStatusTagged::Started;
    println\!("Tagged Started: {}", serde_json::to_string(&s3).unwrap());
    
    let s4 = TestStatusTagged::ToolUseLimitReached;
    println\!("Tagged ToolUseLimitReached: {}", serde_json::to_string(&s4).unwrap());
}
