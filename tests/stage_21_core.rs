use std::io::Write;
use std::process::{Command as ProcessCommand, Stdio};

use forge::{
    execute, greeting, handle, load, run, save, step, Command, Event, ForgeError, Ingot, Item,
    Order, OrderQueue, State, Stock, Work, ROOM_HEAT,
};

#[test]
fn step_coal_commands_return_coal_event_and_display() {
    let state = State::new();
    let (state, event) = step(state, Command::ShowCoal);
    assert_eq!(event, Event::Coal(0));
    assert_eq!(event.to_string(), "угля: 0");

    let (state, event) = step(state, Command::AddCoal(5));
    assert_eq!(event, Event::Coal(5));
    assert_eq!(event.to_string(), "угля: 5");
    assert_eq!(state.coal, 5);

    let (state, event) = step(state, Command::TakeCoal(2));
    assert_eq!(event, Event::Coal(3));
    assert_eq!(event.to_string(), "угля: 3");
    assert_eq!(state.coal, 3);
}

#[test]
fn step_tick_and_status_return_forge_event_and_display() {
    let state = State::new();
    let (state, event) = step(state, Command::Status);
    assert_eq!(event, Event::Forge(ROOM_HEAT));
    assert_eq!(event.to_string(), "горн: 20°, не светится");

    let (state, _) = step(state, Command::AddCoal(6));
    let (state, event) = step(state, Command::Tick(6));
    assert_eq!(event, Event::Forge(920));
    assert_eq!(event.to_string(), "горн: 920°, оранжевый");
    assert_eq!(state.coal, 0);
    assert_eq!(state.heat, 920);
}

#[test]
fn rejected_commands_return_untouched_state() {
    let mut base = State::new();
    execute(&mut base, "уголь +3").unwrap();
    execute(&mut base, "склад +руда 4").unwrap();
    execute(&mut base, "покупатель Иван подкова 1").unwrap();

    let cases = vec![
        (Command::AddCoal(u32::MAX), ForgeError::TooMuchCoal),
        (
            Command::TakeCoal(10),
            ForgeError::NotEnoughCoal { have: 3, need: 10 },
        ),
        (
            Command::Smelt,
            ForgeError::ColdForge {
                need: 900,
                heat: ROOM_HEAT,
            },
        ),
        (Command::Give(String::new()), ForgeError::NoRecipient),
        (Command::Give("Ирма".into()), ForgeError::EmptyAnvil),
        (Command::Forge(String::new()), ForgeError::BadName),
        (Command::Forge("подкова".into()), ForgeError::EmptyAnvil),
        (Command::StartWork, ForgeError::EmptyAnvil),
        (
            Command::HeatWork,
            ForgeError::WrongStep {
                action: "нагреть".into(),
                state: "заготовки нет".into(),
            },
        ),
        (
            Command::Hammer("меч".into()),
            ForgeError::WrongStep {
                action: "ковать".into(),
                state: "заготовки нет".into(),
            },
        ),
        (
            Command::Quench,
            ForgeError::WrongStep {
                action: "закалить".into(),
                state: "заготовки нет".into(),
            },
        ),
        (
            Command::Deliver,
            ForgeError::WrongStep {
                action: "сдать".into(),
                state: "заготовки нет".into(),
            },
        ),
        (
            Command::StoreAdd {
                material: "руда".into(),
                amount: u32::MAX,
            },
            ForgeError::StoreFull("руда".into()),
        ),
        (
            Command::StoreTake {
                material: "руда".into(),
                amount: 10,
            },
            ForgeError::NotEnough {
                material: "руда".into(),
                have: 4,
                need: 10,
            },
        ),
        (
            Command::Order {
                item: "подкова".into(),
                count: 0,
            },
            ForgeError::OrderSize,
        ),
        (
            Command::Order {
                item: "подкова".into(),
                count: 5,
            },
            ForgeError::OrderFailed { item: 1 },
        ),
        (
            Command::Price {
                item: "сапоги".into(),
                quality: 5,
            },
            ForgeError::NoPrice("сапоги".into()),
        ),
        (
            Command::Customer {
                customer: "Иван".into(),
                item: "сапоги".into(),
                quantity: 1,
            },
            ForgeError::NoPrice("сапоги".into()),
        ),
    ];

    for (command, expected_err) in cases {
        let before = base.clone();
        let (after, event) = step(base.clone(), command);
        assert_eq!(event, Event::Rejected(expected_err.clone()));
        assert_eq!(event.to_string(), expected_err.to_string());
        assert_eq!(after, before);
    }
}

