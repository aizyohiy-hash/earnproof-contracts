#![no_std]

use earnproof_shared::{
    ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_NOMINATION_EXPIRY_LEDGERS, TTL_EXTEND_TO_LEDGERS,
    TTL_THRESHOLD_LEDGERS,
};
use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Address, Env};

#[contract]
pub struct ProtocolConfigContract;

#[contracttype]
enum DataKey {
    Admin,
    Nominee,
    NominationLedger,
    AcceptLedger,
    Paused,
    ConfigVersion,
    SchemaVersion(u32),
}

#[contractevent]
pub struct Initialized {
    pub admin: Address,
}

#[contractevent]
pub struct AdminNominated {
    pub nominee: Address,
}

#[contractevent]
pub struct AdminNominationCancelled;

#[contractevent]
pub struct AdminAccepted {
    pub new_admin: Address,
}

#[contractevent]
pub struct Paused {
    pub paused: bool,
}

#[contractevent]
pub struct Unpaused {
    pub paused: bool,
}

#[contractevent]
pub struct SchemaApproved {
    pub version: u32,
}

#[contractevent]
pub struct SchemaDeprecated {
    pub version: u32,
}

#[contractimpl]
impl ProtocolConfigContract {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }

        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Paused, &false);
        env.storage()
            .instance()
            .set(&DataKey::ConfigVersion, &1_u32);
        Self::extend_instance_ttl(env.clone());
        Initialized { admin }.publish(&env);
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("not initialized")
    }

    /// Nominate a new protocol administrator.
    ///
    /// Governed by two cooldown rules:
    ///
    /// - Replacing a *pending* nomination with a different nominee is blocked
    ///   until `ADMIN_NOMINATION_COOLDOWN_LEDGERS` have elapsed since that
    ///   nomination was recorded. This is the anti-churn rule for repeated
    ///   nominations.
    /// - Starting a nomination after a successful admin acceptance is blocked
    ///   until the same cooldown has elapsed since the acceptance.
    ///
    /// The cooldown never traps a compromised nomination: the admin can always
    /// call `cancel_nomination` immediately and then nominate a replacement,
    /// because cancellation clears the pending state the replacement cooldown
    /// guards.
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
        Self::bump_config_version(env.clone());
        AdminNominated { nominee: new_admin }.publish(&env);
    }

    /// Emergency cancellation of a pending nomination.
    ///
    /// Always available to the admin regardless of any cooldown, so a
    /// compromised nomination can never trap protocol governance.
    pub fn cancel_nomination(env: Env) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);

        if !Self::has_nominee(env.clone()) {
            panic!("no pending nomination");
        }

        env.storage().instance().remove(&DataKey::Nominee);
        env.storage().instance().remove(&DataKey::NominationLedger);
        Self::bump_config_version(env.clone());
        AdminNominationCancelled {}.publish(&env);
    }

    /// Accept the currently pending nomination.
    ///
    /// The nominee stored at acceptance time is the address that must
    /// authenticate and the address that becomes admin. If the nomination was
    /// replaced after cooldown, acceptance resolves to the newest nominee, so
    /// an earlier nominee can never claim admin.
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
        Self::bump_config_version(env.clone());
        AdminAccepted { new_admin: nominee }.publish(&env);
    }

    /// Read the pending nominee, if any.
    pub fn get_nominee(env: Env) -> Address {
        Self::get_nominee_or_none(env).expect("no pending nomination")
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    pub fn pause(env: Env) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Paused, &true);
        Self::bump_config_version(env.clone());
        Paused { paused: true }.publish(&env);
    }

    pub fn unpause(env: Env) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Paused, &false);
        Self::bump_config_version(env.clone());
        Unpaused { paused: false }.publish(&env);
    }

    pub fn approve_schema_version(env: Env, version: u32) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);
        Self::ensure_nonzero_version(version);
        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(version), &true);
        Self::extend_schema_ttl(env.clone(), version);
        Self::bump_config_version(env.clone());
        SchemaApproved { version }.publish(&env);
    }

    pub fn deprecate_schema_version(env: Env, version: u32) {
        let admin = Self::get_admin(env.clone());
        Self::require_auth(&admin);
        Self::ensure_nonzero_version(version);
        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(version), &false);
        Self::extend_schema_ttl(env.clone(), version);
        Self::bump_config_version(env.clone());
        SchemaDeprecated { version }.publish(&env);
    }

    pub fn is_schema_version_approved(env: Env, version: u32) -> bool {
        if version == 0 {
            return false;
        }

        let key = DataKey::SchemaVersion(version);
        let approved = env.storage().persistent().get(&key).unwrap_or(false);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        approved
    }

    pub fn get_config_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::ConfigVersion)
            .unwrap_or(0)
    }

    fn ensure_nonzero_version(version: u32) {
        if version == 0 {
            panic!("schema version must be greater than zero");
        }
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

    fn bump_config_version(env: Env) {
        let current = Self::get_config_version(env.clone());
        env.storage()
            .instance()
            .set(&DataKey::ConfigVersion, &(current + 1));
        Self::extend_instance_ttl(env);
    }

    fn extend_instance_ttl(env: Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn extend_schema_ttl(env: Env, version: u32) {
        env.storage().persistent().extend_ttl(
            &DataKey::SchemaVersion(version),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
    }

    fn require_auth(address: &Address) {
        address.require_auth();
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use super::{DataKey, ProtocolConfigContract, ProtocolConfigContractClient};
    use earnproof_shared::{
        ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_NOMINATION_EXPIRY_LEDGERS,
        TTL_THRESHOLD_LEDGERS,
    };
    use soroban_sdk::{
        testutils::{storage::Persistent as _, Ledger as _},
        Address, Env,
    };

    const ADMIN: &str = "GCFIRY65OQE7DFP5KLNS2PF2LVZMUZYJX4OZIEQ36N2IQANUB5XVYOJR";

    fn setup() -> (Env, ProtocolConfigContractClient<'static>, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        client.initialize(&admin);
        (env, client, admin)
    }

    #[test]
    fn initializes_config_defaults() {
        let (_env, client, admin) = setup();

        assert_eq!(client.get_admin(), admin);
        assert!(!client.is_paused());
        assert_eq!(client.get_config_version(), 1);
        assert!(!client.is_schema_version_approved(&1));
    }

    #[test]
    fn pause_and_unpause_bump_config_version() {
        let (_env, client, _admin) = setup();

        client.pause();
        assert!(client.is_paused());
        assert_eq!(client.get_config_version(), 2);

        client.unpause();
        assert!(!client.is_paused());
        assert_eq!(client.get_config_version(), 3);
    }

    #[test]
    fn schema_versions_can_be_approved_and_deprecated() {
        let (_env, client, _admin) = setup();

        client.approve_schema_version(&1);
        assert!(client.is_schema_version_approved(&1));

        client.deprecate_schema_version(&1);
        assert!(!client.is_schema_version_approved(&1));
    }

    #[test]
    #[should_panic(expected = "schema version must be greater than zero")]
    fn rejects_zero_schema_version() {
        let (_env, client, _admin) = setup();
        client.approve_schema_version(&0);
    }

    #[test]
    fn extends_schema_storage_ttl() {
        let (env, client, _admin) = setup();

        client.approve_schema_version(&7);

        env.as_contract(&client.address, || {
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::SchemaVersion(7))
                    > TTL_THRESHOLD_LEDGERS
            );
        });
    }

    // ------------------------------------------------------------------
    // Admin nomination: positive paths
    // ------------------------------------------------------------------

    const NOMINEE_ONE: &str = "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U";
    const NOMINEE_TWO: &str = "GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG";

    #[test]
    fn nomination_and_acceptance_replace_admin() {
        let (_env, client, admin) = setup();
        let nominee = Address::from_str(&_env, NOMINEE_ONE);

        client.nominate_admin(&nominee);
        assert_eq!(client.get_nominee(), nominee);
        assert_eq!(client.get_config_version(), 2);

        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
        assert_ne!(client.get_admin(), admin);
        assert_eq!(client.get_config_version(), 3);
    }

    #[test]
    fn acceptance_targets_current_nominee_after_replacement() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, NOMINEE_ONE);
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
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, NOMINEE_ONE);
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
        let (env, client, _admin) = setup();
        let nominee = Address::from_str(&env, NOMINEE_ONE);

        env.ledger().set_sequence(100);
        client.nominate_admin(&nominee);

        // Exactly at the expiry boundary acceptance still succeeds.
        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_EXPIRY_LEDGERS);
        client.accept_admin();
        assert_eq!(client.get_admin(), nominee);
    }

    #[test]
    fn replacement_allowed_at_cooldown_boundary() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, NOMINEE_ONE);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);

        // Exactly at the cooldown boundary replacement succeeds.
        env.ledger()
            .set_sequence(100 + ADMIN_NOMINATION_COOLDOWN_LEDGERS);
        client.nominate_admin(&second);
        assert_eq!(client.get_nominee(), second);
    }

    #[test]
    fn new_nomination_allowed_at_post_acceptance_boundary() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, NOMINEE_ONE);
        let second = Address::from_str(&env, NOMINEE_TWO);

        env.ledger().set_sequence(100);
        client.nominate_admin(&first);
        client.accept_admin();

        // Admin is now the former nominee; auth is mocked for everyone.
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
        let nominee = Address::from_str(&env, NOMINEE_ONE);

        client.nominate_admin(&nominee);
        client.nominate_admin(&nominee);
    }

    #[test]
    #[should_panic(expected = "nomination replacement cooldown active")]
    fn rejects_replacement_within_cooldown() {
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, NOMINEE_ONE);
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
        let (env, client, _admin) = setup();
        let first = Address::from_str(&env, NOMINEE_ONE);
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
        let (env, client, _admin) = setup();
        let nominee = Address::from_str(&env, NOMINEE_ONE);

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

    fn auth_setup() -> (Env, ProtocolConfigContractClient<'static>, Address, Address) {
        let env = Env::default();
        let admin = Address::from_str(&env, ADMIN);
        let nominee = Address::from_str(&env, NOMINEE_ONE);

        env.mock_auths(&[admin.clone()]);
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        client.initialize(&admin);

        (env, client, admin, nominee)
    }

    #[test]
    #[should_panic]
    fn nomination_requires_admin_authorization() {
        let (env, client, _admin, nominee) = auth_setup();

        // Only the nominee is authenticated, so the admin's require_auth
        // inside nominate_admin fails.
        env.mock_auths(&[nominee.clone()]);
        client.nominate_admin(&nominee);
    }

    #[test]
    #[should_panic]
    fn acceptance_requires_nominee_authorization() {
        let (env, client, admin, nominee) = auth_setup();

        env.mock_auths(&[admin.clone()]);
        client.nominate_admin(&nominee);

        // Only the admin is authenticated, so the nominee's require_auth
        // inside accept_admin fails.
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
