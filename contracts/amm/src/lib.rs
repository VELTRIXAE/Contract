#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, vec, Address, Env,
    Vec,
};

mod math;

const TTL_THRESHOLD: u32 = 30_000;
const TTL_EXTEND_TO: u32 = 120_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    Amount = 1,
    Liquidity = 2,
    Pair = 3,
    Deadline = 4,
    Limit = 5,
    Balance = 6,
}

#[contracttype]
#[derive(Clone)]
enum Key {
    Tokens,
    Pool,
    Shares(Address),
}

#[contracttype]
#[derive(Clone, Default)]
struct Pool {
    a: i128,
    b: i128,
    shares: i128,
}

#[contract]
pub struct Amm;

#[contractimpl]
impl Amm {
    pub fn __constructor(env: Env, a: Address, b: Address) -> Result<(), Error> {
        if a == b || a == env.current_contract_address() || b == env.current_contract_address() {
            return Err(Error::Pair);
        }
        env.storage().instance().set(&Key::Tokens, &(a, b));
        env.storage().instance().set(&Key::Pool, &Pool::default());
        Ok(())
    }

    pub fn token_0(env: Env) -> Address {
        tokens(&env).0
    }

    pub fn token_1(env: Env) -> Address {
        tokens(&env).1
    }

    pub fn get_reserves(env: Env) -> (i128, i128) {
        let pool = state(&env);
        (pool.a, pool.b)
    }

    // One immutable pool provides discovery and routing. There is no unbounded registry.
    pub fn factory(env: Env) -> Address {
        env.current_contract_address()
    }

    pub fn get_factory(env: Env) -> Address {
        env.current_contract_address()
    }

    pub fn all_pairs_length(_env: Env) -> u32 {
        1
    }

    pub fn all_pairs(env: Env, index: u32) -> Result<Address, Error> {
        if index != 0 {
            return Err(Error::Pair);
        }
        Ok(env.current_contract_address())
    }

    pub fn get_pair(env: Env, a: Address, b: Address) -> Result<Address, Error> {
        direction(&env, &a, &b)?;
        Ok(env.current_contract_address())
    }

    pub fn share_balance(env: Env, owner: Address) -> i128 {
        shares(&env, &owner)
    }

    pub fn deposit(
        env: Env,
        owner: Address,
        max_a: i128,
        max_b: i128,
        min_shares: i128,
        deadline: u64,
    ) -> Result<(i128, i128, i128), Error> {
        authorize(&env, &owner, deadline)?;
        math::amount(max_a)?;
        math::amount(max_b)?;
        math::amount(min_shares)?;
        let mut pool = state(&env);
        let (a, b, minted) = if pool.shares == 0 {
            // A share is denominated in token A units on the first deposit.
            (max_a, max_b, max_a)
        } else {
            let minted = (max_a * pool.shares / pool.a).min(max_b * pool.shares / pool.b);
            math::amount(minted)?;
            (
                math::ceil(minted * pool.a, pool.shares),
                math::ceil(minted * pool.b, pool.shares),
                minted,
            )
        };
        if minted < min_shares {
            return Err(Error::Limit);
        }
        pool.a = math::amount(pool.a + a)?;
        pool.b = math::amount(pool.b + b)?;
        pool.shares = math::amount(pool.shares + minted)?;
        let next = shares(&env, &owner) + minted;
        let (token_a, token_b) = tokens(&env);
        let address = env.current_contract_address();
        transfer(&env, &token_a, &owner, &address, a)?;
        transfer(&env, &token_b, &owner, &address, b)?;
        save(&env, &pool, &owner, next);
        env.events().publish(
            (symbol_short!("deposit"), owner),
            (a, b, minted, pool.a, pool.b),
        );
        Ok((a, b, minted))
    }

    pub fn withdraw(
        env: Env,
        owner: Address,
        burn: i128,
        min_a: i128,
        min_b: i128,
        deadline: u64,
    ) -> Result<(i128, i128), Error> {
        authorize(&env, &owner, deadline)?;
        math::amount(burn)?;
        math::amount(min_a)?;
        math::amount(min_b)?;
        let mut pool = state(&env);
        let owned = shares(&env, &owner);
        if burn > owned || burn > pool.shares {
            return Err(Error::Balance);
        }
        let a = pool.a * burn / pool.shares;
        let b = pool.b * burn / pool.shares;
        if a < min_a || b < min_b {
            return Err(Error::Limit);
        }
        pool.a -= a;
        pool.b -= b;
        pool.shares -= burn;
        let (token_a, token_b) = tokens(&env);
        let address = env.current_contract_address();
        transfer(&env, &token_a, &address, &owner, a)?;
        transfer(&env, &token_b, &address, &owner, b)?;
        save(&env, &pool, &owner, owned - burn);
        env.events().publish(
            (symbol_short!("withdraw"), owner),
            (a, b, burn, pool.a, pool.b),
        );
        Ok((a, b))
    }

