# Decentralized Healthcare Record System

A decentralized healthcare record management system built on the Stellar blockchain using Soroban smart contracts.

This project enables patients to own and control their medical records while allowing authorized healthcare providers to access and update healthcare information securely.

---

## Overview

Traditional healthcare systems store patient records in centralized databases, which can lead to:

- Data silos between hospitals
- Limited interoperability
- Security and privacy concerns
- Lack of patient ownership over medical data

This project leverages blockchain technology to provide:

- Patient-controlled medical records
- Secure and transparent data access
- Immutable medical history
- Decentralized trust

---

## Features

### Patient Registry Contract

Manage patient information on-chain.

Functions:

- Register a patient
- Retrieve patient information
- Update patient profile

Stored Data:

- Wallet Address
- Full Name
- Date of Birth
- Gender

---

### Medical Record Contract

Manage patient medical records.

Functions:

- Create medical records
- Retrieve medical records
- Retrieve all records of a patient

Stored Data:

- Record ID
- Patient Address
- Doctor Address
- Diagnosis
- IPFS Hash
- Timestamp

---

### Planned Features

#### Access Control Contract

Allow patients to manage permissions.

Functions:

- Grant access
- Revoke access
- Check permissions

#### Prescription Contract

Manage digital prescriptions.

Functions:

- Create prescription
- Retrieve prescription
- Verify prescription

#### Laboratory Result Contract

Manage medical test results.

Functions:

- Upload lab results
- Verify results
- Retrieve results

---

## Architecture

```text
                    Frontend
                  (Next.js App)
                         |
                         |
                  Stellar Wallet
                         |
                         |
                         v
               Soroban Smart Contracts
                         |
     ----------------------------------------
     |                  |                   |
     v                  v                   v

Patient Registry   Medical Record   Access Control
                                          |
                                          |
                                          v

                                      IPFS Storage
```

---

## Technology Stack

### Blockchain

- Stellar Network
- Soroban Smart Contracts
- Rust

### Storage

- On-chain metadata
- IPFS for medical documents

### Frontend

- Next.js
- React
- Stellar Wallet Kit

---

## Project Structure

```text
contracts/
│
├── patient-registry/
│   ├── src/
│   │   ├── lib.rs
│   │   ├── types.rs
│   │   ├── storage.rs
│   │   ├── errors.rs
│   │   └── tests.rs
│   └── Cargo.toml
│
├── medical-record/
│   ├── src/
│   │   ├── lib.rs
│   │   ├── types.rs
│   │   ├── storage.rs
│   │   ├── errors.rs
│   │   └── tests.rs
│   └── Cargo.toml
│
└── access-control/
```

---

## Smart Contract Workflow

### Register Patient

```text
Patient
   |
   v
register_patient()
   |
   v
Patient Registry
```

### Create Medical Record

```text
Doctor
   |
   v
create_record()
   |
   v
Medical Record Contract
```

### Access Medical Record

```text
Patient
   |
grant_access()
   |
   v
Doctor
   |
get_record()
```

---

## Example Medical Record

```json
{
  "id": 1,
  "patient": "GXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
  "doctor": "GYYYYYYYYYYYYYYYYYYYYYYYYYYYY",
  "diagnosis": "Influenza",
  "ipfs_hash": "QmXyz123456789",
  "created_at": 1752500000
}
```

---

## Local Development

### Build Contract

```bash
stellar contract build \
--manifest-path contracts/patient-registry/Cargo.toml
```

### Run Tests

```bash
cargo test
```

### Deploy Contract

```bash
stellar contract deploy \
--wasm target/wasm32v1-none/release/patient_registry.wasm \
--source YOUR_ACCOUNT \
--network testnet
```

---

## Future Roadmap

### Phase 1

- Patient Registry
- Medical Record

### Phase 2

- Access Control
- Prescription Management

### Phase 3

- Laboratory Results
- IPFS Integration

### Phase 4

- Frontend Dashboard
- Wallet Authentication

### Phase 5

- AI-assisted Healthcare Analytics
- Cross-Hospital Record Sharing

---

## Security Considerations

- Patient ownership of records
- Access permission management
- Immutable audit trail
- Secure off-chain document storage
- On-chain verification

---

## Contributors

Developed as a Stellar Soroban decentralized healthcare application project.

---

## License

MIT License