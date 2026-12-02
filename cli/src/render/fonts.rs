const FACES: [(&str, &str, &[u8]); 2] = [
    (
        "Figtree",
        "300 900",
        include_bytes!("../../assets/fonts/figtree-latin-wght-normal.woff2"),
    ),
    (
        "Gabarito",
        "400 900",
        include_bytes!("../../assets/fonts/gabarito-latin-wght-normal.woff2"),
    ),
];

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn faces() -> String {
    FACES
        .iter()
        .map(|(family, weight, font)| {
            format!(
                "@font-face{{font-family:\"{family}\";font-style:normal;font-weight:{weight};font-display:swap;src:url(data:font/woff2;base64,{}) format(\"woff2\")}}\n",
                base64(font)
            )
        })
        .collect()
}

fn base64(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |index: usize| u32::from(chunk.get(index).copied().unwrap_or(0));
        let triple = (at(0) << 16) | (at(1) << 8) | at(2);
        for place in 0..4 {
            if place <= chunk.len() {
                let sextet = (triple >> (18 - 6 * place)) & 63;
                text.push(char::from(ALPHABET[sextet as usize]));
            } else {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64_with_padding() {
        let cases = [
            ("", ""),
            ("M", "TQ=="),
            ("Ma", "TWE="),
            ("Man", "TWFu"),
            ("any carnal pleas", "YW55IGNhcm5hbCBwbGVhcw=="),
        ];
        for (plain, encoded) in cases {
            assert_eq!(base64(plain.as_bytes()), encoded, "{plain}");
        }
        assert_eq!(base64(&[0xfb, 0xff]), "+/8=");
    }

    #[test]
    fn embeds_both_fonts_as_woff2() {
        let css = faces();
        assert_eq!(css.matches("@font-face").count(), 2);
        assert!(css.contains("font-family:\"Gabarito\""));
        assert_eq!(css.matches("base64,d09GMg").count(), 2);
    }
}
