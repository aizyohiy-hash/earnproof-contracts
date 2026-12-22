#![no_std]

use earnproof_shared::{
    ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_NOMINATION_EXPIRY_LEDGERS, ProofRecord,
    ProofStatus, TTL_EXTEND_TO_LEDGERS, TTL_THRESHOLD_LEDGERS,
};
use soroban_sdk::{contract, contractclient, contractimpl, contracttype, Address, BytesN, Env};

#[contractclient(name = "ProtocolConfigContractClient")]
pub trait ProtocolConfigInterface {
    fn is_paused(env: Env) -> bool;
    fn is_schema_version_approved(env: Env, version: u32) -> bool;
}

#[contractclient(name = "IssuerRegistryContractClient")]
pub trait IssuerRegistryInterface {
    fn is_active_address(env: Env, issuer_address: Address) -> bool;
}

#[contract]
pub struct ProofRegistryContract;

#[contracttype]
enum DataKey {
    Admin,
    Nominee,
    NominationLedger,
    AcceptLedger,
    IssuerRegistry,
    ProtocolConfig,
    Proof(BytesN<32>),
}

#[contractimpl]
impl ProofRegistryContract {
    pub fn initialize(
        env: Env,
        admin: Address,
        issuer_registry: Address,
        protocol_config: Address,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }

        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::IssuerRegistry, &issuer_registry);
        env.storage()
            .instance()
            .set(&DataKey::ProtocolConfig, &protocol_config);
        Self::extend_instance_ttl(env);
    }

    pub fn register_proof(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
    ) {
        Self::require_auth(&issuer_address);

        if schema_version == 0 {
            panic!("schema version must be greater than zero");
        }

        if expires_at <= env.ledger().timestamp() {
            panic!("proof expiration must be in the future");
        }

        let protocol_config = Self::get_protocol_config(env.clone());
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if protocol_client.is_paused() {
            panic!("protocol is paused");
        }

        if !protocol_client.is_schema_version_approved(&schema_version) {
            panic!("schema version is not approved");
        }

        let issuer_registry = Self::get_issuer_registry(env.clone());
        let issuer_client = IssuerRegistryContractClient::new(&env, &issuer_registry);
        if !issuer_client.is_active_address(&issuer_address) {
            panic!("issuer is not active");
        }

        let key = DataKey::Proof(proof_id_hash.clone());
        if env.storage().persistent().has(&key) {
            panic!("proof already registered");
        }

        let now = env.ledger().timestamp();
        let record = ProofRecord {
            proof_id_hash,
            commitment_hash,
            issuer_address,
            status: ProofStatus::Active,
            schema_version,
            expires_at,
            created_at: now,
            revoked_at: 0,
        };

        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env, &key);
    }

    pub fn revoke_proof(env: Env, proof_id_hash: BytesN<32>) {
        Self::set_revoked(env, proof_id_hash, false);
    }

    pub fn admin_revoke_proof(env: Env, proof_id_hash: BytesN<32>) {
        Self::set_revoked(env, proof_id_hash, true);
    }

    pub fn get_proof(env: Env, proof_id_hash: BytesN<32>) -> ProofRecord {
        let key = DataKey::Proof(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .expect("proof not found");
        Self::extend_proof_key_ttl(env, &key);
        record
    }

    pub fn is_valid_proof(env: Env, proof_id_hash: BytesN<32>) -> bool {
        let record = Self::get_proof(env.clone(), proof_id_hash);
        record.status == ProofStatus::Active && env.ledger().timestamp() <= record.expires_at
    }

    pub fn is_revoked(env: Env, proof_id_hash: BytesN<32>) -> bool {
        let record = Self::get_proof(env, proof_id_hash);
        record.status == ProofStatus::Revoked
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("not initialized")
    }

    /// Nominate a new proof registry administrator, subject to nomination
    /// replacement cooldowns. See `protocol-config::nominate_admin` for the
    /// governing rules; the same shared constants apply.
    pub fn nominate_admin(env: Env, new_admin: Address) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        if new_admin == admin {
            panic!("nominee must differ from current admin");
        }

        let sequence = env.ledger().sequence();

        if Self::has_nominee(env.clone()) {
            if new_admin == Self::get_nominee(env.clone()) {
                panic!("nominee already pending");
            }
            let nominated_at = Self::get_nomination_ledger(env.clone());
            if sequence < nominated_at + ADMIN_NOMINATION_COOLDOWN_LEDGERS {
                panic!("nomination replacement cooldown active");
            }
        } else if let Some(accepted_at) = Self::get_accept_ledger(env.clone()) {
            if sequence < accepted_at + ADMIN_NOMINATION_COOLDOWN_LEDGERS {
                panic!("admin acceptance cooldown active");
            }
        }

        env.storage().instance().set(&DataKey::Nominee, &new_admin);
        env.storage()
            .instance()
            .set(&DataKey::NominationLedger, &sequence);
        Self::extend_instance_ttl(env);
    }

    /// Emergency cancellation of a pending nomination. Always available to
    /// the admin so a compromised nomination cannot trap registry governance.
    pub fn cancel_nomination(env: Env) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        if !Self::has_nominee(env.clone()) {
            panic!("no pending nomination");
        }

        env.storage().instance().remove(&DataKey::Nominee);
        env.storage().instance().remove(&DataKey::NominationLedger);
        Self::extend_instance_ttl(env);
    }

    /// Accept the currently pending nomination. The stored nominee at
    /// acceptance time authenticates and becomes admin.
    pub fn accept_admin(env: Env) {
        if !Self::has_nominee(env.clone()) {
            panic!("no pending nomination");
        }

        let nominee = Self::get_nominee(env.clone());
        let nominated_at = Self::get_nomination_ledger(env.clone());

        let sequence = env.ledger().sequence();
        if sequence > nominated_at + ADMIN_NOMINATION_EXPIRY_LEDGERS {
            panic!("nomination expired");
        }

        Self::require_auth(&nominee);

        env.storage().instance().set(&DataKey::Admin, &nominee);
        env.storage().instance().remove(&DataKey::Nominee);
        env.storage().instance().remove(&DataKey::NominationLedger);
        env.storage()
            .instance()
            .set(&DataKey::AcceptLedger, &sequence);
        Self::extend_instance_ttl(env);
    }

    /// Read the pending nominee, if any.
    pub fn get_nominee(env: Env) -> Address {
        Self::get_nominee_or_none(env).expect("no pending nomination")
    }

    pub fn get_issuer_registry(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::IssuerRegistry)
            .expect("issuer registry not configured")
    }

    pub fn get_protocol_config(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::ProtocolConfig)
            .expect("protocol config not configured")
    }

    fn set_revoked(env: Env, proof_id_hash: BytesN<32>, by_admin: bool) {
        let key = DataKey::Proof(proof_id_hash.clone());
        let mut record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .expect("proof not found");

        if by_admin {
            let admin = Self::get_admin(env.clone());
            Self::require_auth(&admin);
        } else {
            Self::require_auth(&record.issuer_address);
        }

        if record.status == ProofStatus::Revoked {
            panic!("proof already revoked");
        }

        record.status = ProofStatus::Revoked;
        record.revoked_at = env.ledger().timestamp();
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env, &key);
    }

    fn extend_instance_ttl(env: Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn has_nominee(env: Env) -> bool {
        env.storage().instance().has(&DataKey::Nominee)
    }

    fn get_nominee_or_none(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Nominee)
    }

    fn get_nomination_ledger(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::NominationLedger)
            .expect("nomination ledger missing")
    }

    fn get_accept_ledger(env: Env) -> Option<u32> {
        env.storage().instance().get(&DataKey::AcceptLedger)
    }

    fn extend_proof_key_ttl(env: Env, key: &DataKey) {
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn require_auth(address: &Address) {
        address.require_auth();
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use super::{DataKey, ProofRegistryContract, ProofRegistryContractClient};
    use earnproof_shared::{
        ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_NOMINATION_EXPIRY_LEDGERS, ProofStatus,
        TTL_THRESHOLD_LEDGERS,
    };
    use issuer_registry::{IssuerRegistryContract, IssuerRegistryContractClient};
    use protocol_config::{ProtocolConfigContract, ProtocolConfigContractClient};
    use soroban_sdk::{
        testutils::{storage::Persistent as _, Ledger as _},
        Address, BytesN, Env,
    };

    const ADMIN: &str = "GCFIRY65OQE7DFP5KLNS2PF2LVZMUZYJX4OZIEQ36N2IQANUB5XVYOJR";
    const ISSUER: &str = "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U";
    const NOMINEE_TWO: &str = "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN";

    fn bytes(env: &Env, value: u8) -> BytesN<32> {
        BytesN::from_array(env, &[value; 32])
    }

    fn setup() -> (
        Env,
        ProofRegistryContractClient<'static>,
        ProtocolConfigContractClient<'static>,
        IssuerRegistryContractClient<'static>,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();
        let protocol_config_id = env.register(ProtocolConfigContract, ());
        let protocol_config_client = ProtocolConfigContractClient::new(&env, &protocol_config_id);
        let issuer_registry_id = env.register(IssuerRegistryContract, ());
        let issuer_registry_client = IssuerRegistryContractClient::new(&env, &issuer_registry_id);
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);
        let issuer_id = bytes(&env, 9);

        protocol_config_client.initialize(&admin);
        protocol_config_client.approve_schema_version(&1);
        issuer_registry_client.initialize(&admin);
        issuer_registry_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8));
        client.initialize(&admin, &issuer_registry_id, &protocol_config_id);

        (
            env,
            client,
            protocol_config_client,
            issuer_registry_client,
            issuer_registry_id,
        )
    }

    #[test]
    fn registers_and_validates_proof() {
        let (env, client, _protocol_config, _issuer_registry, issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let commitment = bytes(&env, 2);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(&proof_id, &commitment, &issuer, &1, &2_000);

        let record = client.get_proof(&proof_id);
        assert_eq!(record.proof_id_hash, proof_id);
        assert_eq!(record.commitment_hash, commitment);
        assert_eq!(record.issuer_address, issuer);
        assert_eq!(record.status, ProofStatus::Active);
        assert_eq!(client.get_issuer_registry(), issuer_registry_id);
        assert!(client.is_valid_proof(&proof_id));
        assert!(!client.is_revoked(&proof_id));
    }

    #[test]
    fn issuer_can_revoke_proof() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(&proof_id, &bytes(&env, 2), &issuer, &1, &2_000);
        client.revoke_proof(&proof_id);

        let record = client.get_proof(&proof_id);
        assert_eq!(record.status, ProofStatus::Revoked);
        assert!(client.is_revoked(&proof_id));
        assert!(!client.is_valid_proof(&proof_id));
    }

    #[test]
    #[should_panic(expected = "proof expiration must be in the future")]
    fn rejects_expired_proof() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &1,
            &0,
        );
    }

    #[test]
    #[should_panic(expected = "proof already registered")]
    fn rejects_duplicate_proof_id() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(&proof_id, &bytes(&env, 2), &issuer, &1, &2_000);
        client.register_proof(&proof_id, &bytes(&env, 3), &issuer, &1, &2_000);
    }

    #[test]
    #[should_panic(expected = "schema version is not approved")]
    fn rejects_unapproved_schema_version() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &2,
            &2_000,
        );
    }

    #[test]
    #[should_panic(expected = "protocol is paused")]
    fn rejects_registration_when_protocol_is_paused() {
        let (env, client, protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        protocol_config.pause();

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &1,
            &2_000,
        );
    }

    #[test]
    #[should_panic(expected = "issuer is not active")]
    fn rejects_inactive_issuer_address() {
        let (env, client, _protocol_config, issuer_registry, _issuer_registry_id) = setup();
        let inactive_issuer = Address::from_str(
            &env,
            "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        );
        issuer_registry.register_issuer(&bytes(&env, 10), &inactive_issuer, &bytes(&env, 11));
        issuer_registry.suspend_issuer(&bytes(&env, 10));

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &inactive_issuer,
            &1,
            &2_000,
        );
    }

    #[test]
    fn extends_proof_storage_ttl() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(&proof_id, &bytes(&env, 2), &issuer, &1, &2_000);

        env.as_contract(&client.address, || {
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::Proof(proof_id.clone()))
                    > TTL_THRESHOLD_LEDGERS
            );
        });
    }

    // ------------------------------------------------------------------
    // Admin nomination: positive paths
    // ------------------------------------------------------------------

    #[test]
    fn nomination_and_acceptance_replace_admin() {
        let (_env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let nominee = Address::from_str(&_env, ISSUER);

        client.nominate_admin(&nominee);
        assert_eq!(client.get_nominee(), nominee);

        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
    }

    #[test]
    fn acceptance_targets_current_nominee_after_replacement() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let first = Address::from_str(&env, ISSUER);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        env.ledger().set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS);
        client.nominate_admin(&second);

        client.accept_admin();
        assert_eq!(client.get_admin(), second);
    }

    #[test]
    fn cancellation_allows_immediate_renomination() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let first = Address::from_str(&env, ISSUER);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);
        client.cancel_nomination();

        // Emergency path: no cooldown waits after a cancellation.
        client.nominate_admin(&second);
        assert_eq!(client.get_nominee(), second);
    }

    #[test]
    fn expired_nomination_boundary_is_inclusive() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let nominee = Address::from_str(&env, ISSUER);

        env.ledger().set_sequence(100);
        client.nominate_admin(&nominee);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_EXPIRY_LEDGERS);
        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
    }

    #[test]
    fn replacement_allowed_at_cooldown_boundary() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let first = Address::from_str(&env, ISSUER);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS);
        client.nominate_admin(&second);
        assert_eq!(client.get_nominee(), second);
    }

    #[test]
    fn new_nomination_allowed_at_post_acceptance_boundary() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let first = Address::from_str(&env, ISSUER);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);
        client.accept_admin();

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS);
        client.nominate_admin(&second);
        assert_eq!(client.get_nominee(), second);
    }

    // ------------------------------------------------------------------
    // Admin nomination: negative paths
    // ------------------------------------------------------------------

    #[test]
    #[should_panic(expected = "nominee must differ from current admin")]
    fn rejects_nominating_current_admin() {
        let (_env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let admin = Address::from_str(&_env, ADMIN);
        client.nominate_admin(&admin);
    }

    #[test]
    #[should_panic(expected = "nominee already pending")]
    fn rejects_duplicate_pending_nominee() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let nominee = Address::from_str(&env, ISSUER);

        client.nominate_admin(&nominee);
        client.nominate_admin(&nominee);
    }

    #[test]
    #[should_panic(expected = "nomination replacement cooldown active")]
    fn rejects_replacement_within_cooldown() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let first = Address::from_str(&env, ISSUER);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS - 1);
        client.nominate_admin(&second);
    }

    #[test]
    #[should_panic(expected = "admin acceptance cooldown active")]
    fn rejects_renomination_within_post_acceptance_cooldown() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let first = Address::from_str(&env, ISSUER);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);
        client.accept_admin();

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS - 1);
        client.nominate_admin(&second);
    }

    #[test]
    #[should_panic(expected = "nomination expired")]
    fn rejects_acceptance_after_expiry_boundary() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let nominee = Address::from_str(&env, ISSUER);

        env.ledger().set_sequence(100);
        client.nominate_admin(&nominee);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_EXPIRY_LEDGERS + 1);
        client.accept_admin();
    }

    #[test]
    #[should_panic(expected = "no pending nomination")]
    fn rejects_acceptance_without_nomination() {
        let (_env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        client.accept_admin();
    }

    #[test]
    #[should_panic(expected = "no pending nomination")]
    fn rejects_cancellation_without_nomination() {
        let (_env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        client.cancel_nomination();
    }

    #[test]
    #[should_panic(expected = "no pending nomination")]
    fn rejects_nominee_read_without_nomination() {
        let (_env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        client.get_nominee();
    }

    // ------------------------------------------------------------------
    // Admin nomination: authorization targets
    // ------------------------------------------------------------------

    fn auth_setup() -> (Env, ProofRegistryContractClient<'static>, Address, Address) {
        let env = Env::default();
        let admin = Address::from_str(&env, ADMIN);
        let nominee = Address::from_str(&env, ISSUER);

        env.mock_auths(&[admin.clone()]);
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        client.initialize(&admin, &admin, &admin);

        (env, client, admin, nominee)
    }

    #[test]
    #[should_panic]
    fn nomination_requires_admin_authorization() {
        let (env, client, _admin, nominee) = auth_setup();

        env.mock_auths(&[nominee.clone()]);
        client.nominate_admin(&nominee);
    }

    #[test]
    #[should_panic]
    fn acceptance_requires_nominee_authorization() {
        let (env, client, admin, nominee) = auth_setup();

        env.mock_auths(&[admin.clone()]);
        client.nominate_admin(&nominee);

        env.mock_auths(&[admin.clone()]);
        client.accept_admin();
    }

    #[test]
    #[should_panic]
    fn cancellation_requires_admin_authorization() {
        let (env, client, admin, nominee) = auth_setup();

        env.mock_auths(&[admin.clone()]);
        client.nominate_admin(&nominee);

        env.mock_auths(&[nominee.clone()]);
        client.cancel_nomination();
    }

    #[test]
    fn acceptance_succeeds_when_nominee_authenticated() {
        let (env, client, admin, nominee) = auth_setup();

        env.mock_auths(&[admin.clone()]);
        client.nominate_admin(&nominee);

        env.mock_auths(&[admin.clone(), nominee.clone()]);
        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
    }

    #[test]
    fn admin_revoke_authorization_survives_admin_rotation() {
        // Regression: administrative revocation must authenticate against the
        // admin stored at call time, which after acceptance is the nominee.
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let nominee = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(&proof_id, &bytes(&env, 2), &issuer, &1, &2_000);

        client.nominate_admin(&nominee);
        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);

        // The new admin is authenticated (all auths mocked) and revocation
        // still succeeds after the rotation.
        client.admin_revoke_proof(&proof_id);
        assert!(client.is_revoked(&proof_id));
    }
}
