#![no_std]

// This contract forwards one route to an immutable router. The backend handles
// route discovery. The router retains responsibility for authorization and AMM math.
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, vec, Address, Bytes, Env,
    IntoVal, Symbol, Vec,
};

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
