/// Detecta de forma simple si el texto está en Español ("es") o en Inglés ("en").
pub fn detect_language_code(text: &str) -> &'static str {
    let lower = text.to_lowercase();

    // Caracteres y acentos exclusivos del español
    if lower.contains('ñ')
        || lower.contains('á')
        || lower.contains('é')
        || lower.contains('í')
        || lower.contains('ó')
        || lower.contains('ú')
        || lower.contains('¿')
        || lower.contains('¡')
    {
        return "es";
    }

    // Palabras comunes en español
    let es_keywords = [
        " el ", " la ", " los ", " las ", " un ", " una ", " que ", " por ", " para ",
        " con ", " no ", " si ", " es ", " son ", " esta ", " este ", " hola ", " como ",
        " tengo ", " quiero ", " gracias ", " por favor ", " bueno ", " bien "
    ];

    let mut es_score = 0;
    for kw in es_keywords {
        if lower.contains(kw) {
            es_score += 1;
        }
    }

    // Palabras comunes en inglés
    let en_keywords = [
        " the ", " and ", " is ", " in ", " to ", " of ", " that ", " it ", " with ",
        " for ", " on ", " not ", " clear ", " what ", " how ", " hello ", " hi ", " i ",
        " have ", " want ", " thanks ", " please ", " good ", " fine "
    ];

    let mut en_score = 0;
    for kw in en_keywords {
        if lower.contains(kw) {
            en_score += 1;
        }
    }

    if es_score > en_score {
        "es"
    } else {
        "en"
    }
}
