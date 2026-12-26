use super::*;

#[test]
fn accepts_empty_passthrough_args() {
    assert_eq!(
        pre_run(Json(RunHook::default())).unwrap().0,
        RunHookResult::default()
    );
}

#[test]
fn accepts_commands_and_channel_listing() {
    for passthrough_args in [vec!["doctor".into()], vec!["channel".into()]] {
        assert_eq!(
            pre_run(Json(RunHook {
                passthrough_args,
                ..RunHook::default()
            }))
            .unwrap()
            .0,
            RunHookResult::default()
        );
    }
}
