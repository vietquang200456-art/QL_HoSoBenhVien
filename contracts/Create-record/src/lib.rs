// lib.rs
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
    Vec,
};

use crate::types::MedicalRecord;
use crate::storage::DataKey;
use crate::errors::Error;

#[contract]
pub struct MedicalRecordContract;
#[contractimpl]
impl MedicalRecordContract {

    pub fn create_record(
        env: Env,
        patient: Address,
        doctor: Address,
        diagnosis: String,
        ipfs_hash: String,
    ) -> u64 {

        doctor.require_auth();

        let mut counter: u64 = env
            .storage()
            .persistent()
            .get(&DataKey::RecordCounter)
            .unwrap_or(0);

        counter += 1;

        let record = MedicalRecord {

            id: counter,

            patient: patient.clone(),

            doctor,

            diagnosis,

            ipfs_hash,

            created_at: env.ledger().timestamp(),
        };

        env.storage()
            .persistent()
            .set(
                &DataKey::Record(counter),
                &record,
            );

        let mut patient_records: Vec<u64> =
            env.storage()
                .persistent()
                .get(
                    &DataKey::PatientRecords(
                        patient.clone()
                    )
                )
                .unwrap_or(
                    Vec::new(&env)
                );

        patient_records.push_back(counter);

        env.storage()
            .persistent()
            .set(
                &DataKey::PatientRecords(
                    patient
                ),
                &patient_records,
            );

        env.storage()
            .persistent()
            .set(
                &DataKey::RecordCounter,
                &counter,
            );

        counter
    }
        pub fn get_record(
        env: Env,
        record_id: u64,
    ) -> MedicalRecord {

        env.storage()
            .persistent()
            .get(
                &DataKey::Record(
                    record_id
                )
            )
            .unwrap_or_else(|| {
                panic_with_error!(
                    &env,
                    Error::RecordNotFound
                )
            })
    }
}