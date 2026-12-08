use hex_literal::hex;
use soroban_sdk::{Bytes, BytesN, Env};

#[test]
fn soroban_host_accepts_reference_signatures() {
    let env = Env::default();

    // RFC 8032 section 7.1, test 1.
    let ed_key = BytesN::from_array(
        &env,
        &hex!("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"),
    );
    let ed_sig = BytesN::from_array(&env, &hex!("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"));
    env.crypto()
        .ed25519_verify(&ed_key, &Bytes::new(&env), &ed_sig);

    // Public secp256k1 and P-256 fixtures from the pinned Stellar host test suite.
    let k_digest = BytesN::from_array(
        &env,
        &hex!("ce0677bb30baa8cf067c88db9811f4333d131bf8bcf12fe7065d211dce971008"),
    );
    let k_sig = BytesN::from_array(&env, &hex!("90f27b8b488db00b00606796d2987f6a5f59ae62ea05effe84fef5b8b0e549984a691139ad57a3f0b906637673aa2f63d1f55cb1a69199d4009eea23ceaddc93"));
    assert_eq!(
        env.crypto_hazmat().secp256k1_recover(&k_digest, &k_sig, 1).to_array(),
        hex!("04e32df42865e97135acfb65f3bae71bdc86f4d49150ad6a440b6f15878109880a0a2b2667f7e725ceea70c673093bf67663e0312623c8e091b13cf2c0f11ef652")
    );

    let p_key = BytesN::from_array(&env, &hex!("04e424dc61d4bb3cb7ef4344a7f8957a0c5134e16f7a67c074f82e6e12f49abf3c970eed7aa2bc48651545949de1dddaf0127e5965ac85d1243d6f60e7dfaee927"));
    let p_digest = BytesN::from_array(
        &env,
        &hex!("d1b8ef21eb4182ee270638061063a3f3c16c114e33937f69fb232cc833965a94"),
    );
    let p_sig = BytesN::from_array(&env, &hex!("bf96b99aa49c705c910be33142017c642ff540c76349b9dab72f981fd9347f4f17c55095819089c2e03b9cd415abdf12444e323075d98f31920b9e0f57ec871c"));
    env.crypto_hazmat()
        .secp256r1_verify(&p_key, &p_digest, &p_sig);
}