    pub fn router_get_amounts_out(
        env: Env,
        input: i128,
        path: Vec<Address>,
    ) -> Result<Vec<i128>, Error> {
        let (_, _, forward) = pair(&env, &path)?;
        let (reserve_in, reserve_out) = reserves(&state(&env), forward);
        Ok(vec![
            &env,
            input,
            math::output(input, reserve_in, reserve_out)?,
        ])
    }

    pub fn router_get_amounts_in(
        env: Env,
        output: i128,
        path: Vec<Address>,
    ) -> Result<Vec<i128>, Error> {
        let (_, _, forward) = pair(&env, &path)?;
        let (reserve_in, reserve_out) = reserves(&state(&env), forward);
        Ok(vec![
            &env,
            math::input(output, reserve_in, reserve_out)?,
            output,
        ])
    }

    pub fn swap_exact_tokens_for_tokens(
        env: Env,
        input: i128,
        min_output: i128,
        path: Vec<Address>,
        owner: Address,
        deadline: u64,
    ) -> Result<Vec<i128>, Error> {
        math::amount(min_output)?;
        trade(env, path, owner, deadline, |reserve_in, reserve_out| {
            let output = math::output(input, reserve_in, reserve_out)?;
            if output < min_output {
                return Err(Error::Limit);
            }
            Ok((input, output))
        })
    }

    pub fn swap_tokens_for_exact_tokens(
        env: Env,
        output: i128,
        max_input: i128,
        path: Vec<Address>,
        owner: Address,
        deadline: u64,
    ) -> Result<Vec<i128>, Error> {
        math::amount(max_input)?;
        trade(env, path, owner, deadline, |reserve_in, reserve_out| {
            let input = math::input(output, reserve_in, reserve_out)?;
            if input > max_input {
                return Err(Error::Limit);
            }
            Ok((input, output))
        })
    }
}

fn tokens(env: &Env) -> (Address, Address) {
    env.storage().instance().get(&Key::Tokens).unwrap()
}

fn state(env: &Env) -> Pool {
    env.storage().instance().get(&Key::Pool).unwrap()
}

fn shares(env: &Env, owner: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&Key::Shares(owner.clone()))
        .unwrap_or(0)
}

fn save(env: &Env, pool: &Pool, owner: &Address, balance: i128) {
    env.storage().instance().set(&Key::Pool, pool);
    let key = Key::Shares(owner.clone());
    let ledger = env.storage().persistent();
    if balance == 0 {
        ledger.remove(&key);
    } else {
        ledger.set(&key, &balance);
        ledger.extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    }
}

fn authorize(env: &Env, owner: &Address, deadline: u64) -> Result<(), Error> {
    if env.ledger().timestamp() >= deadline {
        return Err(Error::Deadline);
    }
    if owner == &env.current_contract_address() {
        return Err(Error::Balance);
    }
    owner.require_auth();
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    Ok(())
}

fn direction(env: &Env, input: &Address, output: &Address) -> Result<bool, Error> {
    let (a, b) = tokens(env);
    if input == &a && output == &b {
        Ok(true)
    } else if input == &b && output == &a {
        Ok(false)
    } else {
        Err(Error::Pair)
    }
}

fn pair(env: &Env, path: &Vec<Address>) -> Result<(Address, Address, bool), Error> {
    if path.len() != 2 {
        return Err(Error::Pair);
    }
    let input = path.get_unchecked(0);
    let output = path.get_unchecked(1);
    let forward = direction(env, &input, &output)?;
    Ok((input, output, forward))
}

fn reserves(pool: &Pool, forward: bool) -> (i128, i128) {
    if forward {
        (pool.a, pool.b)
    } else {
        (pool.b, pool.a)
    }
}

