use l_05_structs_and_methods::hw_builder::HttpRequest;

#[test]
fn setting_one_option_preserves_required_fields_and_other_defaults() {
    let baseline = HttpRequest::builder(
        String::from("GET"),
        String::from("https://example.com/items"),
    )
    .build();
    let configured = HttpRequest::builder(
        String::from("GET"),
        String::from("https://example.com/items"),
    )
    .user_agent(String::from("RustLearner/1.0"))
    .build();

    assert_eq!(
        configured.method, "GET",
        "необязательный шаг не должен менять метод запроса"
    );
    assert_eq!(
        configured.url, "https://example.com/items",
        "необязательный шаг не должен менять URL"
    );
    assert_eq!(
        configured.user_agent.as_deref(),
        Some("RustLearner/1.0"),
        "указанный User-Agent должен попасть в готовый запрос"
    );
    assert_eq!(
        configured.timeout_secs, baseline.timeout_secs,
        "настройка User-Agent не должна менять таймаут по умолчанию"
    );
    assert_eq!(
        configured.retries, baseline.retries,
        "настройка User-Agent не должна менять число повторов по умолчанию"
    );
}

#[test]
fn repeated_steps_replace_only_their_own_previous_values() {
    let request = HttpRequest::builder(
        String::from("POST"),
        String::from("https://example.com/orders"),
    )
    .user_agent(String::from("FirstAgent"))
    .timeout_secs(30)
    .retries(3)
    .user_agent(String::from("FinalAgent"))
    .timeout_secs(0)
    .retries(0)
    .build();

    assert_eq!(
        request.method, "POST",
        "цепочка настроек должна сохранить обязательный метод"
    );
    assert_eq!(
        request.url, "https://example.com/orders",
        "цепочка настроек должна сохранить обязательный URL"
    );
    assert_eq!(
        request.user_agent.as_deref(),
        Some("FinalAgent"),
        "последний User-Agent должен заменить предыдущий"
    );
    assert_eq!(
        request.timeout_secs,
        Some(0),
        "явно указанный нулевой таймаут не должен теряться"
    );
    assert_eq!(
        request.retries,
        Some(0),
        "явное отключение повторов должно заменить прежнее число"
    );
}

#[test]
fn building_another_request_does_not_change_the_first() {
    let first = HttpRequest::builder(
        String::from("GET"),
        String::from("https://example.com/first"),
    )
    .user_agent(String::from("FirstAgent"))
    .timeout_secs(15)
    .retries(2)
    .build();
    let second = HttpRequest::builder(
        String::from("DELETE"),
        String::from("https://example.com/second"),
    )
    .user_agent(String::from("SecondAgent"))
    .timeout_secs(60)
    .retries(5)
    .build();

    assert_eq!(
        first.method, "GET",
        "первый запрос должен сохранить свой метод"
    );
    assert_eq!(
        first.url, "https://example.com/first",
        "первый запрос должен сохранить свой URL"
    );
    assert_eq!(
        first.user_agent.as_deref(),
        Some("FirstAgent"),
        "первый запрос должен сохранить свой User-Agent"
    );
    assert_eq!(
        first.timeout_secs,
        Some(15),
        "первый запрос должен сохранить свой таймаут"
    );
    assert_eq!(
        first.retries,
        Some(2),
        "первый запрос должен сохранить своё число повторов"
    );
    assert_eq!(
        second.method, "DELETE",
        "второй запрос должен получить свой метод"
    );
    assert_eq!(
        second.url, "https://example.com/second",
        "второй запрос должен получить свой URL"
    );
    assert_eq!(
        second.user_agent.as_deref(),
        Some("SecondAgent"),
        "второй запрос должен получить свой User-Agent"
    );
    assert_eq!(
        second.timeout_secs,
        Some(60),
        "второй запрос должен получить свой таймаут"
    );
    assert_eq!(
        second.retries,
        Some(5),
        "второй запрос должен получить своё число повторов"
    );
}
