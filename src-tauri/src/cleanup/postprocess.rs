use once_cell::sync::Lazy;
use regex::Regex;

static FILLER_WORDS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(um+|uh+|uhm+|hmm+|hm+|er+|ah+)\b[,]?\s*").unwrap()
});

static FILLER_PHRASES: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(you know|i mean)\b[,]?\s*").unwrap()
});

static COMMA_LIKE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)(^|[,.]\s*)like,\s*").unwrap());

static WHITESPACE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[ \t]+").unwrap());
static SPACE_BEFORE_PUNCT: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+([.,!?])").unwrap());
static REPEATED_PUNCT: Lazy<Regex> = Lazy::new(|| Regex::new(r"([.,!?]){2,}").unwrap());
static SENTENCE_BOUNDARY: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"([.!?]\s+)([a-z])").unwrap());
static BLANK_AUDIO: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)\[blank_audio\]|\[BLANK_AUDIO\]").unwrap());
static STANDALONE_I: Lazy<Regex> = Lazy::new(|| Regex::new(r"\bi\b").unwrap());

pub fn cleanup(raw: &str) -> String {
    let text = remove_artifacts(raw);
    let text = remove_filler_words(&text);
    let text = fix_repeated_words(&text);
    let text = normalize_whitespace(&text);
    let text = capitalize_sentences(&text);
    let text = fix_punctuation(&text);
    text.trim().to_string()
}

fn remove_artifacts(text: &str) -> String {
    BLANK_AUDIO.replace_all(text, "").to_string()
}

fn remove_filler_words(text: &str) -> String {
    let text = FILLER_WORDS.replace_all(text, "");
    let text = FILLER_PHRASES.replace_all(&text, "");
    let text = COMMA_LIKE.replace_all(&text, "$1");
    text.to_string()
}

fn fix_repeated_words(text: &str) -> String {
    let mut result: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        let normalized = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        let is_repeat = result
            .last()
            .map(|prev: &&str| {
                prev.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase() == normalized
            })
            .unwrap_or(false);
        if !is_repeat || normalized.is_empty() {
            result.push(word);
        }
    }
    result.join(" ")
}

fn normalize_whitespace(text: &str) -> String {
    let text = WHITESPACE.replace_all(text, " ");
    let text = SPACE_BEFORE_PUNCT.replace_all(&text, "$1");
    text.trim().to_string()
}

fn capitalize_sentences(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }

    let mut chars: Vec<char> = text.chars().collect();
    if let Some(first) = chars.first_mut() {
        *first = first.to_uppercase().next().unwrap_or(*first);
    }

    let capitalized: String = chars.into_iter().collect();
    let capitalized = SENTENCE_BOUNDARY.replace_all(&capitalized, |caps: &regex::Captures| {
        format!("{}{}", &caps[1], caps[2].to_uppercase())
    });

    STANDALONE_I
        .replace_all(&capitalized, "I")
        .to_string()
}

fn fix_punctuation(text: &str) -> String {
    let text = REPEATED_PUNCT.replace_all(text, "$1");
    let trimmed = text.trim();

    if trimmed.is_empty() {
        return String::new();
    }

    if trimmed.ends_with(['.', '!', '?']) {
        trimmed.to_string()
    } else {
        format!("{trimmed}.")
    }
}
