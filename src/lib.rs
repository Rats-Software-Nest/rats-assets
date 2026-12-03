//! Recursos oficiais pequenos, incorporáveis ao binário.

/// Família tipográfica oficial. Instale a fonte separadamente.
pub const FONT_FAMILY: &str = "Monaspice Xe Nerd Font Mono";

/// Cores da identidade, na ordem Charcoal, Cream, Olive, Mustard, Rust.
pub const BRAND_COLORS: [&str; 5] = ["#28211C", "#EBDBB2", "#98971A", "#D79921", "#CC4D22"];

/// Representação textual da marca.
pub const WORDMARK: &str = "rats";

/// Representação em TrueColor com restauração do estilo anterior ao próximo desenho.
pub const ANSI_WORDMARK: &str = "\x1b[38;2;235;219;178mrats\x1b[39m";

#[cfg(test)]
mod tests {
    #[test]
    fn retains_the_official_spelling() {
        assert_eq!(super::WORDMARK, "rats");
        assert!(super::ANSI_WORDMARK.ends_with("\x1b[39m"));
    }
}
