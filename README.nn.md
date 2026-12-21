# WineVerk

Start Windows-program med Wine eller Proton på Linux. Du kan lagra programfila, prefikset, køyremiljøet, startargumenta og GameMode-valet i éin profil.

[Last ned RPM-pakkar](README.md#download-rpms) · [Bygg frå kjeldekode](README.md#build-from-source) · [English](README.md)

![Programstart i WineVerk](docs/launcher.png)

## Kom i gang

1. Vel **Køyremiljø** og **System-Wine**.
2. Opna **Prefiks** og vel **Nytt prefiks**. Eit prefiks er ei mappe med Windows-filer og innstillingar. Bruk gjerne eit eige prefiks for kvart spel.
3. Gå til **Programstart** og vel ei programfil du stolar på. Trykk **Lagra som** for å ta vare på oppsettet, og deretter **Start**.
4. Neste gong kan du opna oppsettet frå **Profilar**.

Vil du bruka Proton, treng du `umu-run`. Vel Proton under **Køyremiljø** og skriv inn ein ny sti til eit eige prefiks. Proton kan endra eit eksisterande prefiks.

## Ta vare på prefiksa

Lagra arbeidet før du vel **Stopp Wine**. Knappen stoppar alle Wine-program som deler det valde prefikset. Avslutt Proton-program frå sjølve programmet.

Under **Prefiks** kan du ta ein tryggleikskopi når programma er avslutta. Gjenoppretting lagar ein ny kopi i ei eiga mappe. Bruk berre arkiv du stolar på.

![Verktøy for Wine](docs/utilities.png)

Under **Innstillingar** kan du velja språk og fargetema. Med **System** får du nynorsk når systemspråket er norsk og engelsk elles.

WineVerk er ein del av [Linux Desktop Tools](https://linuxdesktoptools.rf.gd/) og er gjeve ut under [GPL-3.0-or-later](LICENSE).
