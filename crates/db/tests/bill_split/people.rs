use db::bill_split::{self, Shape};
use ledger_types::currency::Currency;
use rust_decimal_macros::dec;

use crate::fixture::*;

#[tokio::test]
async fn a_persons_balance_sums_all_their_accounts() {
    let l = Ledger::new().await;
    l.line("2026-01-01", &[(BANK, "-500"), (ALICE, "500")]).await;
    l.line("2026-01-02", &[(BANK, "-200"), (ALICE_GEAR, "200")]).await;
    l.line("2026-01-03", &[(BANK, "-900"), (BOB, "900")]).await;

    let people = bill_split::people(&l.pool).await.unwrap();
    let alice = people.iter().find(|p| p.id == l.alice).unwrap();
    assert_eq!(alice.accounts, vec![ALICE.to_string(), ALICE_GEAR.to_string()]);
    assert_eq!(alice.balance[&Currency::TWD], dec!(700));
}

#[tokio::test]
async fn a_person_in_a_group_keeps_accounts_of_their_own() {
    let l = Ledger::new().await;
    let gear = "Assets:Split:Gear";
    l.line("2026-01-01", &[(BANK, "-500"), (ALICE, "500")]).await;
    l.line("2026-01-02", &[(BANK, "-200"), (ALICE_GEAR, "200")]).await;
    l.line("2026-01-03", &[(BANK, "-900"), (gear, "900")]).await;
    let group = l.netted("露營", gear).await;

    let group = bill_split::get(&l.pool, group).await.unwrap();
    assert_eq!(group.balance[&Currency::TWD], dec!(900));
    let people = bill_split::people(&l.pool).await.unwrap();
    let alice = people.iter().find(|p| p.id == l.alice).unwrap();
    assert_eq!(alice.balance[&Currency::TWD], dec!(700));
}

#[tokio::test]
async fn one_account_is_a_groups_or_a_persons() {
    let l = Ledger::new().await;
    l.netted("社團", CREW).await;
    let taken = bill_split::assign(&l.pool, &l.books, l.alice, CREW).await.unwrap_err();
    assert!(matches!(refusal(taken), Refusal::InUse(_)));
    bill_split::assign(&l.pool, &l.books, l.alice, &format!("{CREW}:Alice")).await.unwrap();

    let theirs = Shape::Netted { account: ALICE.into() };
    let taken = bill_split::create(&l.pool, &l.books, "阿麗", &theirs).await.unwrap_err();
    assert!(matches!(refusal(taken), Refusal::OwnedByOther(_)));

    // A second netted split on the same account is fine: the choice is the group's.
    l.netted("社團第二次", CREW).await;
}

#[tokio::test]
async fn only_accounts_under_a_split_root_can_be_someones() {
    let l = Ledger::new().await;
    for path in [BANK, "Assets:Split"] {
        assert!(bill_split::assign(&l.pool, &l.books, l.alice, path).await.is_err(), "{path}");
    }
    let already = bill_split::assign(&l.pool, &l.books, l.bob, ALICE).await.unwrap_err();
    assert!(matches!(refusal(already), Refusal::OwnedByOther(_)));
}

#[tokio::test]
async fn an_assignment_in_use_cannot_be_taken_back() {
    let l = Ledger::new().await;
    let line = l.line("2026-01-01", &[(BANK, "-100"), (BOB, "100")]).await;
    let split = l.per_person("午餐").await;
    bill_split::gather(&l.pool, &l.books, split, &[line]).await.unwrap();

    assert!(bill_split::unassign(&l.pool, l.bob, BOB).await.is_err());
    bill_split::detach(&l.pool, &l.books, split, line).await.unwrap();
    bill_split::unassign(&l.pool, l.bob, BOB).await.unwrap();
    assert!(bill_split::unassign(&l.pool, l.bob, BOB).await.is_err());
}

#[tokio::test]
async fn names_are_unique_and_can_change() {
    let l = Ledger::new().await;
    assert!(bill_split::add_person(&l.pool, "Alice").await.is_err());
    assert!(bill_split::add_person(&l.pool, "  ").await.is_err());
    assert!(bill_split::rename_person(&l.pool, l.bob, "Alice").await.is_err());
    bill_split::rename_person(&l.pool, l.bob, "Robert").await.unwrap();
    let people = bill_split::people(&l.pool).await.unwrap();
    assert!(people.iter().any(|p| p.id == l.bob && p.name == "Robert"));
}