#[test]
fn rejected_work_steps_preserve_existing_work_and_anvil() {
    let mut state = State::new();
    execute(&mut state, "уголь +6").unwrap();
    execute(&mut state, "тик 6").unwrap();
    execute(&mut state, "выплавить").unwrap();

    let before_busy = state.clone();
    let (after, event) = step(state.clone(), Command::Smelt);
    assert_eq!(event, Event::Rejected(ForgeError::AnvilBusy(1)));
    assert_eq!(after, before_busy);

    execute(&mut state, "заготовка").unwrap();
    let before_work = state.clone();
    let (after, event) = step(state.clone(), Command::Quench);
    assert_eq!(
        event,
        Event::Rejected(ForgeError::WrongStep {
            action: "закалить".into(),
            state: "заготовка холодная".into(),
        })
    );
    assert_eq!(after, before_work);

    // Остужаем горн и проверяем отказ нагрева без потери заготовки.
    execute(&mut state, "тик 5").unwrap();
    let before_cold = state.clone();
    let (after, event) = step(state.clone(), Command::HeatWork);
    assert_eq!(event, Event::Rejected(ForgeError::NotForgeable(state.heat)));
    assert_eq!(after, before_cold);
}

#[test]
fn execute_and_run_wrap_step_and_roundtrip_save_load() {
    let mut state = State::new();
    assert_eq!(handle(&mut state, "уголь +6"), "угля: 6");
    assert_eq!(handle(&mut state, "тик 6"), "горн: 920°, оранжевый");
    assert_eq!(handle(&mut state, "выплавить"), "выплавлен слиток №1");
    assert_eq!(handle(&mut state, "заготовка"), "заготовка из слитка №1");
    assert_eq!(handle(&mut state, "нагреть"), "заготовка нагрета");
    assert_eq!(
        handle(&mut state, "ковать подкова"),
        "выковано: подкова, качество 5"
    );
    assert_eq!(
        handle(&mut state, "закалить"),
        "закалено: подкова, качество 7"
    );
    assert_eq!(handle(&mut state, "сдать"), "сдано: подкова, качество 7");

    let before = state.clone();
    assert_eq!(
        run(&mut state, Command::TakeCoal(1)),
        Err(ForgeError::NotEnoughCoal { have: 0, need: 1 })
    );
    assert_eq!(state, before);

    assert_eq!(
        execute(&mut state, "склад +железо 10"),
        Ok("на складе железо: 10".into())
    );
    assert_eq!(
        execute(&mut state, "покупатель Аня подкова 1"),
        Ok("в очереди: Аня, подкова × 1".into())
    );

    let saved = save(&state);
    let restored = load(&saved).expect("сохранение должно загружаться обратно");
    assert_eq!(restored, state);
    assert!(!format!("{restored:?}").is_empty());

    // Проверяем Debug/Clone/PartialEq на всех вложенных типах напрямую.
    let ingot = Ingot { mark: 1 };
    let item = Item::new("подкова", 7).unwrap();
    let mut stock = Stock::new();
    stock.push(item.clone());
    let mut queue = OrderQueue::new();
    queue.push(Order {
        customer: "Аня".into(),
        item: "подкова".into(),
        quantity: 1,
        price_each: forge::Grosh(17),
    });
    assert_eq!(Work::Blank(ingot.clone()), Work::Blank(ingot));
    assert_eq!(stock.clone(), stock);
    assert_eq!(queue.clone(), queue);
}

#[test]
fn cli_flags_behave_as_specified() {
    let bin = env!("CARGO_BIN_EXE_forge");

    // --version
    let out = ProcessCommand::new(bin).arg("--version").output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "forge 0.1.0\n");

    // --unknown -> stderr + exit code 2
    let out = ProcessCommand::new(bin).arg("--bogus").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("неизвестный флаг: --bogus"),
        "stderr: {stderr}"
    );

    // default (with greeting)
    let mut child = ProcessCommand::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all("уголь +3\n".as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{}\nугля: 3\n", greeting())
    );

    // --quiet (no greeting)
    let mut child = ProcessCommand::new(bin)
        .arg("--quiet")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all("уголь +3\n".as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "угля: 3\n");
}
