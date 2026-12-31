use aidoku::{
    Chapter, Result,
    alloc::{Vec, collections::BTreeSet},
    imports::{
        net::{Request, Response},
        std::sleep,
    },
    prelude::*,
};

// Keep translations, special editions and fractional chapter numbers distinct.
pub fn clean(rows: &mut Vec<Chapter>) {
    let mut keys = BTreeSet::new();
    rows.retain(|row| !row.key.trim().is_empty() && keys.insert(row.key.clone()));
    for row in rows {
        if let Some(t) = row.date_uploaded {
            row.date_uploaded = match t {
                ..=0 => None,
                100_000_000_000.. => Some(t / 1000),
                _ => Some(t),
            };
        }
    }
}

// Only replay a read. Never retry a login, rate limit or permission failure.
#[allow(dead_code)]
pub fn read(make: impl Fn() -> Result<Request>) -> Result<Response> {
    for attempt in 0..2 {
        match make()?.send() {
            Ok(response) => match response.status_code() {
                200..=299 => return Ok(response),
                408 | 500 | 502..=504 if attempt == 0 => (),
                401 | 403 => bail!("Accès refusé par le site. Vérifie la page dans la vue web."),
                429 => bail!("Trop de requêtes. Réessaie plus tard."),
                code => bail!("Le site a renvoyé une erreur HTTP {code}."),
            },
            Err(_) if attempt == 0 => (),
            Err(_) => bail!("Connexion au site impossible après deux essais."),
        }
        sleep(1);
    }
    unreachable!()
}
