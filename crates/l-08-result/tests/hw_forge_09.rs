use l_08_result::forge::{ForgeError, Ingot, State, Work, execute, handle};

fn fresh() -> State {
    State::new()
}

// --- Пять обязательных вариантов ForgeError ---

#[test]
fn unknown_command_is_unknown_with_whole_line() {
    let mut s = fresh();
    assert_eq!(
        execute(&mut s, "плясать вприсядку"),
        Err(ForgeError::Unknown(String::from("плясать вприсядку"))),
        "неизвестная команда: Unknown со всей строкой"
    );
}

#[test]
fn bad_number_is_not_a_number_with_text() {
    let mut s = fresh();
    assert_eq!(
        execute(&mut s, "тик много"),
        Err(ForgeError::NotANumber(String::from("много"))),
        "в NotANumber лежит текст, который не удалось разобрать"
    );
}

#[test]
fn taking_too_much_coal_is_not_enough_coal() {
    let mut s = fresh();
    s.coal = 2;
    assert_eq!(
        execute(&mut s, "уголь -5"),
        Err(ForgeError::NotEnoughCoal { have: 2, need: 5 }),
        "забрать 5 корзин, когда есть 2"
    );
}

#[test]
fn smelting_in_cold_forge_is_cold_forge() {
    let mut s = fresh();
    assert_eq!(
        execute(&mut s, "выплавить"),
        Err(ForgeError::ColdForge {
            need: 900,
            heat: 20
        }),
        "плавка в холодном горне"
    );
}

#[test]
fn giving_from_empty_anvil_is_empty_anvil() {
    let mut s = fresh();
    assert_eq!(
        execute(&mut s, "отдать Ивану"),
        Err(ForgeError::EmptyAnvil),
        "отдавать нечего"
    );
}

#[test]
fn forging_on_empty_anvil_is_empty_anvil() {
    let mut s = fresh();
    s.heat = 800;
    assert_eq!(
        execute(&mut s, "выковать подкова"),
        Err(ForgeError::EmptyAnvil),
        "ковать нечего"
    );
}

// --- Успех остаётся успехом ---

#[test]
fn successful_commands_are_ok() {
    let mut s = fresh();
    assert_eq!(execute(&mut s, "уголь +3"), Ok(String::from("угля: 3")));
    assert_eq!(
        execute(&mut s, "горн"),
        Ok(String::from("горн: 20°, не светится"))
    );
}

#[test]
fn empty_reports_are_answers_not_errors() {
    let mut s = fresh();
    assert_eq!(
        execute(&mut s, "наковальня"),
        Ok(String::from("на наковальне пусто")),
        "команда «наковальня» отвечает на вопрос, пустая наковальня здесь не ошибка"
    );
    assert_eq!(execute(&mut s, "изделия"), Ok(String::from("изделий нет")));
    assert_eq!(execute(&mut s, "склад"), Ok(String::from("склад пуст")));
    assert_eq!(execute(&mut s, "книга"), Ok(String::from("книга пуста")));
    assert_eq!(execute(&mut s, "работа"), Ok(String::from("заготовки нет")));
}

// --- Снаружи ничего не меняется: прежние тексты слово в слово ---

type Setup = Box<dyn FnOnce(&mut State)>;

fn reply_with(setup: impl FnOnce(&mut State), line: &str) -> String {
    let mut s = fresh();
    setup(&mut s);
    handle(&mut s, line)
}

