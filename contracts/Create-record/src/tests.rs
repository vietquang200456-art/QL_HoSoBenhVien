#![cfg(test)]

extern crate std;

use soroban_sdk::{
    testutils::Address as _,
    Address,
    Env,
    String,
};

use crate::MedicalRecordContract;
#[test]
fn test_create_record() {

    let env = Env::default();

    let contract_id =
        env.register(
            MedicalRecordContract,
            ()
        );

    let client =
        MedicalRecordContractClient::new(
            &env,
            &contract_id,
        );

    let patient =
        Address::generate(&env);

    let doctor =
        Address::generate(&env);

    let record_id =
        client.create_record(
            &patient,
            &doctor,
            &String::from_str(
                &env,
                "Flu"
            ),
            &String::from_str(
                &env,
                "Qm123456"
            ),
        );

    assert_eq!(
        record_id,
        1
    );
}