//! The free option: Google's Gemini API with the player's own key.
use crate::{Answer, ROLE};
use serde_json::{json, Value};

pub const API: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";

/// `session` is the id of the previous reply, or empty for a new chat.
pub fn ask(url: &str, key: &str, model: &str, session: &str, message: &str) -> Result<Answer, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("No Gemini key yet. Add it in Settings.".into());
    }
    let mut body = json!({ "model": model, "system_instruction": ROLE, "input": message });
    if !session.is_empty() {
        body["previous_interaction_id"] = session.into();
    }
    let reply = ureq::post(url)
        .timeout(std::time::Duration::from_secs(90))
        .set("x-goog-api-key", key)
        .set("Content-Type", "application/json")
        .send_string(&body.to_string());
    match reply {
        Ok(r) => read(&r.into_string().map_err(|e| format!("Gemini: {e}"))?),
        Err(ureq::Error::Status(429, _)) => Err("Gemini's free limit is used up for now. Try later, or pick Flash-Lite in Settings.".into()),
        Err(ureq::Error::Status(code, r)) => {
            let text = r.into_string().unwrap_or_default();
            let parsed: Value = serde_json::from_str(&text).unwrap_or_default();
            let why = parsed["error"]["message"].as_str().unwrap_or(&text);
            let why: String = why.chars().take(300).collect();
            Err(format!("Gemini ({code}): {why} If this is an old chat, press New chat."))
        }
        Err(_) => Err("Could not reach Gemini. Check your internet.".into()),
    }
}

fn read(text: &str) -> Result<Answer, String> {
    let v: Value = serde_json::from_str(text).map_err(|_| "Gemini sent something unreadable.")?;
    let out: String = v["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s["type"] == "model_output")
        .flat_map(|s| s["content"].as_array().into_iter().flatten())
        .filter_map(|c| c["text"].as_str())
        .collect();
    if out.is_empty() {
        return Err("Gemini gave no answer. Try again.".into());
    }
    Ok(Answer { text: out, session: v["id"].as_str().unwrap_or_default().to_string(), api_key: false })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// A one-request stand-in server. Returns its address and what it received.
    fn fake(status: &str, body: &str) -> (String, std::thread::JoinHandle<String>) {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        let reply = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        let seen = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            let mut got = Vec::new();
            let mut buf = [0; 4096];
            while !String::from_utf8_lossy(&got).contains("\"system_instruction\"") || !got.ends_with(b"}") {
                let n = stream.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
            }
            stream.write_all(reply.as_bytes()).unwrap();
            String::from_utf8_lossy(&got).into_owned()
        });
        (url, seen)
    }

    #[test]
    fn sends_key_and_history_and_reads_the_reply() {
        let (url, seen) = fake("200 OK", r#"{"id":"v1_b","steps":[{"type":"thought"},{"type":"model_output","content":[{"type":"text","text":"Wear it."}]}]}"#);
        let a = ask(&url, " k1 ", "gemini-3.8-flash", "v1_a", "should I?").unwrap();
        assert_eq!((a.text.as_str(), a.session.as_str()), ("Wear it.", "v1_b"));
        let request = seen.join().unwrap();
        assert!(request.contains("x-goog-api-key: k1") && request.contains("\"previous_interaction_id\":\"v1_a\""));
    }

    #[test]
    fn explains_the_free_limit() {
        let (url, _) = fake("429 Too Many Requests", "{}");
        assert!(ask(&url, "k", "m", "", "hi").unwrap_err().contains("free limit"));
    }
}
