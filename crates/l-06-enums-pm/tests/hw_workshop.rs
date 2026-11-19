use l_06_enums_pm::{Ingot, State, Work, handle};

fn run(state: &mut State, commands: &[&str]) -> Vec<String> {
    commands.iter().map(|line| handle(state, line)).collect()
}

#[test]
fn old_forging_finishes_without_the_new_process() {
    let mut state = State::new();
    assert_eq!(
        run(
            &mut state,
            &[
                "уголь +6",
                "тик 6",
                "выплавить",
                "выковать подкова",
                "наковальня",
                "осмотреть",
                "изделия",
            ],
        ),
        [
            "угля: 6",
            "горн: 920°, оранжевый",
            "выплавлен слиток №1",
            "выковано: подкова, качество 5",
            "на наковальне пусто",
            "молот: острота 4",
            "1. подкова, железо, качество 5",
        ],
        "Прежняя команда выковать должна сразу завершать изделие",
    );
    assert!(state.work.is_none(), "Старый путь не начинает заготовку");
}

#[test]
fn old_forging_rejects_bad_names_without_consuming_the_ingot() {
    let mut state = State::new();
    run(&mut state, &["уголь +6", "тик 6", "выплавить"]);
    assert_eq!(
        run(
            &mut state,
            &[
                "выковать",
                "выковать очень-длинное-имя-изделия",
                "наковальня"
            ],
        ),
        [
            "плохое имя изделия",
            "плохое имя изделия",
            "на наковальне слиток №1"
        ],
        "Ошибка имени должна сохранять слиток",
    );
    assert_eq!(state.sharpness, 5, "При отказе молот не тупится");
}

#[test]
fn smelting_and_giving_keep_the_original_responses() {
    let mut state = State::new();
    run(&mut state, &["уголь +6", "тик 6", "выплавить"]);
    assert_eq!(
        run(
            &mut state,
            &["выплавить", "отдать Вадиму", "отдать Вадиму", "наковальня"],
        ),
        [
            "на наковальне уже слиток №1",
            "слиток №1 отдан Вадиму",
            "на наковальне пусто",
            "на наковальне пусто",
        ],
        "Слиток нельзя заменить повторной выплавкой или отдать дважды",
    );
    assert_eq!(state.smelted, 1, "Отказ не увеличивает счётчик выплавки");
}

#[test]
fn work_is_separate_from_the_anvil_and_finishes_after_quenching() {
    let mut state = State::new();
    run(&mut state, &["уголь +6", "тик 6", "выплавить"]);
    assert_eq!(handle(&mut state, "заготовка"), "заготовка из слитка №1");
    assert!(
        state.anvil.is_none(),
        "Слиток переносится с наковальни в работу"
    );
    assert_eq!(handle(&mut state, "выплавить"), "выплавлен слиток №2");
    assert_eq!(
        run(
            &mut state,
            &[
                "работа",
                "нагреть",
                "ковать подкова",
                "изделия",
                "закалить",
                "сдать",
                "работа",
                "наковальня",
                "изделия",
            ],
        ),
        [
            "заготовка холодная",
            "заготовка нагрета",
            "выковано: подкова, качество 5",
            "изделий нет",
            "закалено: подкова, качество 7",
            "сдано: подкова, качество 7",
            "заготовки нет",
            "на наковальне слиток №2",
            "1. подкова, железо, качество 7",
        ],
        "Работа над первым слитком не должна менять второй слиток на наковальне",
    );
}

#[test]
fn out_of_order_steps_preserve_the_work_and_hammer() {
    let mut state = State::new();
    assert_eq!(
        handle(&mut state, "закалить"),
        "нельзя закалить: заготовки нет"
    );
    run(&mut state, &["уголь +6", "тик 6", "выплавить", "заготовка"]);
    assert_eq!(
        handle(&mut state, "сдать"),
        "нельзя сдать: заготовка холодная"
    );
    assert_eq!(
        handle(&mut state, "заготовка"),
        "нельзя начать заготовку: заготовка холодная"
    );
    assert!(matches!(state.work, Some(Work::Blank(Ingot { mark: 1 }))));
    handle(&mut state, "нагреть");
    assert_eq!(
        handle(&mut state, "нагреть"),
        "нельзя нагреть: заготовка нагрета"
    );
    assert_eq!(handle(&mut state, "ковать"), "плохое имя изделия");
    assert!(matches!(state.work, Some(Work::Heated(Ingot { mark: 1 }))));
    assert_eq!(state.sharpness, 5, "Отказы не должны тупить молот");
    handle(&mut state, "ковать нож");
    assert_eq!(
        handle(&mut state, "сдать"),
        "нельзя сдать: изделие выковано"
    );
    handle(&mut state, "закалить");
    assert_eq!(
        handle(&mut state, "закалить"),
        "нельзя закалить: изделие закалено"
    );
    handle(&mut state, "сдать");
    assert_eq!(handle(&mut state, "сдать"), "нельзя сдать: заготовки нет");
    assert_eq!(handle(&mut state, "изделия"), "1. нож, железо, качество 7");
    assert_eq!(state.sharpness, 4, "Молот тупится только от успешной ковки");
}

#[test]
fn heating_and_forging_obey_temperature_boundaries() {
    for heat in [699, 700, 1099, 1100] {
        let allowed = (700..=1099).contains(&heat);
        let mut state = State::new();
        state.heat = heat;
        state.work = Some(Work::Blank(Ingot { mark: 7 }));
        let reply = handle(&mut state, "нагреть");
        if allowed {
            assert_eq!(reply, "заготовка нагрета");
            assert!(matches!(state.work, Some(Work::Heated(Ingot { mark: 7 }))));
        } else {
            assert_eq!(reply, format!("металл не куётся при {heat}°"));
            assert!(matches!(state.work, Some(Work::Blank(Ingot { mark: 7 }))));
        }
        state.work = Some(Work::Heated(Ingot { mark: 7 }));
        let reply = handle(&mut state, "ковать нож");
        if allowed {
            assert_eq!(reply, "выковано: нож, качество 5");
            assert!(matches!(state.work, Some(Work::Forged(_))));
            assert_eq!(state.sharpness, 4);
        } else {
            assert_eq!(reply, format!("металл не куётся при {heat}°"));
            assert!(matches!(state.work, Some(Work::Heated(Ingot { mark: 7 }))));
            assert_eq!(
                state.sharpness, 5,
                "Неподходящий жар не должен тупить молот"
            );
        }
    }
}

#[test]
fn quenching_adds_two_quality_points_but_never_exceeds_ten() {
    for (quality, expected) in [(5, 7), (9, 10), (10, 10)] {
        let mut state = State::new();
        state.heat = 920;
        state.sharpness = quality;
        state.work = Some(Work::Heated(Ingot { mark: 1 }));
        handle(&mut state, "ковать нож");
        assert_eq!(
            handle(&mut state, "закалить"),
            format!("закалено: нож, качество {expected}")
        );
        assert_eq!(
            handle(&mut state, "сдать"),
            format!("сдано: нож, качество {expected}")
        );
        assert_eq!(
            handle(&mut state, "изделия"),
            format!("1. нож, железо, качество {expected}")
        );
    }
}
