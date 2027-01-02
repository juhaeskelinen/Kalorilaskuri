<div align="center">
  <img src="public/icon.svg" alt="Kalorilaskurin laskinkuvake" width="96">
  <h1>Kalorilaskuri</h1>
  <p>Fineli + OpenFoodFacts -pohjainen ravintopäiväkirja.</p>
  <p><a href="https://juhaeskelinen.github.io/Kalorilaskuri/">Avaa sovellus</a></p>
</div>

## Ominaisuudet

- Päiväkirja aterioille ja ravintoarvoille
- Ruoka-aineiden haku sovellukseen sisältyvästä Fineli-aineistosta
- Viivakoodihaku OpenFoodFactsista
- Viivakoodin luku kameralla tai kuvatiedostosta
- Omien ruoka-aineiden luonti ja muokkaus
- Päiväkirjan ja omien ruoka-aineiden JSON-tuonti ja -vienti

## Tietojen tallennus ja varmuuskopiot

Päiväkirja ja omat ruoka-aineet tallentuvat selaimen paikallistallennukseen.
Tietoja ei synkronoida automaattisesti laitteiden välillä.

Varmuuskopiot löytyvät sovelluksen Asetukset-välilehdeltä. Selain lataa
JSON-tiedostot latauskansioon. OneDrivea varten voit asettaa latauskansioksi
OneDrive-kansion tai siirtää tiedostot sinne.

Ruoka-aineiden tuonti yhdistää tiedot tunnisteen perusteella. Päiväkirjan tuonti
lisää uudet rivit ja ohittaa jo olemassa olevat rivit.

Viivakoodihaku käyttää OpenFoodFactsin verkkopalvelua. Kameraskannaus vaatii
HTTPS-yhteyden ja selaimen kamerakäyttöluvan.

## Teknologiat

- Rust
- Dioxus
- WebAssembly
- JavaScript viivakoodin lukemiseen

## Kehitys

Tarvitset vakaan Rust-työkaluketjun ja WebAssembly-kohteen:

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --locked --version 0.7.12
```

Käynnistä kehityspalvelin:

```sh
dx serve --platform web
```

Tarkista muutokset:

```sh
cargo fmt --check
cargo test
cargo check --target wasm32-unknown-unknown
```

## Julkaisu

GitHub Actions rakentaa ja julkaisee sovelluksen GitHub Pagesiin, kun `main`-haaraan
pusketaan muutoksia. Julkaisun build-komento:

```sh
dx build --release --web --base-path Kalorilaskuri
```
