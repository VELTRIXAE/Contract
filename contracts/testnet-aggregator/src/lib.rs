#![no_std]

// This contract forwards one route to an immutable router. The backend handles
// route discovery. The router retains responsibility for authorization and AMM math.
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, vec, Address, Bytes, Env,
    IntoVal, Symbol, Vec,
};

// Matches the AMM. Soroban archives an instance whose TTL runs out, and a call alone does not extend it.
const TTL_THRESHOLD: u32 = 30_000;
const TTL_EXTEND_TO: u32 = 120_000;

#[contracttype]
#[derive(Clone)]
pub struct Route {
    pub protocol_id: u32,
    pub path: Vec<Address>,
    pub parts: u32,
    pub bytes: Option<Bytes>,
}

#[contracttype]
#[derive(Clone)]
pub struct Adapter {
    pub protocol_id: u32,
    pub router: Address,
    pub paused: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidRoute = 1,
    InvalidAmount = 2,
    Expired = 3,
    MissingRouter = 4,
}

#[contract]
pub struct TestnetAggregator;

#[contractimpl]
impl TestnetAggregator {
    pub fn __constructor(env: Env, router: Address) {
        env.storage()
            .instance()
            .set(&symbol_short!("router"), &router);
    }

    pub fn get_adapters(env: Env) -> Result<Vec<Adapter>, Error> {
        Ok(vec![
            &env,
            Adapter {
                protocol_id: 0,
                router: router(&env)?,
                paused: false,
            },
        ])
    }

    pub fn swap_exact_tokens_for_tokens(
        env: Env,
        token_in: Address,
        token_out: Address,
        amount_in: i128,
        amount_out_min: i128,
        distribution: Vec<Route>,
        to: Address,
        deadline: u64,
    ) -> Result<Vec<i128>, Error> {
        let path = validate(
            &env,
            &token_in,
            &token_out,
            amount_in,
            amount_out_min,
            distribution,
            deadline,
        )?;
        // Anchor the wallet authorization at this entry point before the router call.
        to.require_auth();
        keep_alive(&env);
        Ok(env.invoke_contract(
            &router(&env)?,
            &Symbol::new(&env, "swap_exact_tokens_for_tokens"),
            vec![
                &env,
                amount_in.into_val(&env),
                amount_out_min.into_val(&env),
                path.into_val(&env),
                to.into_val(&env),
                deadline.into_val(&env),
            ],
        ))
    }

    pub fn swap_tokens_for_exact_tokens(
        env: Env,
        token_in: Address,
        token_out: Address,
        amount_out: i128,
        amount_in_max: i128,
        distribution: Vec<Route>,
        to: Address,
        deadline: u64,
    ) -> Result<Vec<i128>, Error> {
        let path = validate(
            &env,
            &token_in,
            &token_out,
            amount_out,
            amount_in_max,
            distribution,
            deadline,
        )?;
        // Anchor the wallet authorization at this entry point before the router call.
        to.require_auth();
        keep_alive(&env);
        Ok(env.invoke_contract(
            &router(&env)?,
            &Symbol::new(&env, "swap_tokens_for_exact_tokens"),
            vec![
                &env,
                amount_out.into_val(&env),
                amount_in_max.into_val(&env),
                path.into_val(&env),
                to.into_val(&env),
                deadline.into_val(&env),
            ],
        ))
    }
}

fn keep_alive(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn router(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&symbol_short!("router"))
        .ok_or(Error::MissingRouter)
}