#[test]
fn error_texts_are_unchanged() {
    let cases: Vec<(Setup, &str, &str)> = vec![
        (Box::new(|_| {}), "плясать", "не понимаю: плясать"),
        (Box::new(|_| {}), "уголь +abc", "не число: +abc"),
        (Box::new(|_| {}), "тик xyz", "не число: xyz"),
        (
            Box::new(|s| s.coal = 1),
            "уголь -4",
            "не хватает угля: есть 1, нужно 4",
        ),
        (
            Box::new(|s| s.coal = u32::MAX),
            "уголь +1",
            "столько угля у горна не поместится",
        ),
        (
            Box::new(|_| {}),
            "выплавить",
            "горн холоден: нужно 900°, сейчас 20°",
        ),
        (
            Box::new(|s| {
                s.heat = 1000;
                s.anvil = Some(Ingot { mark: 1 });
            }),
            "выплавить",
            "на наковальне уже слиток №1",
        ),
        (Box::new(|_| {}), "отдать", "кому отдать?"),
        (Box::new(|_| {}), "отдать Ивану", "на наковальне пусто"),
        (
            Box::new(|s| s.sharpness = 10),
            "заточить",
            "молот и так острый: острота 10",
        ),
        (Box::new(|_| {}), "выковать", "плохое имя изделия"),
        (Box::new(|_| {}), "выковать подкова", "на наковальне пусто"),
        (
            Box::new(|s| s.anvil = Some(Ingot { mark: 3 })),
            "выковать подкова",
            "металл не куётся при 20°",
        ),
        (Box::new(|_| {}), "нагреть", "нельзя нагреть: заготовки нет"),
        (
            Box::new(|s| s.work = Some(Work::Blank(Ingot { mark: 2 }))),
            "нагреть",
            "металл не куётся при 20°",
        ),
        (
            Box::new(|s| s.work = Some(Work::Blank(Ingot { mark: 2 }))),
            "закалить",
            "нельзя закалить: заготовка холодная",
        ),
        (
            Box::new(|s| s.work = Some(Work::Blank(Ingot { mark: 2 }))),
            "заготовка",
            "нельзя начать заготовку: заготовка холодная",
        ),
        (
            Box::new(|_| {}),
            "ковать подкова",
            "нельзя ковать: заготовки нет",
        ),
        (Box::new(|_| {}), "сдать", "нельзя сдать: заготовки нет"),
        (
            Box::new(|_| {}),
            "склад +железо",
            "не понимаю: склад +железо",
        ),
        (Box::new(|_| {}), "склад +железо x", "не число: x"),
        (
            Box::new(|_| {}),
            "склад ~железо 2",
            "не понимаю: склад ~железо 2",
        ),
        (
            Box::new(|_| {}),
            "склад -железо 2",
            "не хватает: железо 0 из 2",
        ),
        (
            Box::new(|s| {
                s.store.insert(String::from("железо"), u32::MAX);
            }),
            "склад +железо 1",
            "склад не примет столько: железо",
        ),
    ];
    for (setup, line, expected) in cases {
        assert_eq!(
            reply_with(setup, line),
            expected,
            "команда «{line}» должна отвечать прежним текстом"
        );
    }
}

#[test]
fn hammer_with_bad_name_keeps_old_text() {
    let mut s = fresh();
    s.work = Some(Work::Heated(Ingot { mark: 1 }));
    assert_eq!(handle(&mut s, "ковать"), "плохое имя изделия");
}

// --- Журнал и неизменность состояния ---

#[test]
fn failed_command_still_goes_to_journal() {
    let mut s = fresh();
    handle(&mut s, "плясать");
    handle(&mut s, "уголь -1");
    assert_eq!(
        s.journal,
        vec![String::from("плясать"), String::from("уголь -1")],
        "неудачные команды тоже записываются в журнал"
    );
}

#[test]
fn journal_command_works_as_before() {
    let mut s = fresh();
    handle(&mut s, "уголь +1");
    assert_eq!(handle(&mut s, "журнал"), "- уголь +1");
    assert_eq!(handle(&mut s, "журнал abc"), "не число: abc");
}

#[test]
fn failed_coal_command_changes_nothing() {
    let mut s = fresh();
    s.coal = 3;
    assert!(execute(&mut s, "уголь -5").is_err());
    assert_eq!(s.coal, 3, "неудачная команда не трогает уголь");
}

#[test]
fn failed_forging_changes_nothing() {
    let mut s = fresh();
    s.anvil = Some(Ingot { mark: 7 });
    let sharpness = s.sharpness;
    assert!(
        execute(&mut s, "выковать подкова").is_err(),
        "горн холодный"
    );
    assert!(
        matches!(s.anvil, Some(Ingot { mark: 7 })),
        "слиток остаётся на наковальне"
    );
    assert_eq!(s.sharpness, sharpness, "молот не тупится от неудачи");
    assert!(s.items.is_empty(), "изделие не появилось");
}

#[test]
fn failed_heating_keeps_blank() {
    let mut s = fresh();
    s.work = Some(Work::Blank(Ingot { mark: 2 }));
    assert!(execute(&mut s, "нагреть").is_err(), "горн холодный");
    assert!(
        matches!(s.work, Some(Work::Blank(Ingot { mark: 2 }))),
        "заготовка не пропадает после неудачи"
    );
}

#[test]
fn failed_store_take_changes_nothing() {
    let mut s = fresh();
    s.store.insert(String::from("железо"), 3);
    assert!(execute(&mut s, "склад -железо 5").is_err());
    assert_eq!(s.store.get("железо"), Some(&3), "склад не изменился");
}

#[test]
fn failed_smelt_does_not_burn_a_mark() {
    let mut s = fresh();
    assert!(execute(&mut s, "выплавить").is_err());
    assert_eq!(s.smelted, 0, "неудачная плавка не тратит клеймо");
    assert!(s.anvil.is_none(), "слиток не появился");
}
