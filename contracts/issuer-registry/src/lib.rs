#![no_std]

use earnproof_shared::{
    ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_NOMINATION_EXPIRY_LEDGERS, IssuerRecord,
    IssuerStatus, TTL_EXTEND_TO_LEDGERS, TTL_THRESHOLD_LEDGERS,
};
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env};

#[contract]
pub struct IssuerRegistryContract;

#[contracttype]
enum DataKey {
    Admin,
    Nominee,
    NominationLedger,
    AcceptLedger,
    Issuer(BytesN<32>),
    AddressIssuer(Address),
}

#[contractimpl]
impl IssuerRegistryContract {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }

        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Admin, &admin);
        Self::extend_instance_ttl(env);
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("not initialized")
    }

    /// Nominate a new registry administrator, subject to nomination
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

    pub fn register_issuer(
        env: Env,
        issuer_id_hash: BytesN<32>,
        issuer_address: Address,
        metadata_hash: BytesN<32>,
    ) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        let key = DataKey::Issuer(issuer_id_hash.clone());
        if env.storage().persistent().has(&key) {
            panic!("issuer already registered");
        }

        let address_key = DataKey::AddressIssuer(issuer_address.clone());
        if env.storage().persistent().has(&address_key) {
            panic!("issuer address already registered");
        }

        let now = env.ledger().timestamp();
        let record = IssuerRecord {
            issuer_id_hash: issuer_id_hash.clone(),
            issuer_address: issuer_address.clone(),
            metadata_hash,
            status: IssuerStatus::Active,
            created_at: now,
            updated_at: now,
        };

        env.storage().persistent().set(&key, &record);
        env.storage()
            .persistent()
            .set(&address_key, &issuer_id_hash);
        Self::extend_issuer_ttl(env.clone(), issuer_id_hash.clone());
        Self::extend_address_ttl(env, issuer_address);
    }

    pub fn update_issuer(env: Env, issuer_id_hash: BytesN<32>, metadata_hash: BytesN<32>) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        let key = DataKey::Issuer(issuer_id_hash);
        let mut record: IssuerRecord = env
            .storage()
            .persistent()
            .get(&key)
            .expect("issuer not found");

        if record.status == IssuerStatus::Revoked {
            panic!("revoked issuer cannot be updated");
        }

        record.metadata_hash = metadata_hash;
        record.updated_at = env.ledger().timestamp();
        env.storage().persistent().set(&key, &record);
        Self::extend_issuer_key_ttl(env, &key);
    }

    pub fn suspend_issuer(env: Env, issuer_id_hash: BytesN<32>) {
        Self::set_status(env, issuer_id_hash, IssuerStatus::Suspended);
    }

    pub fn reactivate_issuer(env: Env, issuer_id_hash: BytesN<32>) {
        Self::set_status(env, issuer_id_hash, IssuerStatus::Active);
    }

    pub fn revoke_issuer(env: Env, issuer_id_hash: BytesN<32>) {
        Self::set_status(env, issuer_id_hash, IssuerStatus::Revoked);
    }

    pub fn rotate_issuer_address(env: Env, issuer_id_hash: BytesN<32>, new_address: Address) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        let key = DataKey::Issuer(issuer_id_hash.clone());
        let mut record: IssuerRecord = env
            .storage()
            .persistent()
            .get(&key)
            .expect("issuer not found");

        if record.status == IssuerStatus::Revoked {
            panic!("revoked issuer cannot rotate address");
        }

        let new_address_key = DataKey::AddressIssuer(new_address.clone());
        if env.storage().persistent().has(&new_address_key) {
            panic!("issuer address already registered");
        }

        env.storage()
            .persistent()
            .remove(&DataKey::AddressIssuer(record.issuer_address.clone()));
        record.issuer_address = new_address.clone();
        record.updated_at = env.ledger().timestamp();
        env.storage().persistent().set(&key, &record);
        env.storage()
            .persistent()
            .set(&new_address_key, &issuer_id_hash);
        Self::extend_issuer_key_ttl(env.clone(), &key);
        Self::extend_address_ttl(env, new_address);
    }

    pub fn get_issuer(env: Env, issuer_id_hash: BytesN<32>) -> IssuerRecord {
        let key = DataKey::Issuer(issuer_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .expect("issuer not found");
        Self::extend_issuer_key_ttl(env, &key);
        record
    }

    pub fn is_active_issuer(env: Env, issuer_id_hash: BytesN<32>) -> bool {
        let record = Self::get_issuer(env, issuer_id_hash);
        record.status == IssuerStatus::Active
    }

    pub fn is_active_address(env: Env, issuer_address: Address) -> bool {
        let issuer_id_hash: BytesN<32> = env
            .storage()
            .persistent()
            .get(&DataKey::AddressIssuer(issuer_address.clone()))
            .expect("issuer address not found");

        Self::is_active_issuer(env, issuer_id_hash)
    }

    fn set_status(env: Env, issuer_id_hash: BytesN<32>, status: IssuerStatus) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        let key = DataKey::Issuer(issuer_id_hash);
        let mut record: IssuerRecord = env
            .storage()
            .persistent()
            .get(&key)
            .expect("issuer not found");

        if record.status == IssuerStatus::Revoked && status != IssuerStatus::Revoked {
            panic!("revoked issuer cannot be reactivated");
        }

        record.status = status;
        record.updated_at = env.ledger().timestamp();
        env.storage().persistent().set(&key, &record);
        Self::extend_issuer_key_ttl(env, &key);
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

    fn extend_issuer_ttl(env: Env, issuer_id_hash: BytesN<32>) {
        Self::extend_issuer_key_ttl(env, &DataKey::Issuer(issuer_id_hash));
    }

    fn extend_issuer_key_ttl(env: Env, key: &DataKey) {
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn extend_address_ttl(env: Env, issuer_address: Address) {
        env.storage().persistent().extend_ttl(
            &DataKey::AddressIssuer(issuer_address),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
    }

    fn require_auth(address: &Address) {
        address.require_auth();
    }

    pub fn get_issuer_by_address(env: Env, issuer_address: Address) -> IssuerRecord {
        let issuer_id_hash: BytesN<32> = env
            .storage()
            .persistent()
            .get(&DataKey::AddressIssuer(issuer_address.clone()))
            .expect("issuer address not found");

        let record = env
            .storage()
            .persistent()
            .get(&DataKey::Issuer(issuer_id_hash))
            .expect("issuer not found");
        Self::extend_address_ttl(env, issuer_address);
        record
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use super::{DataKey, IssuerRegistryContract, IssuerRegistryContractClient};
    use earnproof_shared::{
        ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_NOMINATION_EXPIRY_LEDGERS, IssuerStatus,
        TTL_THRESHOLD_LEDGERS,
    };
    use soroban_sdk::{
        testutils::{storage::Persistent as _, Ledger as _},
        Address, BytesN, Env,
    };

    const ADMIN: &str = "GCFIRY65OQE7DFP5KLNS2PF2LVZMUZYJX4OZIEQ36N2IQANUB5XVYOJR";
    const ISSUER_ONE: &str = "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U";
    const ISSUER_TWO: &str = "GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG";

    fn bytes(env: &Env, value: u8) -> BytesN<32> {
        BytesN::from_array(env, &[value; 32])
    }

    fn setup() -> (Env, IssuerRegistryContractClient<'static>, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(IssuerRegistryContract, ());
        let client = IssuerRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        client.initialize(&admin);
        (env, client, admin)
    }

    #[test]
    fn registers_and_reads_active_issuer() {
        let (env, client, _admin) = setup();
        let issuer_id = bytes(&env, 1);
        let metadata_hash = bytes(&env, 2);
        let issuer_address = Address::from_str(&env, ISSUER_ONE);

        client.register_issuer(&issuer_id, &issuer_address, &metadata_hash);

        let record = client.get_issuer(&issuer_id);
        assert_eq!(record.issuer_id_hash, issuer_id);
        assert_eq!(record.issuer_address, issuer_address);
        assert_eq!(record.metadata_hash, metadata_hash);
        assert_eq!(record.status, IssuerStatus::Active);
        assert!(client.is_active_issuer(&issuer_id));
        assert!(client.is_active_address(&issuer_address));
    }

    #[test]
    fn status_transitions_reject_reactivated_revoked_issuer() {
        let (env, client, _admin) = setup();
        let issuer_id = bytes(&env, 1);
        let issuer_address = Address::from_str(&env, ISSUER_ONE);

        client.register_issuer(&issuer_id, &issuer_address, &bytes(&env, 2));
        client.suspend_issuer(&issuer_id);
        assert!(!client.is_active_issuer(&issuer_id));

        client.reactivate_issuer(&issuer_id);
        assert!(client.is_active_issuer(&issuer_id));

        client.revoke_issuer(&issuer_id);
        assert!(!client.is_active_issuer(&issuer_id));
    }

    #[test]
    #[should_panic(expected = "issuer already registered")]
    fn rejects_duplicate_issuer_id() {
        let (env, client, _admin) = setup();
        let issuer_id = bytes(&env, 1);
        let issuer_address = Address::from_str(&env, ISSUER_ONE);

        client.register_issuer(&issuer_id, &issuer_address, &bytes(&env, 2));
        client.register_issuer(
            &issuer_id,
            &Address::from_str(&env, ISSUER_TWO),
            &bytes(&env, 3),
        );
    }

    #[test]
    #[should_panic(expected = "revoked issuer cannot be reactivated")]
    fn revoked_issuer_cannot_be_reactivated() {
        let (env, client, _admin) = setup();
        let issuer_id = bytes(&env, 1);
        let issuer_address = Address::from_str(&env, ISSUER_ONE);

        client.register_issuer(&issuer_id, &issuer_address, &bytes(&env, 2));
        client.revoke_issuer(&issuer_id);
        client.reactivate_issuer(&issuer_id);
    }

    #[test]
    fn extends_issuer_storage_ttl() {
        let (env, client, _admin) = setup();
        let issuer_id = bytes(&env, 1);
        let issuer_address = Address::from_str(&env, ISSUER_ONE);

        client.register_issuer(&issuer_id, &issuer_address, &bytes(&env, 2));

        env.as_contract(&client.address, || {
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::Issuer(issuer_id.clone()))
                    > TTL_THRESHOLD_LEDGERS
            );
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::AddressIssuer(issuer_address.clone()))
                    > TTL_THRESHOLD_LEDGERS
            );
        });
    }

    // ------------------------------------------------------------------
    // Admin nomination: positive paths
    // ------------------------------------------------------------------

    #[test]
    fn nomination_and_acceptance_replace_admin() {
        let (_env, client, admin) = setup();
        let nominee = Address::from_str(&_env, ISSUER_ONE);

        client.nominate_admin(&nominee);
        assert_eq!(client.get_nominee(), nominee);

        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
        assert_ne!(client.get_admin(), admin);
    }

    #[test]
    fn acceptance_targets_current_nominee_after_replacement() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, ISSUER_ONE);
        let second = Address::from_str(&env, ISSUER_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        env.ledger().set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS);
        client.nominate_admin(&second);

        client.accept_admin();
        assert_eq!(client.get_admin(), second);
    }

    #[test]
    fn cancellation_allows_immediate_renomination() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, ISSUER_ONE);
        let second = Address::from_str(&env, ISSUER_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);
        client.cancel_nomination();

        // Emergency path: no cooldown waits after a cancellation.
        client.nominate_admin(&second);
        assert_eq!(client.get_nominee(), second);
    }

    #[test]
    fn expired_nomination_boundary_is_inclusive() {
        let (env, client, _admin) = setup();
        let nominee = Address::from_str(&env, ISSUER_ONE);

        env.ledger().set_sequence(100);
        client.nominate_admin(&nominee);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_EXPIRY_LEDGERS);
        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
    }

    #[test]
    fn replacement_allowed_at_cooldown_boundary() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, ISSUER_ONE);
        let second = Address::from_str(&env, ISSUER_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS);
        client.nominate_admin(&second);
        assert_eq!(client.get_nominee(), second);
    }

    #[test]
    fn new_nomination_allowed_at_post_acceptance_boundary() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, ISSUER_ONE);
        let second = Address::from_str(&env, ISSUER_TWO);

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
        let (_env, client, admin) = setup();
        client.nominate_admin(&admin);
    }

    #[test]
    #[should_panic(expected = "nominee already pending")]
    fn rejects_duplicate_pending_nominee() {
        let (env, client, _admin) = setup();
        let nominee = Address::from_str(&env, ISSUER_ONE);

        client.nominate_admin(&nominee);
        client.nominate_admin(&nominee);
    }

    #[test]
    #[should_panic(expected = "nomination replacement cooldown active")]
    fn rejects_replacement_within_cooldown() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, ISSUER_ONE);
        let second = Address::from_str(&env, ISSUER_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS - 1);
        client.nominate_admin(&second);
    }

    #[test]
    #[should_panic(expected = "admin acceptance cooldown active")]
    fn rejects_renomination_within_post_acceptance_cooldown() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, ISSUER_ONE);
        let second = Address::from_str(&env, ISSUER_TWO);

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
        let (env, client, _admin) = setup();
        let nominee = Address::from_str(&env, ISSUER_ONE);

        env.ledger().set_sequence(100);
        client.nominate_admin(&nominee);

        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_EXPIRY_LEDGERS + 1);
        client.accept_admin();
    }

    #[test]
    #[should_panic(expected = "no pending nomination")]
    fn rejects_acceptance_without_nomination() {
        let (_env, client, _admin) = setup();
        client.accept_admin();
    }

    #[test]
    #[should_panic(expected = "no pending nomination")]
    fn rejects_cancellation_without_nomination() {
        let (_env, client, _admin) = setup();
        client.cancel_nomination();
    }

    #[test]
    #[should_panic(expected = "no pending nomination")]
    fn rejects_nominee_read_without_nomination() {
        let (_env, client, _admin) = setup();
        client.get_nominee();
    }

    // ------------------------------------------------------------------
    // Admin nomination: authorization targets
    // ------------------------------------------------------------------

    fn auth_setup() -> (Env, IssuerRegistryContractClient<'static>, Address, Address) {
        let env = Env::default();
        let admin = Address::from_str(&env, ADMIN);
        let nominee = Address::from_str(&env, ISSUER_ONE);

        env.mock_auths(&[admin.clone()]);
        let contract_id = env.register(IssuerRegistryContract, ());
        let client = IssuerRegistryContractClient::new(&env, &contract_id);
        client.initialize(&admin);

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
}
