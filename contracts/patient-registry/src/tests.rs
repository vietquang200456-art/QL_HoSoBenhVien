#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Env};

#[test]
fn test_patient_registry_flow() {
    // 1. Khởi tạo môi trường test của Soroban
    let env = Env::default();
    env.mock_all_auths(); // Tự động thông qua tất cả các yêu cầu require_auth() khi test

    // 2. Đăng ký contract vào môi trường giả lập
    let contract_id = env.register_contract(None, PatientRegistry);
    let client = PatientRegistryClient::new(&env, &contract_id);

    // 3. Tạo một địa chỉ ví giả lập cho bệnh nhân
    let patient_wallet = Address::generate(&env);

    // Chuẩn bị dữ liệu test
    let name = String::from_str(&env, "Nguyen Van A");
    let dob: u64 = 946684800; // Giả lập Timestamp ngày sinh (ví dụ: năm 2000)
    let gender = String::from_str(&env, "Male");

    // ---------------------------------------------------------
    // BƯỚC 1: TEST ĐĂNG KÝ BỆNH NHÂN NEW (register_patient)
    // ---------------------------------------------------------
    client.register_patient(&patient_wallet, &name, &dob, &gender);

    // ---------------------------------------------------------
    // BƯỚC 2: TEST LẤY THÔNG TIN BỆNH NHÂN (get_patient)
    // ---------------------------------------------------------
    let fetched_patient = client.get_patient(&patient_wallet);
    
    // Kiểm tra xem dữ liệu lấy về có trùng khớp với lúc lưu không
    assert_eq!(fetched_patient.wallet, patient_wallet);
    assert_eq!(fetched_patient.name, name);
    assert_eq!(fetched_patient.dob, dob);
    assert_eq!(fetched_patient.gender, gender);

    // ---------------------------------------------------------
    // BƯỚC 3: TEST CẬP NHẬT THÔNG TIN (update_patient)
    // ---------------------------------------------------------
    let new_name = String::from_str(&env, "Nguyen Van B");
    let new_gender = String::from_str(&env, "Other");

    client.update_patient(&patient_wallet, &new_name, &new_gender);

    // Kiểm tra lại xem dữ liệu đã được cập nhật thành công chưa
    let updated_patient = client.get_patient(&patient_wallet);
    assert_eq!(updated_patient.name, new_name);
    assert_eq!(updated_patient.gender, new_gender);
    assert_eq!(updated_patient.dob, dob); // Ngày sinh phải giữ nguyên không đổi
}

#[test]
#[should_panic] // Test case này kỳ vọng contract PHẢI PANIC (văng lỗi)
fn test_register_duplicate_patient_should_fail() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, PatientRegistry);
    let client = PatientRegistryClient::new(&env, &contract_id);

    let patient_wallet = Address::generate(&env);
    let name = String::from_str(&env, "Patient X");
    let dob: u64 = 111111;
    let gender = String::from_str(&env, "Female");

    // Đăng ký lần 1 -> Thành công
    client.register_patient(&patient_wallet, &name, &dob, &gender);

    // Đăng ký lần 2 với cùng 1 ví -> Phải kích hoạt `Error::PatientAlreadyExists` và gây panic
    client.register_patient(&patient_wallet, &name, &dob, &gender);
}