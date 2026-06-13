use soroban_sdk::{
    contracttype,
    Address,
    String
};

#[derive(Clone)]
#[contracttype]
pub struct Patient {
    pub wallet: Address,
    pub name: String,
    pub dob: u64,
    pub gender: String,
}