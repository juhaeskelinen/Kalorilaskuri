# Kalorilaskuri

Kalorilaskuri on verkkosovellus, jonka käyttöliittymä toimii sekä tietokoneen selaimessa että puhelimessa.

Sovellus hakee elintarvikkeiden ravinto- ja kaloritietoja Finelin rajapinnasta ja tarjoaa niiden pohjalta kalorien laskentaan tarkoitetun käyttöliittymän.

## Tavoite

- Responsiivinen web-käyttöliittymä tietokoneelle ja puhelimelle
- Elintarvikkeiden haku Finelistä
- Kalori- ja ravintoarvotietojen näyttäminen käyttäjälle

## Varmuuskopiot

Päiväkirjan ja omien ruoka-aineiden JSON-varmuuskopiot voi viedä sovelluksen
Varmuuskopiot-osiossa. Selain lataa tiedostot latauskansioon; OneDriveen
tallentamista varten voi asettaa selaimen latauskansioksi OneDrive-kansion tai
siirtää ladatut tiedostot sinne. Palautus tehdään valitsemalla vastaava JSON-tiedosto.
Ruoka-aineiden tuonti yhdistää tietueet tunnisteen perusteella, ja päiväkirjan tuonti
lisää vain rivit, joita päiväkirjassa ei vielä ole.
