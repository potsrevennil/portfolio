//! Why the engine refuses, all in one place. A page should prevent these by
//! disabling the control or showing the state, and can match on the variant to
//! show its own; `Display` is the fallback.

use std::fmt;

use ledger_types::currency::Currency;
use rust_decimal::Decimal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoPerson(i64),
    NoSplit(i64),
    EmptyName,
    NameTaken(String),
    /// The line is in this split already, so it can't join again.
    Inside(String),
    /// A split holds the leg, so it can't change until the line leaves.
    Held(String),
    Outside(String),
    Settled(String),
    /// The line has no leg this split can count: on no split account it takes,
    /// and with no expense yet.
    NoLeg(String),
    NotRepayment,
    WrongDirection,
    TooMuch(Decimal),
    NotPositive,
    NothingOwed {
        split: String,
        currency: Currency,
    },
    SeveralLegs,
    /// A repayment moves a line's one 未分類 leg; it has none, or several.
    NoUncategorized,
    NoOwner(String),
    NotSplitAccount(String),
    NotTheirs(String),
    NotInSplit {
        account: String,
        split: String,
    },
    OwnedByOther(String),
    InUse(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NoPerson(id) => write!(f, "查無此人 {id}"),
            Refusal::NoSplit(id) => write!(f, "查無分數 {id}"),
            Refusal::EmptyName => write!(f, "名愛寫"),
            Refusal::NameTaken(name) => write!(f, "已經有「{name}」矣"),
            Refusal::Inside(split) => write!(f, "這筆已經佇「{split}」裡"),
            Refusal::Held(split) => write!(f, "這筆佇分數「{split}」裡，先退出才會使改"),
            Refusal::Outside(split) => write!(f, "這筆無佇「{split}」裡"),
            Refusal::Settled(split) => write!(f, "「{split}」已經清矣"),
            Refusal::NoLeg(split) => write!(f, "這筆袂使算入「{split}」"),
            Refusal::NotRepayment => write!(f, "這筆毋是還款"),
            Refusal::WrongDirection => write!(f, "還款金額方向和這筆無仝"),
            Refusal::TooMuch(most) => write!(f, "金額超過 {most}"),
            Refusal::NotPositive => write!(f, "金額毋是負的"),
            Refusal::NothingOwed { split, currency } => {
                write!(f, "「{split}」無人欠你 {currency}，袂使算冇數")
            }
            Refusal::SeveralLegs => write!(f, "這筆拆分做幾若个數，袂使干焦寫一个金額"),
            Refusal::NoUncategorized => write!(f, "這筆愛有一跤佇未分類"),
            Refusal::NoOwner(account) => write!(f, "「{account}」猶未指定是誰的數"),
            Refusal::NotSplitAccount(account) => write!(f, "「{account}」毋是分數的口座"),
            Refusal::NotTheirs(account) => write!(f, "「{account}」毋是這个人的口座"),
            Refusal::NotInSplit { account, split } => {
                write!(f, "「{account}」毋是「{split}」的口座")
            }
            Refusal::OwnedByOther(account) => write!(f, "「{account}」已經是別人的口座"),
            Refusal::InUse(account) => write!(f, "「{account}」猶有分數咧用"),
        }
    }
}

impl std::error::Error for Refusal {}
