use reqwest;
use std::collections::HashMap;
use std::convert::TryInto;
use std::env;
use std::sync::LazyLock;

static BASE64_ALPHABET: LazyLock<HashMap<char, u8>> = LazyLock::new(|| {
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as u8))
        .collect()
});
#[tokio::main]
async fn main() {

    let access_token=  env::var("ACCESS_TOKEN").unwrap_err();
    let res = reqwest::get(
        format!("https://hackattic.com/challenges/help_me_unpack/problem?access_token={}", access_token),
    )
    .await
    .unwrap();
    let json: serde_json::Value = res.json().await.unwrap();
    let base64 = json["bytes"].as_str().unwrap();
    let bytes = base64_decode(base64);
    let (signed_int, usigned_init, short, float, double, double2) = unpack_bytes(&bytes);

    //submit the solution /challenges/help_me_unpack/solve?access_token=
    //     Solution JSON structure:
    // int: the signed integer value
    // uint: the unsigned integer value
    // short: the decoded short value
    // float: surprisingly, the float value
    // double: the double value - shockingly
    // big_endian_double: you get the idea by now!
    let solution = serde_json::json!({
        "int": signed_int,
        "uint": usigned_init,
        "short": short,
        "float": float,
        "double": double,
        "big_endian_double": double2
    });
    println!("solution: {:?}", solution);
    let client = reqwest::Client::new();
    let res = client.post(
        format!("https://hackattic.com/challenges/help_me_unpack/solve?access_token={}", access_token),
    )
    .json(&solution)
    .send()
    .await
    .unwrap();
    let res_json: serde_json::Value = res.json().await.unwrap();
    println!("{:?}", res_json);
}

fn unpack_bytes(bytes: &[u8]) -> (i32, u32, i16, f32, f64, f64) {
    // This is just a placeholder function. You would need to implement the actual unpacking logic here.
    let mut offset = 0;
    let signed_int = i32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
    offset += 4;

    let usigned_init = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
    offset += 4;

    let short = i16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap());
    offset += 2;
    
    // Skip 2 bytes of padding for alignment
    offset += 2;

    let float = f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
    offset += 4;

    let double = f64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
    offset += 8;

    let double2 = f64::from_be_bytes(bytes[offset..offset + 8].try_into().unwrap());


    (signed_int, usigned_init, short, float, double, double2)
}
fn base64_decode(encoded: &str) -> Vec<u8> {
    let mut decoded = Vec::new();
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;

    for c in encoded.chars() {
        if c == '=' {
            break;
        }
        let val = *BASE64_ALPHABET.get(&c).expect("invalid base64 character");
        buf = (buf << 6) | val as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            decoded.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }

    decoded
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_unpack_bytes() {
        let base64 = "8fmYjioxAbr6XwAAxhW8Q7gLwyGFjmFAQGGOhSHDC7g=";
        let bytes = base64_decode(base64);
        println!("aaaaaa {:?}", bytes);
        let (signed_int, usigned_init, short, float, double, double2) = unpack_bytes(&bytes);

        println!(
            "{} {} {} {} {} {} ",
            signed_int, usigned_init, short, float, double, double2
        );
    }
}