fn transfer(
    env: &Env,
    asset: &Address,
    from: &Address,
    to: &Address,
    value: i128,
) -> Result<(), Error> {
    let client = token::Client::new(env, asset);
    let before_from = client.balance(from);
    let before_to = client.balance(to);
    client.transfer(from, to, &value);
    if before_from.checked_sub(client.balance(from)) != Some(value)
        || client.balance(to).checked_sub(before_to) != Some(value)
    {
        return Err(Error::Balance);
    }
    Ok(())
}

fn trade(
    env: Env,
    path: Vec<Address>,
    owner: Address,
    deadline: u64,
    calculate: impl FnOnce(i128, i128) -> Result<(i128, i128), Error>,
) -> Result<Vec<i128>, Error> {
    authorize(&env, &owner, deadline)?;
    let (token_in, token_out, forward) = pair(&env, &path)?;
    let mut pool = state(&env);
    let (reserve_in, reserve_out) = reserves(&pool, forward);
    let (input, output) = calculate(reserve_in, reserve_out)?;
    if forward {
        pool.a += input;
        pool.b -= output;
    } else {
        pool.b += input;
        pool.a -= output;
    }
    let address = env.current_contract_address();
    transfer(&env, &token_in, &owner, &address, input)?;
    transfer(&env, &token_out, &address, &owner, output)?;
    env.storage().instance().set(&Key::Pool, &pool);
    env.events().publish(
        (symbol_short!("swap"), owner),
        (token_in, input, output, pool.a, pool.b),
    );
    Ok(vec![&env, input, output])
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Events as _},
        IntoVal, Val,
    };

    /// Events published by the pool itself during the last call, without the token transfers.
    fn pool_events(env: &Env, pool: &Address) -> Vec<(Address, Vec<Val>, Val)> {
        let mut own = Vec::new(env);
        for event in env.events().all() {
            if &event.0 == pool {
                own.push_back(event);
            }
        }
        own
    }

    #[test]
    fn deposits_swaps_and_withdrawals_publish_one_event_each_and_failures_none() {
        let env = Env::default();
        env.mock_all_auths();
        let issuer = Address::generate(&env);
        let lp = Address::generate(&env);
        let a = env
            .register_stellar_asset_contract_v2(issuer.clone())
            .address();
        let b = env.register_stellar_asset_contract_v2(issuer).address();
        let pool = env.register(Amm, (&a, &b));
        let amm = AmmClient::new(&env, &pool);
        for asset in [&a, &b] {
            token::StellarAssetClient::new(&env, asset).mint(&lp, &100_000);
        }
        let expect = |name, data: Val| {
            vec![
                &env,
                (pool.clone(), (name, lp.clone()).into_val(&env), data),
            ]
        };

        amm.deposit(&lp, &10_000, &20_000, &1, &100);
        assert_eq!(
            pool_events(&env, &pool),
            expect(
                symbol_short!("deposit"),
                (
                    10_000_i128,
                    20_000_i128,
                    10_000_i128,
                    10_000_i128,
                    20_000_i128
                )
                    .into_val(&env)
            )
        );

        let path = vec![&env, a.clone(), b.clone()];
        assert!(amm
            .try_swap_exact_tokens_for_tokens(&1_000, &20_000, &path, &lp, &100)
            .is_err());
        assert!(pool_events(&env, &pool).is_empty());

        let output = amm
            .swap_exact_tokens_for_tokens(&1_000, &1, &path, &lp, &100)
            .last()
            .unwrap();
        let swapped = pool_events(&env, &pool);
        let (reserve_a, reserve_b) = (11_000_i128, 20_000 - output);
        assert_eq!(
            swapped,
            expect(
                symbol_short!("swap"),
                (a.clone(), 1_000_i128, output, reserve_a, reserve_b).into_val(&env)
            )
        );

        let (out_a, out_b) = amm.withdraw(&lp, &10_000, &1, &1, &100);
        assert_eq!(
            pool_events(&env, &pool),
            expect(
                symbol_short!("withdraw"),
                (out_a, out_b, 10_000_i128, 0_i128, 0_i128).into_val(&env)
            )
        );
    }

    #[test]
    fn reverse_exact_output_uses_the_smallest_input_and_rejects_stale_limits() {
        let env = Env::default();
        env.mock_all_auths();
        let issuer = Address::generate(&env);
        let lp = Address::generate(&env);
        let trader = Address::generate(&env);
        let a = env
            .register_stellar_asset_contract_v2(issuer.clone())
            .address();
        let b = env.register_stellar_asset_contract_v2(issuer).address();
        let pool = env.register(Amm, (&a, &b));
        let amm = AmmClient::new(&env, &pool);
        for (asset, owner, amount) in [(&a, &lp, 10_000), (&b, &lp, 20_000), (&b, &trader, 3_000)] {
            token::StellarAssetClient::new(&env, asset).mint(owner, &amount);
        }
        amm.deposit(&lp, &10_000, &20_000, &1, &100);
        let path = vec![&env, b.clone(), a.clone()];
        let trader_a = token::Client::new(&env, &a);
        let trader_b = token::Client::new(&env, &b);

        let desired = 1_000;
        let required = 2_230;
        assert_eq!(
            amm.router_get_amounts_in(&desired, &path),
            vec![&env, required, desired]
        );
        assert_eq!(
            amm.router_get_amounts_out(&(required - 1), &path).last(),
            Some(999)
        );
        assert_eq!(
            amm.try_swap_tokens_for_exact_tokens(&desired, &(required - 1), &path, &trader, &100),
            Err(Ok(Error::Limit))
        );
        let expired = env.ledger().timestamp();
        assert_eq!(
            amm.try_swap_tokens_for_exact_tokens(&desired, &required, &path, &trader, &expired),
            Err(Ok(Error::Deadline))
        );
        assert_eq!(amm.get_reserves(), (10_000, 20_000));
        assert_eq!(
            (trader_a.balance(&trader), trader_b.balance(&trader)),
            (0, 3_000)
        );

        assert_eq!(
            amm.swap_tokens_for_exact_tokens(&desired, &required, &path, &trader, &100),
            vec![&env, required, desired]
        );
        assert_eq!(amm.get_reserves(), (9_000, 22_230));
        assert_eq!(
            (trader_a.balance(&trader), trader_b.balance(&trader)),
            (1_000, 770)
        );
    }

    #[test]
    fn funding_swapping_and_redeeming_preserve_balances_and_authorization() {
        let env = Env::default();
        let issuer = Address::generate(&env);
        let lp = Address::generate(&env);
        let trader = Address::generate(&env);
        let a = env
            .register_stellar_asset_contract_v2(issuer.clone())
            .address();
        let b = env.register_stellar_asset_contract_v2(issuer).address();
        let pool = env.register(Amm, (&a, &b));
        let amm = AmmClient::new(&env, &pool);
        assert!(amm
            .try_deposit(&lp, &1_000_000, &2_000_000, &1, &100)
            .is_err());
        env.mock_all_auths();
        for (token, wallet, balance) in [
            (&a, &lp, 2_000_000),
            (&b, &lp, 3_000_000),
            (&a, &trader, 20_000),
        ] {
            token::StellarAssetClient::new(&env, token).mint(wallet, &balance);
        }
        assert_eq!(
            amm.deposit(&lp, &1_000_000, &2_000_000, &1, &100),
            (1_000_000, 2_000_000, 1_000_000)
        );
        assert_eq!(
            amm.deposit(&lp, &500_000, &100_000, &1, &100),
            (50_000, 100_000, 50_000)
        );
        let path = vec![&env, a.clone(), b.clone()];
        let (a_before, b_before) = amm.get_reserves();
        let quote = amm.router_get_amounts_out(&10_000, &path).last().unwrap();
        assert_eq!(
            amm.try_swap_exact_tokens_for_tokens(&10_000, &(quote + 1), &path, &trader, &100),
            Err(Ok(Error::Limit))
        );
        assert_eq!(amm.get_reserves(), (a_before, b_before));
        assert_eq!(
            amm.swap_exact_tokens_for_tokens(&10_000, &quote, &path, &trader, &100)
                .last(),
            Some(quote)
        );
        assert_eq!(token::Client::new(&env, &b).balance(&trader), quote);
        let (a_after, b_after) = amm.get_reserves();
        assert!(a_after * b_after >= a_before * b_before);

        let target = 2_000;
        let required = amm.router_get_amounts_in(&target, &path).first().unwrap();
        assert_eq!(
            amm.swap_tokens_for_exact_tokens(&target, &required, &path, &trader, &100)
                .first(),
            Some(required)
        );
        assert_eq!(
            token::Client::new(&env, &b).balance(&trader),
            quote + target
        );
        let ending = amm.get_reserves();
        assert_eq!(amm.withdraw(&lp, &1_050_000, &1, &1, &100), ending);
        assert_eq!(amm.get_reserves(), (0, 0));
        assert_eq!(amm.share_balance(&lp), 0);
    }
}
