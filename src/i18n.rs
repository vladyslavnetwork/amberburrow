//! Interface texts: Ukrainian, English, Polish, German, French, Spanish.
pub const NAMES: [&str; 6] = ["Українська", "English", "Polski", "Deutsch", "Français", "Español"];
pub const CODES: [&str; 6] = ["uk", "en", "pl", "de", "fr", "es"];

macro_rules! texts { ($($k:ident: $($s:literal),+;)*) => { $(pub const $k: [&str; 6] = [$($s),+];)* } }
texts! {
    PLAY: "Грати", "Play", "Graj", "Spielen", "Jouer", "Jugar";
    DAILY: "Спуск дня", "Daily dive", "Zejście dnia", "Abstieg des Tages", "Descente du jour", "Descenso del día";
    HOWTO: "Як грати", "How to play", "Jak grać", "Anleitung", "Comment jouer", "Cómo jugar";
    SETTINGS: "Налаштування", "Settings", "Ustawienia", "Einstellungen", "Réglages", "Ajustes";
    QUIT: "Вийти", "Quit", "Wyjdź", "Beenden", "Quitter", "Salir";
    DEPTH: "Глибина", "Depth", "Głębokość", "Tiefe", "Profondeur", "Profundidad";
    BEST: "Рекорд", "Best", "Rekord", "Rekord", "Record", "Récord";
    LAMP: "Лампа", "Lamp", "Lampa", "Lampe", "Lampe", "Lámpara";
    PAUSE: "Пауза", "Paused", "Pauza", "Pause", "Pause", "Pausa";
    RESUME: "Далі", "Resume", "Wznów", "Weiter", "Reprendre", "Continuar";
    TOMENU: "У меню", "Main menu", "Menu główne", "Hauptmenü", "Menu principal", "Menú principal";
    AGAIN: "Ще раз", "Play again", "Jeszcze raz", "Nochmal", "Rejouer", "Otra vez";
    OVER: "Кінець спуску", "Dive over", "Koniec zejścia", "Abstieg beendet", "Fin de la descente", "Fin del descenso";
    NEWBEST: "Новий рекорд!", "New best!", "Nowy rekord!", "Neuer Rekord!", "Nouveau record !", "¡Nuevo récord!";
    CLEAR: "Бурштин зібрано", "Amber collected", "Bursztyn zebrany", "Bernstein geborgen", "Ambre récolté", "Ámbar recogido";
    TOLIFT: "Повертайся до ліфта!", "Back to the lift!", "Wracaj do windy!", "Zurück zum Aufzug!", "Retour à l’ascenseur !", "¡Vuelve al ascensor!";
    LANG: "Мова", "Language", "Język", "Sprache", "Langue", "Idioma";
    MUSIC: "Музика", "Music", "Muzyka", "Musik", "Musique", "Música";
    SOUND: "Звуки", "Sound", "Dźwięki", "Geräusche", "Sons", "Sonidos";
    FULLSCR: "Повний екран", "Fullscreen", "Pełny ekran", "Vollbild", "Plein écran", "Pantalla completa";
    SHAKE: "Трясіння екрана", "Screen shake", "Wstrząsy ekranu", "Bildwackeln", "Secousses", "Temblor";
    ON: "Так", "On", "Tak", "An", "Oui", "Sí";
    OFF: "Ні", "Off", "Nie", "Aus", "Non", "No";
    BACK: "Назад", "Back", "Wstecz", "Zurück", "Retour", "Volver";
    H1: "Стрілки або WASD: рий у будь-який бік. Збери весь бурштин і повернися до ліфта.",
        "Arrows or WASD: dig any way. Collect all the amber and return to the lift.",
        "Strzałki lub WASD: kop w dowolną stronę. Zbierz cały bursztyn i wróć do windy.",
        "Pfeile oder WASD: grabe in jede Richtung. Sammle allen Bernstein und kehre zum Aufzug zurück.",
        "Flèches ou WASD : creuse partout. Récolte tout l’ambre et reviens à l’ascenseur.",
        "Flechas o WASD: excava hacia donde quieras. Recoge todo el ámbar y vuelve al ascensor.";
    H2: "Пробіл: спалах лампи. Він обертає ворогів на скло, а скло можна розбити.",
        "Space: lamp flash. It turns creatures to glass, and glass can be smashed.",
        "Spacja: błysk lampy. Zamienia stwory w szkło, a szkło można rozbić.",
        "Leertaste: Lampenblitz. Er macht Wesen zu Glas, und Glas zerbricht.",
        "Espace : éclair de lampe. Il change les créatures en verre, et le verre se brise.",
        "Espacio: destello. Convierte a las criaturas en cristal, y el cristal se rompe.";
    H3: "Валун падає, якщо під ним порожньо. Його можна штовхати вбік.",
        "A boulder falls when the cell below is empty. You can push it sideways.",
        "Głaz spada, gdy pod nim jest pusto. Można go pchać na boki.",
        "Ein Felsen fällt, wenn unter ihm nichts ist. Du kannst ihn seitlich schieben.",
        "Un rocher tombe s’il n’y a rien dessous. On peut le pousser de côté.",
        "Una roca cae si debajo no hay nada. Puedes empujarla de lado.";
    H4: "Прорий вихід з озера: вода потече тунелями й погасить вогняних істот.",
        "Breach a lake: the water runs down the tunnels and puts out fire creatures.",
        "Przebij się do jeziora: woda popłynie tunelami i zgasi ogniste stwory.",
        "Öffne einen See: Das Wasser fließt durch die Gänge und löscht Feuerwesen.",
        "Perce un lac : l’eau coule dans les galeries et éteint les créatures de feu.",
        "Abre un lago: el agua corre por los túneles y apaga a las criaturas de fuego.";
    H5: "Іскра ходить тунелями. Жук-вуглик риє сам. Пара не боїться води.",
        "Sparks walk the tunnels. Coal beetles dig their own. Steam does not fear water.",
        "Iskra chodzi tunelami. Żuk węglowy kopie sam. Para nie boi się wody.",
        "Funken laufen durch Gänge. Kohlekäfer graben selbst. Dampf fürchtet kein Wasser.",
        "L’étincelle suit les galeries. Le scarabée de charbon creuse. La vapeur ne craint pas l’eau.",
        "La chispa va por los túneles. El escarabajo de carbón excava. El vapor no teme al agua.";
    H6: "Збирай бурштин без пауз: множник зростає до x8. Esc: пауза, F11: повний екран.",
        "Collect amber without a break: the multiplier goes up to x8. Esc: pause, F11: fullscreen.",
        "Zbieraj bursztyn bez przerw: mnożnik rośnie do x8. Esc: pauza, F11: pełny ekran.",
        "Sammle Bernstein ohne Pause: Der Multiplikator steigt bis x8. Esc: Pause, F11: Vollbild.",
        "Récolte l’ambre sans pause : le multiplicateur monte à x8. Échap : pause, F11 : plein écran.",
        "Recoge ámbar sin parar: el multiplicador llega a x8. Esc: pausa, F11: pantalla completa.";
    P1: "Швидкі лапи", "Swift paws", "Szybkie łapy", "Flinke Pfoten", "Pattes rapides", "Patas veloces";
    P2: "Щит", "Shield", "Tarcza", "Schild", "Bouclier", "Escudo";
    P3: "Злива", "Downpour", "Ulewa", "Platzregen", "Averse", "Aguacero";
}

/// Language of the system, English if it is not one of ours.
pub fn system() -> usize {
    let l = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_default();
    CODES.iter().position(|c| l.starts_with(c)).unwrap_or(1)
}