fn validate(
    env: &Env,
    token_in: &Address,
    token_out: &Address,
    amount: i128,
    limit: i128,
    distribution: Vec<Route>,
    deadline: u64,
) -> Result<Vec<Address>, Error> {
    if amount <= 0 || limit <= 0 {
        return Err(Error::InvalidAmount);
    }
    if deadline <= env.ledger().timestamp() {
        return Err(Error::Expired);
    }
    if distribution.len() != 1 || token_in == token_out {
        return Err(Error::InvalidRoute);
    }
    let route = distribution.first().ok_or(Error::InvalidRoute)?;
    if route.protocol_id != 0
        || route.parts != 1
        || route.bytes.is_some()
        || !(2..=4).contains(&route.path.len())
        || route.path.first().as_ref() != Some(token_in)
        || route.path.last().as_ref() != Some(token_out)
    {
        return Err(Error::InvalidRoute);
    }
    for i in 1..route.path.len() {
        let address = route.path.get_unchecked(i);
        for j in 0..i {
            if route.path.get_unchecked(j) == address {
                return Err(Error::InvalidRoute);
            }
        }
    }
    Ok(route.path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn exposes_the_constructor_router() {
        let env = Env::default();
        let router = Address::generate(&env);
        let id = env.register(TestnetAggregator, (&router,));
        let adapter = TestnetAggregatorClient::new(&env, &id)
            .get_adapters()
            .first()
            .unwrap();
        assert_eq!(adapter.router, router);
        assert_eq!(adapter.protocol_id, 0);
        assert!(!adapter.paused);
    }

    #[test]
    fn exact_output_forwarder_preserves_the_pool_when_the_cap_is_too_low() {
        use soroban_sdk::token::{Client, StellarAssetClient};
        use veltrixae_amm::{Amm, AmmClient};

        let env = Env::default();
        env.mock_all_auths();
        let issuer = Address::generate(&env);
        let lp = Address::generate(&env);
        let wallet = Address::generate(&env);
        let a = env
            .register_stellar_asset_contract_v2(issuer.clone())
            .address();
        let b = env.register_stellar_asset_contract_v2(issuer).address();
        let amm_id = env.register(Amm, (&a, &b));
        let amm = AmmClient::new(&env, &amm_id);
        let forwarder_id = env.register(TestnetAggregator, (&amm_id,));
        let forwarder = TestnetAggregatorClient::new(&env, &forwarder_id);
        for (asset, holder, amount) in [(&a, &lp, 10_000), (&b, &lp, 20_000), (&b, &wallet, 3_000)]
        {
            StellarAssetClient::new(&env, asset).mint(holder, &amount);
        }
        let deadline = 100;
        amm.deposit(&lp, &10_000, &20_000, &1, &deadline);

        let path = vec![&env, b.clone(), a.clone()];
        let route = vec![
            &env,
            Route {
                protocol_id: 0,
                path: path.clone(),
                parts: 1,
                bytes: None,
            },
        ];
        let token_a = Client::new(&env, &a);
        let token_b = Client::new(&env, &b);
        let balances = |owner| (token_a.balance(owner), token_b.balance(owner));
        let desired = 1_000;
        let required = 2_230;
        assert_eq!(
            amm.router_get_amounts_in(&desired, &path),
            vec![&env, required, desired]
        );
        assert!(forwarder
            .try_swap_tokens_for_exact_tokens(
                &b,
                &a,
                &desired,
                &(required - 1),
                &route,
                &wallet,
                &deadline,
            )
            .is_err());
        assert_eq!(amm.get_reserves(), (10_000, 20_000));
        assert_eq!(balances(&amm_id), (10_000, 20_000));
        assert_eq!(balances(&wallet), (0, 3_000));

        assert_eq!(
            forwarder.swap_tokens_for_exact_tokens(
                &b, &a, &desired, &required, &route, &wallet, &deadline,
            ),
            vec![&env, required, desired]
        );
        assert_eq!(amm.get_reserves(), (9_000, 22_230));
        assert_eq!(balances(&amm_id), (9_000, 22_230));
        assert_eq!(balances(&wallet), (1_000, 770));
        assert_eq!(balances(&forwarder_id), (0, 0));
    }

    #[test]
    fn swaps_keep_the_forwarder_instance_alive() {
        use soroban_sdk::testutils::{storage::Instance as _, Ledger as _};
        use soroban_sdk::token::StellarAssetClient;
        use veltrixae_amm::{Amm, AmmClient};

        let env = Env::default();
        env.mock_all_auths();
        env.ledger().with_mut(|ledger| {
            ledger.min_persistent_entry_ttl = TTL_THRESHOLD;
            ledger.max_entry_ttl = TTL_EXTEND_TO * 2;
        });
        let issuer = Address::generate(&env);
        let lp = Address::generate(&env);
        let wallet = Address::generate(&env);
        let a = env
            .register_stellar_asset_contract_v2(issuer.clone())
            .address();
        let b = env.register_stellar_asset_contract_v2(issuer).address();
        let amm_id = env.register(Amm, (&a, &b));
        let forwarder_id = env.register(TestnetAggregator, (&amm_id,));
        let forwarder = TestnetAggregatorClient::new(&env, &forwarder_id);
        for (asset, holder) in [(&a, &lp), (&b, &lp), (&a, &wallet)] {
            StellarAssetClient::new(&env, asset).mint(holder, &10_000);
        }
        let deadline = 100;
        AmmClient::new(&env, &amm_id).deposit(&lp, &10_000, &10_000, &1, &deadline);
        let route = vec![
            &env,
            Route {
                protocol_id: 0,
                path: vec![&env, a.clone(), b.clone()],
                parts: 1,
                bytes: None,
            },
        ];
        let ttl = || env.as_contract(&forwarder_id, || env.storage().instance().get_ttl());

        // A swap close to expiry renews the instance.
        env.ledger()
            .with_mut(|ledger| ledger.sequence_number += 100);
        assert!(ttl() < TTL_THRESHOLD);
        forwarder.swap_exact_tokens_for_tokens(&a, &b, &100, &1, &route, &wallet, &deadline);
        assert_eq!(ttl(), TTL_EXTEND_TO);

        // The exact-output entry point renews it too.
        env.ledger()
            .with_mut(|ledger| ledger.sequence_number += TTL_EXTEND_TO - TTL_THRESHOLD + 1);
        assert!(ttl() < TTL_THRESHOLD);
        forwarder.swap_tokens_for_exact_tokens(&a, &b, &10, &100, &route, &wallet, &deadline);
        assert_eq!(ttl(), TTL_EXTEND_TO);
    }

    #[test]
    fn rejects_repeated_route_tokens() {
        let env = Env::default();
        let input = Address::generate(&env);
        let output = Address::generate(&env);
        let route = Route {
            protocol_id: 0,
            path: vec![&env, input.clone(), input.clone(), output.clone()],
            parts: 1,
            bytes: None,
        };
        assert_eq!(
            validate(&env, &input, &output, 10, 1, vec![&env, route], 100),
            Err(Error::InvalidRoute)
        );
    }
}
