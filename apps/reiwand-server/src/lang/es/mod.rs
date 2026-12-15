mod account;
mod admin;
mod audit;
mod catalog;
mod chrome;
mod devices;
mod explore;
mod keeping;
mod legal;
mod mail;
mod own;
mod people;
mod policies;
mod problems;
mod repos;
mod results;
mod review;
mod setup;
mod setup_done;
mod words;

type Texts = &'static [(&'static str, &'static str)];

pub const TEXTS: [Texts; 18] = [
    chrome::TEXTS,
    catalog::TEXTS,
    account::TEXTS,
    admin::TEXTS,
    review::TEXTS,
    legal::TEXTS,
    policies::TEXTS,
    own::TEXTS,
    setup::TEXTS,
    setup_done::TEXTS,
    keeping::TEXTS,
    people::TEXTS,
    repos::TEXTS,
    explore::TEXTS,
    mail::TEXTS,
    devices::TEXTS,
    results::TEXTS,
    audit::TEXTS,
];

pub const WORDS: Texts = words::WORDS;
pub const PROBLEMS: Texts = problems::PROBLEMS;
