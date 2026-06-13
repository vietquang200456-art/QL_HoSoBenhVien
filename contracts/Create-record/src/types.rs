use soroban_sdk::{
    contracttype,
    Address,
    String,
};

#[derive(Clone)]
#[contracttype]
pub struct MedicalRecord {

    pub id: u64,

    pub patient: Address,

    pub doctor: Address,

    pub diagnosis: String,

    pub ipfs_hash: String,

    pub created_at: u64,
}