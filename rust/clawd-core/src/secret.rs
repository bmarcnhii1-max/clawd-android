//! Хэши кодов тамагочи (бывший Secret.kt). Значения не менять: на них завязан
//! сохранённый прогресс пользователей.

pub const LIFE2_HASH: &str = "022fe68eb7c900244c3188dc1af2bd716335ed2239eee30f64a0a43787ccab79";
pub const LIFE3_HASH: &str = "b248cfc4551e0b985db49b60d74dff66aba6f5efb1da79d073336d2c2a036639";
pub const LIFE4_HASH: &str = "3b1c9b4d8e9c017bbaa168ca43a437e30c8b94f69f475193f830034c56acfb07";

/// Хэш для следующей жизни: 2 -> LIFE2, 3 -> LIFE3, 4+ -> LIFE4.
pub fn hash_for(lives: i32) -> &'static str {
    if lives >= 4 {
        LIFE4_HASH
    } else if lives == 3 {
        LIFE3_HASH
    } else {
        LIFE2_HASH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_for_matches_kotlin_constants() {
        assert_eq!(hash_for(2), "022fe68eb7c900244c3188dc1af2bd716335ed2239eee30f64a0a43787ccab79");
        assert_eq!(hash_for(3), "b248cfc4551e0b985db49b60d74dff66aba6f5efb1da79d073336d2c2a036639");
        assert_eq!(hash_for(4), "3b1c9b4d8e9c017bbaa168ca43a437e30c8b94f69f475193f830034c56acfb07");
        assert_eq!(hash_for(9), LIFE4_HASH);
        assert_eq!(hash_for(0), LIFE2_HASH);
        assert_eq!(hash_for(-1), LIFE2_HASH);
    }
}