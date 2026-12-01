<!DOCTYPE html>
<html lang="pl">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Polityka prywatności – {{ config('app.name') }}</title>
    <style>
        body { font-family: system-ui, -apple-system, sans-serif; line-height: 1.6; color: #1f2937; background: #fff; margin: 0; }
        main { max-width: 760px; margin: 0 auto; padding: 32px 16px 64px; }
        h1 { font-size: 1.75rem; margin-bottom: .25rem; }
        h2 { font-size: 1.15rem; margin-top: 2rem; }
        .muted { color: #6b7280; font-size: .9rem; }
        a { color: #2563eb; }
        @media (prefers-color-scheme: dark) {
            body { background: #111827; color: #e5e7eb; }
            .muted { color: #9ca3af; }
            a { color: #60a5fa; }
        }
    </style>
</head>
<body>
<main>
    <h1>Polityka prywatności</h1>
    <p class="muted">Ostatnia aktualizacja: 2 grudnia 2026</p>

    <h2>1. Administrator</h2>
    <p>
        Administratorem danych jest Zettawhit Marcin Konopka.
        Kontakt: <a href="mailto:scriptnewbie0@gmail.com">scriptnewbie0@gmail.com</a>.
    </p>

    <h2>2. Czym jest aplikacja</h2>
    <p>
        {{ config('app.name') }} (<a href="{{ url('/') }}">{{ parse_url(url('/'), PHP_URL_HOST) }}</a>)
        to wewnętrzny system zarządzania treścią. Korzystają z niego wyłącznie upoważnieni administratorzy,
        którzy publikują aktualności, ogłoszenia i pliki udostępniane potem publicznie przez aplikację.
    </p>

    <h2>3. Jakie dane przetwarzamy</h2>
    <ul>
        <li>Dane kont administratorów: imię lub nazwa, adres e-mail i hasło (przechowywane wyłącznie w postaci zaszyfrowanego skrótu).</li>
        <li>Treści i pliki wgrywane przez administratorów, np. ogłoszenia w formacie PDF.</li>
        <li>Techniczne logi serwera, np. adres IP i czas żądania. Służą do zapewnienia bezpieczeństwa i działania usługi.</li>
    </ul>

    <h2>4. Korzystanie z Google Drive</h2>
    <p>
        Aplikacja przechowuje archiwum poprzednich ogłoszeń (pliki PDF) na koncie Google Drive administratora.
        Korzysta przy tym wyłącznie z uprawnienia <code>drive.file</code>, które daje dostęp tylko do plików
        utworzonych przez tę aplikację. Aplikacja nie ma wglądu w żadne inne pliki ani dane na koncie Google.
        Bieżące pliki i ogłoszenia są przechowywane na serwerze aplikacji, nie na Google Drive.
    </p>
    <p>
        Dane uzyskane z interfejsów API Google służą wyłącznie do zapisywania plików w archiwum
        ogłoszeń oraz sprawdzania, czy dany plik już się w nim znajduje. Nie są sprzedawane, nie są udostępniane osobom trzecim
        i nie są wykorzystywane do celów reklamowych. Korzystanie z informacji otrzymanych z interfejsów API Google
        jest zgodne z <a href="https://developers.google.com/terms/api-services-user-data-policy">Google API Services User Data Policy</a>,
        w tym z wymaganiami dotyczącymi ograniczonego użytkowania (Limited Use).
    </p>

    <h2>5. Udostępnianie danych</h2>
    <p>
        Nie przekazujemy danych osobom trzecim. Wyjątkiem są dostawcy infrastruktury (hosting, Google Drive),
        którzy przetwarzają je wyłącznie w celu świadczenia usługi, oraz sytuacje, w których wymaga tego prawo.
    </p>

    <h2>6. Okres przechowywania</h2>
    <p>
        Dane kont przechowujemy do czasu ich usunięcia. Pliki na serwerze przechowujemy do czasu usunięcia przez administratora.
        Aplikacja nie usuwa plików z archiwum na Google Drive. Pozostają tam, dopóki właściciel konta nie usunie ich samodzielnie.
        Logi techniczne są usuwane okresowo.
    </p>

    <h2>7. Twoje prawa</h2>
    <p>
        Zgodnie z RODO masz prawo dostępu do swoich danych, ich sprostowania, usunięcia, ograniczenia przetwarzania,
        przenoszenia oraz wniesienia sprzeciwu. Możesz też złożyć skargę do Prezesa Urzędu Ochrony Danych Osobowych.
        W tych sprawach napisz na adres podany w punkcie 1.
    </p>
    <p>
        Dostęp aplikacji do konta Google możesz w każdej chwili cofnąć na stronie
        <a href="https://myaccount.google.com/permissions">myaccount.google.com/permissions</a>.
    </p>
</main>
</body>
</html>
