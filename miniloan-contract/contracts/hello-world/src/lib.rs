
#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, BytesN, Env, String,
};

#[contract]
pub struct Contract;

// Trạng thái xét duyệt
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}

// Cấu trúc hồ sơ vay lưu trên blockchain
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Application {
    pub application_id: String,
    pub application_hash: BytesN<32>,
    pub approval_status: ApprovalStatus,
}

// Các khóa lưu trữ
#[contracttype]
pub enum DataKey {
    Admin,
    Application(String),
}

#[contractimpl]
impl Contract {

    // Khởi tạo tài khoản quản trị
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }

        admin.require_auth();

        env.storage()
            .instance()
            .set(&DataKey::Admin, &admin);
    }

    // Ghi nhận hồ sơ vay
    pub fn submit_application(
        env: Env,
        application_id: String,
        application_hash: BytesN<32>,
    ) {
        let admin: Address = env.storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap();

        admin.require_auth();

        let key = DataKey::Application(application_id.clone());

        if env.storage().persistent().has(&key) {
            panic!("Application already exists");
        }

        let application = Application {
            application_id,
            application_hash,
            approval_status: ApprovalStatus::Pending,
        };

        env.storage().persistent().set(&key, &application);
    }

    // Cập nhật kết quả xét duyệt
    pub fn update_status(
        env: Env,
        application_id: String,
        status: ApprovalStatus,
    ) {
        let admin: Address = env.storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap();

        admin.require_auth();

        let key = DataKey::Application(application_id);

        let mut application: Application = env.storage()
            .persistent()
            .get(&key)
            .unwrap();

        application.approval_status = status;

        env.storage().persistent().set(&key, &application);
    }

    // Truy xuất hồ sơ
    pub fn get_application(
        env: Env,
        application_id: String,
    ) -> Option<Application> {
        let key = DataKey::Application(application_id);

        env.storage().persistent().get(&key)
    }
}

mod test;

