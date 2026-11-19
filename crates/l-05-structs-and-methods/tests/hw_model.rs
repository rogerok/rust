use l_05_structs_and_methods::hw_model::Account;

#[test]
fn deposits_accumulate_on_top_of_the_initial_balance() {
    let mut account = Account::new(String::from("Алиса"), 100);
    account.deposit(25);
    account.deposit(40);

    assert_eq!(
        account.balance(),
        165,
        "пополнения должны прибавляться к начальному балансу"
    );
    assert_eq!(
        account.balance(),
        165,
        "чтение баланса не должно менять счёт"
    );
}

#[test]
fn withdrawal_leaves_the_unspent_balance_available() {
    let mut account = Account::new(String::from("Алиса"), 100);
    account.withdraw(30);
    account.withdraw(20);

    assert_eq!(
        account.balance(),
        50,
        "после двух снятий должен остаться неизрасходованный баланс"
    );
}

#[test]
fn withdrawing_the_entire_balance_leaves_zero() {
    let mut account = Account::new(String::from("Алиса"), 100);
    account.withdraw(100);

    assert_eq!(
        account.balance(),
        0,
        "снятие всего остатка должно обнулить счёт"
    );
    account.deposit(7);
    assert_eq!(
        account.balance(),
        7,
        "после обнуления счёт должен принимать пополнения"
    );
}

#[test]
fn excessive_withdrawal_does_not_wrap_and_the_account_remains_usable() {
    let mut account = Account::new(String::from("Алиса"), 10);
    account.withdraw(30);

    assert_eq!(
        account.balance(),
        0,
        "при снятии сверх остатка баланс должен остановиться на нуле"
    );
    account.withdraw(1);
    assert_eq!(
        account.balance(),
        0,
        "снятие с пустого счёта должно оставлять ноль"
    );
    account.deposit(5);
    assert_eq!(
        account.close(),
        5,
        "после чрезмерного снятия новое пополнение должно остаться на счёте"
    );
}

#[test]
fn zero_amount_transactions_preserve_the_balance() {
    let mut account = Account::new(String::from("Алиса"), 42);
    account.deposit(0);
    account.withdraw(0);

    assert_eq!(
        account.close(),
        42,
        "операции с нулевой суммой не должны менять остаток"
    );
}

#[test]
fn closing_returns_the_balance_after_all_transactions() {
    let mut account = Account::new(String::from("Алиса"), 80);
    account.deposit(50);
    account.withdraw(35);

    assert_eq!(
        account.close(),
        95,
        "закрытие должно возвращать актуальный, а не начальный баланс"
    );
}

#[test]
fn transactions_on_one_account_do_not_change_another() {
    let mut alice = Account::new(String::from("Алиса"), 100);
    let boris = Account::new(String::from("Борис"), 200);
    alice.withdraw(60);
    alice.deposit(5);

    assert_eq!(
        alice.close(),
        45,
        "операции должны менять баланс выбранного счёта"
    );
    assert_eq!(
        boris.close(),
        200,
        "другой счёт должен сохранять свой баланс"
    );
}
