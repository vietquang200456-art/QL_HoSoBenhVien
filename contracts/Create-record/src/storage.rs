use soroban_sdk::{
    contracttype,
    Address,
};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {

    Record(u64),

    RecordCounter,

    PatientRecords(Address),
}