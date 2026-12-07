use crate::Error;

// This bound keeps reserve products and fee-scaled intermediates within i128.
pub const CAP: i128 = 10_000_000_000_000_000_000;
const FEE_NUMERATOR: i128 = 997;
const FEE_DENOMINATOR: i128 = 1000;

pub fn amount(x: i128) -> Result<i128, Error> {
    if x > 0 && x <= CAP {
        Ok(x)
    } else {
        Err(Error::Amount)
    }
}

pub fn ceil(numerator: i128, denominator: i128) -> i128 {
    (numerator + denominator - 1) / denominator
}

pub fn output(input: i128, reserve_in: i128, reserve_out: i128) -> Result<i128, Error> {
    amount(reserve_in)?;
    amount(reserve_out)?;
    amount(input)?;
    amount(reserve_in + input)?;
    let net = input * FEE_NUMERATOR / FEE_DENOMINATOR;
    amount(net * reserve_out / (reserve_in + net))
}

pub fn input(output: i128, reserve_in: i128, reserve_out: i128) -> Result<i128, Error> {
    amount(reserve_in)?;
    amount(reserve_out)?;
    amount(output)?;
    if output >= reserve_out {
        return Err(Error::Liquidity);
    }
    let net = ceil(reserve_in * output, reserve_out - output);
    // Guard before scaling. Valid swaps also need room to grow the input reserve.
    amount(net)?;
    let gross = ceil(net * FEE_DENOMINATOR, FEE_NUMERATOR);
    amount(reserve_in + gross)?;
    Ok(gross)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_is_the_first_gross_input_that_funds_the_output() {
        for reserve_in in 1..25 {
            for reserve_out in 2..25 {
                for wanted in 1..reserve_out {
                    let required = input(wanted, reserve_in, reserve_out).unwrap();
                    assert!(output(required, reserve_in, reserve_out).unwrap() >= wanted);
                    assert!(output(required - 1, reserve_in, reserve_out).unwrap_or(0) < wanted);
                }
            }
        }
    }

    #[test]
    fn rejects_reserve_exhaustion_and_over_cap() {
        assert_eq!(input(5, 5, 5), Err(Error::Liquidity));
        assert_eq!(output(1, CAP, 100), Err(Error::Amount));
        assert_eq!(output(i128::MAX, 1, 100), Err(Error::Amount));
    }
}
