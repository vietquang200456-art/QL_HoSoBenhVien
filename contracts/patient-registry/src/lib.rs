#![no_std]

mod types;
mod storage;
mod errors;

use soroban_sdk::{
    contract,
    contractimpl,
    panic_with_error,
    Address,
    Env,
    String,
};

use crate::types::Patient;
use crate::storage::DataKey;
use crate::errors::Error;

#[contract]
pub struct PatientRegistry;
#[contractimpl]
impl PatientRegistry {

    pub fn register_patient(
        env: Env,
        wallet: Address,
        name: String,
        dob: u64,
        gender: String,
    ) {

        wallet.require_auth();

        let key = DataKey::Patient(wallet.clone());

        if env.storage().persistent().has(&key) {
            panic_with_error!(
                &env,
                Error::PatientAlreadyExists
            );
        }

        let patient = Patient {
            wallet: wallet.clone(),
            name,
            dob,
            gender,
        };

        env.storage()
            .persistent()
            .set(&key, &patient);
    }
        pub fn get_patient(
        env: Env,
        wallet: Address,
    ) -> Patient {

        let key = DataKey::Patient(wallet);

        env.storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| {
                panic_with_error!(
                    &env,
                    Error::PatientNotFound
                )
            })
    }
        pub fn update_patient(
        env: Env,
        wallet: Address,
        name: String,
        gender: String,
    ) {

        wallet.require_auth();

        let key = DataKey::Patient(wallet.clone());

        let mut patient: Patient =
            env.storage()
                .persistent()
                .get(&key)
                .unwrap();

        patient.name = name;
        patient.gender = gender;

        env.storage()
            .persistent()
            .set(&key, &patient);
    }
}   