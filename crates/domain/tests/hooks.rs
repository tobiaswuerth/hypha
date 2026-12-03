use hypha_domain::render::hooks::{blocked, denied};

#[test]
fn a_refused_edit_is_the_answer_claude_code_reads_from_a_pre_tool_use_hook() {
    assert_eq!(
        denied("a holds no claimed task"),
        "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"deny\",\
         \"permissionDecisionReason\":\"a holds no claimed task\"}}\n"
    );
}

#[test]
fn a_blocked_stop_is_the_answer_claude_code_reads_from_a_stop_hook() {
    assert_eq!(
        blocked("save t-0001 first"),
        "{\"decision\":\"block\",\"reason\":\"save t-0001 first\"}\n"
    );
}

#[test]
fn a_reason_is_written_as_a_json_string() {
    assert_eq!(
        blocked("say \"hi\" in C:\\work\n\tthen\r\u{1}stop: grüße"),
        "{\"decision\":\"block\",\"reason\":\"say \\\"hi\\\" in C:\\\\work\\n\\tthen\\r\\u0001stop: grüße\"}\n"
    );
}
