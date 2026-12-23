//! Traductions allemandes : texte français, puis texte allemand.

pub const TEXTS: &[(&str, &str)] = &[
    ("Accueil", "Startseite"),
    ("Espace", "Speicher"),
    ("Nettoyer", "Bereinigen"),
    ("Espace utilisé", "Speicherbelegung"),
    ("Carte", "Karte"),
    ("Fichiers en double", "Doppelte Dateien"),
    ("Déplacer un dossier", "Ordner verschieben"),
    ("Logiciels", "Programme"),
    ("Désinstaller", "Deinstallieren"),
    ("Démarrage du PC", "Autostart"),
    ("Outils", "Werkzeuge"),
    ("Santé des disques", "Laufwerkszustand"),
    ("Forcer une suppression", "Löschen erzwingen"),
    ("Options", "Optionen"),
    (
        "Retire un logiciel, puis cherche tout ce qu'il a oublié derrière lui.",
        "Entfernt ein Programm und sucht dann alles, was es zurückgelassen hat.",
    ),
    ("Logiciels installés", "Installierte Programme"),
    ("Logiciels mal désinstallés", "Unvollständig deinstalliert"),
    (
        "Recherche des fichiers inutiles…",
        "Unnötige Dateien werden gesucht…",
    ),
    (
        "Recherche des fichiers en double…",
        "Doppelte Dateien werden gesucht…",
    ),
    ("Trier", "Aussortieren"),
    (
        "Mesure de l'espace utilisé…",
        "Speicherbelegung wird gemessen…",
    ),
    ("Voir", "Anzeigen"),
    (
        "Lecture de l'état des disques…",
        "Zustand der Laufwerke wird gelesen…",
    ),
    ("Choisir", "Auswählen"),
    (
        "Recherche des logiciels mal désinstallés…",
        "Unvollständig deinstallierte Programme werden gesucht…",
    ),
    ("Voir la liste", "Liste anzeigen"),
    ("Voir ce disque", "Dieses Laufwerk anzeigen"),
    (
        "Dépendances JavaScript : se régénèrent avec npm install.",
        "JavaScript-Abhängigkeiten: werden mit npm install wiederhergestellt.",
    ),
    (
        "Probablement une compilation Rust : se nettoie avec cargo clean.",
        "Wahrscheinlich ein Rust-Build: lässt sich mit cargo clean bereinigen.",
    ),
    (
        "Souvent des installateurs oubliés.",
        "Oft vergessene Installationsdateien.",
    ),
    (
        "Composants de Windows : ne pas supprimer à la main.",
        "Windows-Komponenten: nicht von Hand löschen.",
    ),
    (
        "Cache de Windows Update : voir la page Nettoyer.",
        "Cache von Windows Update: siehe Seite „Bereinigen“.",
    ),
    (
        "Peut servir aux désinstallations : ne pas supprimer à la main.",
        "Wird eventuell zum Deinstallieren gebraucht: nicht von Hand löschen.",
    ),
    (
        "Fichiers temporaires : voir la page Nettoyer.",
        "Temporäre Dateien: siehe Seite „Bereinigen“.",
    ),
    (
        "Cache : généralement recréé automatiquement.",
        "Cache: wird in der Regel automatisch neu erstellt.",
    ),
    (
        "Probablement des jeux : à désinstaller depuis leur lanceur.",
        "Wahrscheinlich Spiele: über ihren Launcher deinstallieren.",
    ),
    (
        "Historique Git : contient vos versions, ne pas supprimer.",
        "Git-Verlauf: enthält Ihre Versionen, nicht löschen.",
    ),
    (
        "Recherche du logiciel responsable",
        "Verantwortliches Programm wird gesucht",
    ),
    ("Fermeture des logiciels", "Programme werden geschlossen"),
    (
        "Fichiers temporaires d'Internet",
        "Temporäre Internetdateien",
    ),
    ("Restes de vos logiciels", "Reste Ihrer Programme"),
    (
        "Fichiers temporaires oubliés depuis plus d'un jour.",
        "Temporäre Dateien, die seit mehr als einem Tag vergessen sind.",
    ),
    (
        "Chrome, Edge, Firefox… Vos mots de passe, favoris et historique sont conservés.",
        "Chrome, Edge, Firefox… Ihre Passwörter, Favoriten und Ihr Verlauf bleiben erhalten.",
    ),
    ("Rapports de plantage", "Absturzberichte"),
    (
        "Notes techniques écrites quand un logiciel s'est arrêté brutalement.",
        "Technische Notizen, die beim plötzlichen Absturz eines Programms entstanden sind.",
    ),
    ("Corbeille", "Papierkorb"),
    (
        "Ce que vous avez déjà jeté. Vous ne pourrez plus le récupérer.",
        "Was Sie bereits weggeworfen haben. Sie können es danach nicht mehr wiederherstellen.",
    ),
    (
        "Dossiers « Temp » de vos disques",
        "„Temp“-Ordner auf Ihren Laufwerken",
    ),
    (
        "Fichiers de plus d'un mois. Vérifiez que vous n'y rangez rien vous-même.",
        "Dateien, die älter als ein Monat sind. Prüfen Sie, ob Sie dort nicht selbst etwas ablegen.",
    ),
    ("Cache des miniatures", "Miniaturansichten-Cache"),
    (
        "Aperçus de l'Explorateur, recréés à la demande.",
        "Vorschaubilder des Explorers, werden bei Bedarf neu erstellt.",
    ),
    ("Fichiers graphiques des jeux", "Grafikdateien von Spielen"),
    (
        "Recréés tout seuls. Vos jeux peuvent être plus lents au premier lancement.",
        "Werden von selbst neu erstellt. Ihre Spiele können beim ersten Start langsamer sein.",
    ),
    ("Caches de développement", "Entwicklungs-Caches"),
    (
        "npm, pip et cargo. Les paquets seront retéléchargés au besoin.",
        "npm, pip und cargo. Pakete werden bei Bedarf erneut heruntergeladen.",
    ),
    ("Temporaires de Windows", "Temporäre Windows-Dateien"),
    (
        "Contenu de Windows\\Temp datant de plus de 24 h.",
        "Inhalt von Windows\\Temp, der älter als 24 Stunden ist.",
    ),
    (
        "Téléchargements de Windows Update",
        "Windows Update-Downloads",
    ),
    (
        "Mises à jour déjà téléchargées. À éviter pendant une mise à jour.",
        "Bereits heruntergeladene Updates. Nicht während eines Updates verwenden.",
    ),
    ("Recherche approfondie", "Gründliche Suche"),
    (
        "Le disque annonce lui-même qu'il risque de tomber en panne.",
        "Das Laufwerk meldet selbst, dass es auszufallen droht.",
    ),
    (
        "Il n'accepte plus aucune écriture, pour protéger ce qu'il contient.",
        "Es nimmt keine Schreibvorgänge mehr an, um seinen Inhalt zu schützen.",
    ),
    (
        "Sa mémoire de secours, qui remplace les zones usées, est presque épuisée.",
        "Sein Reservespeicher, der abgenutzte Bereiche ersetzt, ist fast aufgebraucht.",
    ),
    (
        "Certaines zones sont abîmées, ou n'ont pas pu être relues.",
        "Einige Bereiche sind beschädigt oder konnten nicht gelesen werden.",
    ),
    (
        "Il arrive au bout de la durée de vie prévue par son fabricant.",
        "Es erreicht das Ende der vom Hersteller vorgesehenen Lebensdauer.",
    ),
    (
        "Il est très chaud en ce moment : vérifiez que l'air circule bien.",
        "Es ist gerade sehr heiß: Prüfen Sie, ob die Luft gut zirkulieren kann.",
    ),
    ("SSD (sans pièce mobile)", "SSD (ohne bewegliche Teile)"),
    ("Carte mémoire", "Speicherkarte"),
    ("Disque virtuel", "Virtuelles Laufwerk"),
    ("Clé USB ou carte mémoire", "USB-Stick oder Speicherkarte"),
    ("Disque dur (à plateaux)", "Festplatte (mit Magnetscheiben)"),
    ("Non précisé", "Keine Angabe"),
    ("Recherche des fichiers", "Dateien werden gesucht"),
    ("Première comparaison", "Erster Vergleich"),
    ("Comparaison du contenu", "Inhalte werden verglichen"),
    (
        "Recherche des logiciels mal désinstallés",
        "Unvollständig deinstallierte Programme werden gesucht",
    ),
    (
        "Ce dossier a changé pendant la copie. Rien n'a été déplacé : réessayez.",
        "Dieser Ordner hat sich während des Kopierens geändert. Es wurde nichts verschoben: Versuchen Sie es erneut.",
    ),
    (
        "Un logiciel utilise ce dossier. Fermez-le, ainsi que les fenêtres ouvertes sur ce dossier, puis réessayez. Rien n'a été déplacé.",
        "Ein Programm verwendet diesen Ordner. Schließen Sie es sowie alle Fenster, in denen dieser Ordner geöffnet ist, und versuchen Sie es dann erneut. Es wurde nichts verschoben.",
    ),
    (
        "Un fichier n'a pas pu être copié. Rien n'a été déplacé.",
        "Eine Datei konnte nicht kopiert werden. Es wurde nichts verschoben.",
    ),
    (
        "Windows a refusé de créer le lien. Rien n'a été déplacé.",
        "Windows hat das Erstellen des Links verweigert. Es wurde nichts verschoben.",
    ),
    (
        "Ce dossier n'existe plus, ou Windows en refuse l'accès.",
        "Dieser Ordner existiert nicht mehr, oder Windows verweigert den Zugriff darauf.",
    ),
    (
        "Ce dossier est déjà un lien vers un autre endroit.",
        "Dieser Ordner ist bereits ein Link zu einem anderen Ort.",
    ),
    (
        "C'est un fichier : choisissez le dossier qui le contient.",
        "Das ist eine Datei: Wählen Sie den Ordner, der sie enthält.",
    ),
    (
        "Windows ou un logiciel installé gère ce dossier. Pour un jeu, utilisez plutôt le déplacement prévu dans Steam, Epic Games ou l'appli Xbox.",
        "Windows oder ein installiertes Programm verwaltet diesen Ordner. Verwenden Sie bei einem Spiel lieber die Verschiebefunktion von Steam, Epic Games oder der Xbox-App.",
    ),
    (
        "Ce dossier est trop important pour être déplacé. Choisissez plutôt un dossier qui s'y trouve.",
        "Dieser Ordner ist zu wichtig, um verschoben zu werden. Wählen Sie stattdessen einen Ordner darin.",
    ),
    (
        "Ce dossier contient les réglages d'un logiciel, qui pourrait ne plus marcher.",
        "Dieser Ordner enthält die Einstellungen eines Programms, das danach möglicherweise nicht mehr funktioniert.",
    ),
    (
        "OneDrive surveille ce dossier : le déplacer le retirerait du nuage.",
        "OneDrive überwacht diesen Ordner: Durch das Verschieben würde er aus der Cloud entfernt.",
    ),
    ("Mesure du dossier", "Ordner wird gemessen"),
    (
        "Windows refuse de lire une partie de ce dossier : il ne peut pas être déplacé.",
        "Windows verweigert den Zugriff auf einen Teil dieses Ordners: Er kann nicht verschoben werden.",
    ),
    (
        "Ce dossier contient des liens vers d'autres endroits : ils ne survivraient pas au déplacement.",
        "Dieser Ordner enthält Links zu anderen Orten: Sie würden das Verschieben nicht überstehen.",
    ),
    (
        "Ce dossier contient des fichiers qui sont seulement en ligne.",
        "Dieser Ordner enthält Dateien, die nur online vorhanden sind.",
    ),
    ("Copie des fichiers", "Dateien werden kopiert"),
    ("Vérification de la copie", "Kopie wird überprüft"),
    ("Libération de la place", "Speicherplatz wird freigegeben"),
    (
        "Un autre déplacement est en cours. Attendez qu'il finisse.",
        "Es wird bereits ein anderer Ordner verschoben. Warten Sie, bis der Vorgang beendet ist.",
    ),
    (
        "Balai a déjà déplacé ce dossier ici. Remettez-le d'abord à sa place.",
        "Balai hat diesen Ordner bereits hierher verschoben. Verschieben Sie ihn zuerst zurück.",
    ),
    ("Mise en place du lien", "Link wird eingerichtet"),
    (
        "Windows a interrompu le déplacement. Vos fichiers sont intacts : rouvrez Balai pour les remettre à leur place.",
        "Windows hat das Verschieben unterbrochen. Ihre Dateien sind unversehrt: Öffnen Sie Balai erneut, um sie an ihren Platz zurückzubringen.",
    ),
    (
        "Il n'y a pas assez de place sur le disque d'origine.",
        "Auf dem ursprünglichen Laufwerk ist nicht genug Platz.",
    ),
    (
        "Mise en place du dossier",
        "Ordner wird an seinen Platz gebracht",
    ),
    ("Tous mes disques", "Alle meine Laufwerke"),
    ("Dossier personnel", "Persönlicher Ordner"),
    ("Disque ", "Laufwerk "),
    ("Autres fichiers", "Andere Dateien"),
    (
        "Fichiers rangés ailleurs, et réserves que Windows garde pour fonctionner.",
        "Dateien an anderen Orten und Speicher, den Windows für den Betrieb reserviert.",
    ),
    (
        "Tout ce qui n'entre pas dans les autres lignes.",
        "Alles, was nicht in die anderen Zeilen passt.",
    ),
    (
        "Souvent rempli de fichiers oubliés : un bon endroit où trier.",
        "Oft voller vergessener Dateien: ein guter Ort zum Aufräumen.",
    ),
    (
        "Vos fichiers personnels. À vous de choisir ce que vous gardez.",
        "Ihre persönlichen Dateien. Sie entscheiden, was Sie behalten.",
    ),
    ("Logiciels et jeux", "Programme und Spiele"),
    (
        "Pour gagner de la place, désinstallez ceux que vous n'utilisez plus.",
        "Um Platz zu gewinnen, deinstallieren Sie, was Sie nicht mehr verwenden.",
    ),
    ("Données de vos logiciels", "Daten Ihrer Programme"),
    (
        "Réglages et fichiers de travail de vos logiciels. La page Nettoyer enlève ce qui est inutile.",
        "Einstellungen und Arbeitsdateien Ihrer Programme. Die Seite „Bereinigen“ entfernt, was unnötig ist.",
    ),
    ("Windows", "Windows"),
    (
        "Indispensable au fonctionnement du PC. N'y touchez pas.",
        "Für den Betrieb des PCs unverzichtbar. Nicht anrühren.",
    ),
    (
        "Tout ce que contient ce disque. La page Carte montre le détail.",
        "Alles, was dieses Laufwerk enthält. Die Seite „Karte“ zeigt die Details.",
    ),
    ("Analyse des dossiers", "Ordner werden analysiert"),
    ("Sécurité Windows", "Windows-Sicherheit"),
    ("Désinstallation en cours", "Deinstallation läuft"),
    (
        "Désinstallation par Windows",
        "Deinstallation durch Windows",
    ),
    ("Préparation", "Vorbereitung"),
    ("moins de 24 h", "unter 24 Std."),
    ("il y a {} min", "{} Min. her"),
    ("il y a {} h", "{} Std. her"),
    ("il y a {}", "{} her"),
    (
        "Un disque entier ne se supprime pas.",
        "Ein ganzes Laufwerk kann nicht gelöscht werden.",
    ),
    (
        "Balai se trouve à cet endroit.",
        "Balai selbst befindet sich an diesem Ort.",
    ),
    (
        "Windows en a besoin : Balai ne le supprime pas.",
        "Windows braucht es: Balai löscht es nicht.",
    ),
    (
        "C'est le dossier personnel d'un utilisateur de ce PC.",
        "Das ist der persönliche Ordner eines Benutzers dieses PCs.",
    ),
    ("Envoi à la Corbeille", "Wird in den Papierkorb verschoben"),
    ("Bureau", "Desktop"),
    ("Documents", "Dokumente"),
    ("Images", "Bilder"),
    ("Vidéos", "Videos"),
    ("Musique", "Musik"),
    ("Téléchargements", "Downloads"),
    ("Rien n'est coché", "Nichts ausgewählt"),
    ("Coché : {}", "Ausgewählt: {}"),
    ("Lâchez-le ici.", "Hier ablegen."),
    ("Autre dossier…", "Anderer Ordner…"),
    ("{} sur {}", "{} von {}"),
    ("Arrêt en cours…", "Wird angehalten…"),
    ("Annuler", "Abbrechen"),
    (
        "Fichier nécessaire à Windows ou à un logiciel",
        "Datei, die Windows oder ein Programm benötigt",
    ),
    (
        "Une erreur interne a interrompu la recherche.",
        "Ein interner Fehler hat die Suche unterbrochen.",
    ),
    (
        "Windows n'a pas laissé arrêter « {} ». Il faut peut-être des droits d'administrateur.",
        "Windows hat das Beenden von „{}“ nicht zugelassen. Eventuell sind Administratorrechte nötig.",
    ),
    (
        "Windows refuse toujours. Redémarrez le PC, puis réessayez ici avant d'ouvrir autre chose.",
        "Windows verweigert es weiterhin. Starten Sie den PC neu und versuchen Sie es hier erneut, bevor Sie etwas anderes öffnen.",
    ),
    (
        "C'est fait ! « {} » est dans la Corbeille.",
        "Fertig! „{}“ ist im Papierkorb.",
    ),
    (
        "C'est fait ! « {} » est supprimé.",
        "Fertig! „{}“ ist gelöscht.",
    ),
    (
        "Pas encore supprimé : il reste un logiciel ouvert. Fermez-le, ou forcez son arrêt ci-dessous.",
        "Noch nicht gelöscht: Ein Programm ist noch geöffnet. Schließen Sie es, oder erzwingen Sie unten das Beenden.",
    ),
    (
        "Windows refuse de supprimer un fichier ou un dossier ? Balai ferme ce qui le bloque, puis le supprime.",
        "Windows weigert sich, eine Datei oder einen Ordner zu löschen? Balai schließt, was das Löschen blockiert, und löscht dann.",
    ),
    ("À traiter ensuite : {}", "Als Nächstes: {}"),
    ("Passer au suivant", "Weiter zum Nächsten"),
    ("Utilisé par : {}", "Verwendet von: {}"),
    (
        "Relancer en administrateur",
        "Als Administrator neu starten",
    ),
    (
        "« {} » ira dans la Corbeille de Windows : vous pourrez le récupérer en cas d'erreur.",
        "„{}“ kommt in den Windows-Papierkorb: Bei einem Irrtum können Sie es wiederherstellen.",
    ),
    (
        "« {} » n'est pas sur un disque interne : il peut être supprimé définitivement, sans passer par la Corbeille.",
        "„{}“ liegt nicht auf einem internen Laufwerk: Es wird möglicherweise endgültig gelöscht, ohne in den Papierkorb zu kommen.",
    ),
    (
        "\n\nAvant, Balai demandera à ces logiciels de se fermer : {}. Enregistrez votre travail.",
        "\n\nZuvor fordert Balai diese Programme auf, sich zu schließen: {}. Speichern Sie Ihre Arbeit.",
    ),
    (
        "\n\nSi ce logiciel est encore installé, passez plutôt par la page Désinstaller.",
        "\n\nWenn dieses Programm noch installiert ist, verwenden Sie lieber die Seite „Deinstallieren“.",
    ),
    ("Supprimer « {} » ?", "„{}“ löschen?"),
    ("Mettre à la Corbeille", "In den Papierkorb"),
    ("Supprimer", "Löschen"),
    (
        "« {} » sera arrêté tout de suite. Tout ce qui n'y est pas enregistré sera perdu.",
        "„{}“ wird sofort beendet. Alles, was darin nicht gespeichert ist, geht verloren.",
    ),
    (
        "\n\nLa suppression reprendra ensuite.",
        "\n\nDanach wird das Löschen fortgesetzt.",
    ),
    ("Forcer l'arrêt ?", "Beenden erzwingen?"),
    ("Forcer l'arrêt", "Beenden erzwingen"),
    ("Vérifier à nouveau", "Erneut prüfen"),
    ("Choisir un fichier…", "Datei auswählen…"),
    ("Choisir un dossier…", "Ordner auswählen…"),
    (
        "Choisissez ce que Windows refuse de supprimer",
        "Wählen Sie aus, was Windows nicht löschen will",
    ),
    (
        "Glissez ici ce que Windows refuse de supprimer",
        "Ziehen Sie hierher, was Windows nicht löschen will",
    ),
    (
        "Un fichier ou un dossier. Rien n'est supprimé sans votre accord.",
        "Eine Datei oder einen Ordner. Ohne Ihre Zustimmung wird nichts gelöscht.",
    ),
    (
        "Cet élément n'existe plus, ou Windows en refuse l'accès.",
        "Dieses Element existiert nicht mehr, oder Windows verweigert den Zugriff darauf.",
    ),
    ("Dans : {}", "In: {}"),
    (
        "Plus rien ne l'utilise : vous pouvez le supprimer.",
        "Es wird von nichts mehr verwendet: Sie können es löschen.",
    ),
    (
        "Votre compte n'a pas le droit de modifier une partie du contenu ({}) : Windows peut demander l'accord d'un administrateur.",
        "Ihr Konto darf einen Teil des Inhalts nicht ändern ({}): Windows fragt eventuell nach der Zustimmung eines Administrators.",
    ),
    (
        "Ce dossier contient beaucoup de fichiers : la vérification a été rapide.",
        "Dieser Ordner enthält viele Dateien: Es wurde nur kurz geprüft.",
    ),
    ("Fermer ses fenêtres", "Seine Fenster schließen"),
    ("Fermer", "Schließen"),
    (
        "Toujours ouvert : il attend peut-être votre réponse, par exemple pour enregistrer.",
        "Noch geöffnet: Es wartet vielleicht auf Ihre Antwort, zum Beispiel zum Speichern.",
    ),
    (
        "Il travaille sans fenêtre. Regardez s'il a une icône près de l'horloge.",
        "Es läuft ohne Fenster. Schauen Sie nach, ob es ein Symbol neben der Uhr hat.",
    ),
    (
        "C'est lui qui affiche vos dossiers.",
        "Dieses Programm zeigt Ihre Ordner an.",
    ),
    (
        "Il fait partie de Windows : Balai ne l'arrête pas de force. Si besoin, redémarrez le PC.",
        "Es gehört zu Windows: Balai erzwingt das Beenden nicht. Starten Sie bei Bedarf den PC neu.",
    ),
    (
        "Il faut des droits d'administrateur pour en savoir plus.",
        "Um mehr zu erfahren, sind Administratorrechte nötig.",
    ),
    (
        "C'est ce logiciel. Attendez la fin de la recherche en cours, puis vérifiez à nouveau.",
        "Es ist dieses Programm hier. Warten Sie, bis die laufende Suche beendet ist, und prüfen Sie dann erneut.",
    ),
    ("Utilise : {}", "Verwendet: {}"),
    ("et {}", "und {}"),
    ("{} de fichiers inutiles", "{} unnötige Dateien"),
    ("Aucun fichier inutile", "Keine unnötigen Dateien"),
    (
        "Des restes laissés par Windows et vos logiciels.",
        "Reste von Windows und Ihren Programmen.",
    ),
    (
        "Recherche des fichiers inutiles",
        "Unnötige Dateien werden gesucht",
    ),
    ("Nettoyage", "Bereinigung"),
    (
        "Une erreur interne a interrompu l'opération.",
        "Ein interner Fehler hat den Vorgang unterbrochen.",
    ),
    (
        "Des fichiers dont Windows et vos logiciels n'ont plus besoin.",
        "Dateien, die Windows und Ihre Programme nicht mehr brauchen.",
    ),
    ("Rechercher à nouveau", "Erneut suchen"),
    (
        "Nécessaire pour les catégories réservées à l'administrateur",
        "Nötig für die Kategorien, die Administratoren vorbehalten sind",
    ),
    ("Disques à nettoyer", "Zu bereinigende Laufwerke"),
    (
        "Rien à enlever pour l'instant",
        "Im Moment gibt es nichts zu entfernen",
    ),
    ("Nettoyer ({})", "Bereinigen ({})"),
    (
        "{} vont être effacés pour de bon. Vos documents, vos photos et vos mots de passe ne sont pas concernés.",
        "{} werden endgültig gelöscht. Ihre Dokumente, Fotos und Passwörter sind nicht betroffen.",
    ),
    (
        "\n\nLa Corbeille sera aussi vidée : ce que vous y avez mis ne pourra plus être récupéré.",
        "\n\nAuch der Papierkorb wird geleert: Was Sie dort abgelegt haben, kann nicht mehr wiederhergestellt werden.",
    ),
    (
        "\n\nEncore ouvert : {}. Enregistrez votre travail et fermez-le d'abord, sinon une partie des fichiers restera en place.",
        "\n\nNoch geöffnet: {}. Speichern Sie Ihre Arbeit und schließen Sie zuerst alles, sonst bleibt ein Teil der Dateien erhalten.",
    ),
    ("Nettoyer maintenant ?", "Jetzt bereinigen?"),
    ("administrateur", "Administrator"),
    ("rien à enlever", "nichts zu entfernen"),
    ("C'est fait ! {} libérés.", "Fertig! {} freigegeben."),
    (
        " {} en cours d'utilisation : laissés en place, sans gravité.",
        " {} in Verwendung: nicht gelöscht, das ist unbedenklich.",
    ),
    (
        "« {} » prend le plus de place : {}",
        "„{}“ belegt am meisten Platz: {}",
    ),
    (
        "{} de plus qu'{}, surtout dans : {}",
        "{} mehr als zuvor ({}), vor allem in: {}",
    ),
    (
        "Vos plus gros fichiers pèsent {} au total.",
        "Ihre größten Dateien belegen insgesamt {}.",
    ),
    (
        "Aucun gros fichier personnel à signaler.",
        "Keine großen persönlichen Dateien gefunden.",
    ),
    (
        "Une erreur interne a interrompu l'analyse.",
        "Ein interner Fehler hat die Analyse unterbrochen.",
    ),
    (
        "Une erreur interne a interrompu la suppression.",
        "Ein interner Fehler hat das Löschen unterbrochen.",
    ),
    (
        "Où est passée la place, et ce que vous pouvez y faire.",
        "Wo der Platz geblieben ist und was Sie tun können.",
    ),
    (
        "Non compté, car illisible sans droits d'administrateur : {}.",
        "Nicht mitgezählt, da ohne Administratorrechte nicht lesbar: {}.",
    ),
    ("Vue d'ensemble", "Übersicht"),
    ("Ce qui a grossi", "Was gewachsen ist"),
    ("Gros fichiers", "Große Dateien"),
    ("Alertes ({})", "Warnungen ({})"),
    ("Dossiers", "Ordner"),
    ("Refaire l'analyse", "Erneut analysieren"),
    ("Rien n'est encore analysé", "Noch nichts analysiert"),
    (
        "Balai mesure vos dossiers pour montrer ce qui prend de la place. Rien n'est supprimé.",
        "Balai misst Ihre Ordner, um zu zeigen, was Platz belegt. Es wird nichts gelöscht.",
    ),
    ("Analyse rapide", "Schnellanalyse"),
    (
        "La même analyse, mais l'espace utilisé est mesuré bien plus vite. Les fichiers en double prennent autant de temps. Windows demandera votre accord, puis Balai se rouvrira en administrateur.",
        "Dieselbe Analyse, aber die Speicherbelegung wird viel schneller gemessen. Die Suche nach doppelten Dateien dauert genauso lange. Windows fragt nach Ihrer Zustimmung, dann öffnet sich Balai erneut als Administrator.",
    ),
    (
        "Lit directement la liste des fichiers du disque, en quelques secondes. Windows demandera votre accord, puis Balai se rouvrira en administrateur.",
        "Liest in wenigen Sekunden direkt die Dateiliste des Laufwerks. Windows fragt nach Ihrer Zustimmung, dann öffnet sich Balai erneut als Administrator.",
    ),
    ("Trop long ?", "Dauert es zu lange?"),
    (
        "Analyser tous mes disques",
        "Alle meine Laufwerke analysieren",
    ),
    ("Choisir un autre endroit…", "Anderen Ort auswählen…"),
    (
        "C'est la première analyse de cet endroit. Refaites-en une dans quelques jours : vous verrez ici ce qui a grossi entre-temps.",
        "Das ist die erste Analyse dieses Ortes. Wiederholen Sie sie in ein paar Tagen: Dann sehen Sie hier, was inzwischen gewachsen ist.",
    ),
    (
        "Aucune analyse passée n'a été gardée. Refaites l'analyse pour en garder une.",
        "Es wurde keine frühere Analyse aufbewahrt. Analysieren Sie erneut, um eine aufzubewahren.",
    ),
    (
        "Comparer avec l'analyse faite",
        "Vergleichen mit der Analyse:",
    ),
    ("Ce qui a diminué", "Was geschrumpft ist"),
    (
        "Signaler un dossier qui pèse au moins",
        "Ordner melden mit mindestens",
    ),
    (
        "la moyenne de ses voisins, et plus de",
        "der Durchschnittsgröße ihrer Nachbarn und mehr als",
    ),
    (
        "Aucun dossier disproportionné avec ces réglages.",
        "Kein auffällig großer Ordner mit diesen Einstellungen.",
    ),
    (
        "Vos dossiers en un coup d'œil. Cliquez sur une bulle pour y entrer.",
        "Ihre Ordner auf einen Blick. Klicken Sie auf eine Blase, um sie zu öffnen.",
    ),
    ("Affichage", "Anzeige"),
    ("Liste des liens ({})", "Liste der Links ({})"),
    (
        "Dossier vide ou illisible.",
        "Ordner leer oder nicht lesbar.",
    ),
    (
        "Fichiers placés directement ici",
        "Dateien direkt in diesem Ordner",
    ),
    (
        "Aucun gros fichier à signaler.",
        "Keine großen Dateien gefunden.",
    ),
    (
        "Cochez ceux dont vous n'avez plus besoin. À droite : leur âge et leur taille.",
        "Wählen Sie die Dateien aus, die Sie nicht mehr brauchen. Rechts: Alter und Größe.",
    ),
    ("Mettre à la Corbeille ({})", "In den Papierkorb ({})"),
    (
        "{} ({}) à jeter. En cas d'erreur, vous pourrez les récupérer dans la Corbeille de Windows.",
        "{} ({}) zum Wegwerfen. Bei einem Irrtum können Sie alles aus dem Windows-Papierkorb wiederherstellen.",
    ),
    ("Mettre à la Corbeille ?", "In den Papierkorb verschieben?"),
    ("Détail", "Details"),
    ("Simple", "Einfach"),
    ("Normal", "Normal"),
    ("Complet", "Vollständig"),
    ("Couleurs", "Farben"),
    ("Par dossier", "Nach Ordner"),
    ("Par poids", "Nach Größe"),
    (
        "Du violet au rouge, selon la place occupée",
        "Von Violett bis Rot, je nach belegtem Platz",
    ),
    ("Petits noms", "Kleine Namen"),
    (
        "Écrit aussi le nom des petites bulles",
        "Zeigt auch die Namen der kleinen Blasen an",
    ),
    ("Animations", "Animationen"),
    (
        "Décochez pour une carte fixe, qui consomme moins",
        "Deaktivieren Sie dies für eine unbewegte Karte, die weniger verbraucht",
    ),
    ("Liens entre dossiers", "Links zwischen Ordnern"),
    (
        "Trait pointillé : un dossier qui renvoie vers un autre. Point rouge : un lien cassé.",
        "Gestrichelte Linie: ein Ordner, der auf einen anderen verweist. Roter Punkt: ein defekter Link.",
    ),
    (
        "Un lien renvoie vers un autre dossier. Il ne prend pas de place.",
        "Ein Link verweist auf einen anderen Ordner. Er belegt keinen Platz.",
    ),
    (
        "Aucun lien dans ce dossier.",
        "Keine Links in diesem Ordner.",
    ),
    ("Actif", "Aktiv"),
    ("Cassé", "Defekt"),
    ("Réseau, non vérifié", "Netzwerk, nicht geprüft"),
    ("Où il est", "Wo er liegt"),
    (
        "Montre le dossier qui contient ce lien",
        "Zeigt den Ordner, der diesen Link enthält",
    ),
    (
        "Ce dossier n'est pas sur la carte",
        "Dieser Ordner ist nicht auf der Karte",
    ),
    ("Où il mène", "Wohin er führt"),
    ("Ouvrir", "Öffnen"),
    ("Corbeille du disque {}", "Papierkorb von Laufwerk {}"),
    ("Presque aussi rempli qu'{}", "Fast so voll wie zuvor ({})"),
    ("{} de plus qu'{}", "{} mehr als zuvor ({})"),
    ("{} de moins qu'{}", "{} weniger als zuvor ({})"),
    (
        "Seuls les changements de plus de 100 Mo sont détaillés.",
        "Nur Änderungen über 100 MB werden aufgeführt.",
    ),
    (
        "Pas analysé ce jour-là : {}",
        "An diesem Tag nicht analysiert: {}",
    ),
    (
        "Ce dossier n'existe plus.",
        "Dieser Ordner existiert nicht mehr.",
    ),
    ("Pèse maintenant {} en tout.", "Jetzt insgesamt {}."),
    (
        "Sans compter les autres lignes.",
        "Ohne die anderen Zeilen.",
    ),
    ("Gros fichier récent : {} ({})", "Neue große Datei: {} ({})"),
    (
        "Vous pouvez la vider depuis la page Nettoyer.",
        "Sie können ihn auf der Seite „Bereinigen“ leeren.",
    ),
    (
        "Géré par Windows, souvent à cause de ses mises à jour. N'y touchez pas.",
        "Wird von Windows verwaltet, oft wegen seiner Updates. Nicht anrühren.",
    ),
    ("Désinstaller des logiciels", "Programme deinstallieren"),
    ("bien plus gros que le reste", "viel größer als der Rest"),
    ("Surtout dans : {} ({})", "Vor allem in: {} ({})"),
    ("Explorer", "Ansehen"),
    (
        "« {} » pèse {} × la moyenne de ses {} voisins. Ce dossier occupe {} % de l'espace analysé.",
        "„{}“ ist {} × so groß wie der Durchschnitt seiner {} Nachbarn. Dieser Ordner belegt {} % des analysierten Speichers.",
    ),
    (
        "Dossier système : ne pas le supprimer à la main.",
        "Systemordner: nicht von Hand löschen.",
    ),
    ("plus de 1000", "mehr als 1000"),
    (
        "C'est fait ! {} dans la Corbeille. Pour libérer la place, videz-la depuis la page Nettoyer.",
        "Fertig! {} im Papierkorb. Um den Platz freizugeben, leeren Sie ihn auf der Seite „Bereinigen“.",
    ),
    (
        " Échec pour {}, dont {}.",
        " Fehlgeschlagen: {}, darunter {}.",
    ),
    (
        "Un disque risque de tomber en panne : {}. Copiez vos fichiers importants ailleurs dès maintenant.",
        "Ein Laufwerk droht auszufallen: {}. Kopieren Sie Ihre wichtigen Dateien sofort an einen anderen Ort.",
    ),
    (
        "Un disque risque de tomber en panne",
        "Ein Laufwerk droht auszufallen",
    ),
    (
        "Un disque est à surveiller",
        "Ein Laufwerk sollte beobachtet werden",
    ),
    (
        "Vos disques ne disent rien de leur santé",
        "Ihre Laufwerke melden ihren Zustand nicht",
    ),
    (
        "Vos disques sont en bonne santé",
        "Ihre Laufwerke sind in gutem Zustand",
    ),
    (
        "Marque, numéro de série, température et usure de chaque disque.",
        "Marke, Seriennummer, Temperatur und Abnutzung jedes Laufwerks.",
    ),
    (
        "Ce que chaque disque dit de lui-même, pour être prévenu avant une panne.",
        "Was jedes Laufwerk über sich selbst meldet, damit Sie vor einem Ausfall gewarnt werden.",
    ),
    (
        "Impossible de lire l'état des disques.",
        "Der Zustand der Laufwerke kann nicht gelesen werden.",
    ),
    (
        "Un disque en bonne santé peut quand même tomber en panne sans prévenir : gardez toujours une copie de vos fichiers importants.",
        "Auch ein Laufwerk in gutem Zustand kann ohne Vorwarnung ausfallen: Bewahren Sie immer eine Kopie Ihrer wichtigen Dateien auf.",
    ),
    ("Disque sans nom", "Laufwerk ohne Namen"),
    ("En bonne santé", "In gutem Zustand"),
    ("À surveiller", "Beobachten"),
    ("À remplacer", "Ersetzen"),
    ("État inconnu", "Zustand unbekannt"),
    (
        "Gardez une copie de vos fichiers importants, et revenez voir de temps en temps.",
        "Bewahren Sie eine Kopie Ihrer wichtigen Dateien auf, und schauen Sie ab und zu wieder nach.",
    ),
    (
        "Copiez vos fichiers importants ailleurs dès maintenant, puis faites remplacer ce disque.",
        "Kopieren Sie Ihre wichtigen Dateien sofort an einen anderen Ort, und lassen Sie dieses Laufwerk dann ersetzen.",
    ),
    (
        "Ce disque ne donne pas son état de santé. C'est courant pour les clés USB et les disques externes.",
        "Dieses Laufwerk meldet seinen Zustand nicht. Das ist bei USB-Sticks und externen Laufwerken üblich.",
    ),
    ("Marque", "Marke"),
    ("Modèle", "Modell"),
    ("Numéro de série", "Seriennummer"),
    ("Copier", "Kopieren"),
    (
        "Utile pour faire jouer la garantie",
        "Nützlich für einen Garantiefall",
    ),
    ("Type", "Typ"),
    ("Connexion", "Anschluss"),
    ("Taille", "Größe"),
    ("Température", "Temperatur"),
    ("Usure", "Abnutzung"),
    (
        "Calculée par le disque : ce qu'il a déjà écrit, comparé à ce que son fabricant a prévu",
        "Vom Laufwerk berechnet: was es bereits geschrieben hat, verglichen mit dem, was der Hersteller vorgesehen hat",
    ),
    ("Temps allumé", "Betriebszeit"),
    ("Données écrites", "Geschriebene Daten"),
    ("Zones abîmées", "Beschädigte Bereiche"),
    ("Micrologiciel", "Firmware"),
    ("{} h", "{} Std."),
    ("{} h, soit {}", "{} Std., also {}"),
    ("{} de fichiers en double", "{} doppelte Dateien"),
    ("Aucun doublon inutile", "Keine unnötigen Duplikate"),
    (
        "Les mêmes fichiers, enregistrés plusieurs fois.",
        "Dieselben Dateien, mehrfach gespeichert.",
    ),
    (
        "Les mêmes photos, vidéos ou documents, enregistrés plusieurs fois.",
        "Dieselben Fotos, Videos oder Dokumente, mehrfach gespeichert.",
    ),
    (
        "Aucun fichier en double ici. Tout est en ordre !",
        "Hier gibt es keine doppelten Dateien. Alles in Ordnung!",
    ),
    (
        "Où chercher des doublons ?",
        "Wo soll nach Duplikaten gesucht werden?",
    ),
    (
        "Choisissez un endroit en haut, puis cliquez sur « Rechercher ». Rien n'est supprimé : vous verrez d'abord la liste.",
        "Wählen Sie oben einen Ort aus, und klicken Sie dann auf „Suchen“. Es wird nichts gelöscht: Sie sehen zuerst die Liste.",
    ),
    (
        "{} à jeter. Un exemplaire de chaque fichier est gardé. En cas d'erreur, vous pourrez récupérer les autres dans la Corbeille de Windows.",
        "{} zum Wegwerfen. Von jeder Datei wird ein Exemplar behalten. Bei einem Irrtum können Sie die anderen aus dem Windows-Papierkorb wiederherstellen.",
    ),
    (
        "Jeter les copies en trop ?",
        "Überzählige Kopien wegwerfen?",
    ),
    ("Rechercher", "Suchen"),
    ("Chercher dans", "Suchen in"),
    ("Taille minimale", "Mindestgröße"),
    (
        "Ignorer les fichiers de logiciels (recommandé)",
        "Programmdateien ignorieren (empfohlen)",
    ),
    (
        "AppData, .git, node_modules, .cargo…, et les .dll, .lib, .sys partout",
        "AppData, .git, node_modules, .cargo… sowie .dll, .lib, .sys überall",
    ),
    (
        "Attention : chaque logiciel a besoin de sa propre copie de certains fichiers. Supprimer ces doublons peut empêcher des logiciels de fonctionner.",
        "Achtung: Jedes Programm braucht seine eigene Kopie bestimmter Dateien. Wenn Sie diese Duplikate löschen, funktionieren Programme möglicherweise nicht mehr.",
    ),
    (
        "{} en plusieurs exemplaires, mais sans doute utiles là où ils sont : plusieurs packs de sons, projets ou jeux partagent souvent les mêmes fichiers.",
        "{} mehrfach vorhanden, aber an ihrem Ort wohl nützlich: Soundpakete, Projekte oder Spiele enthalten oft dieselben Dateien.",
    ),
    ("Les masquer", "Ausblenden"),
    ("Les afficher", "Einblenden"),
    (
        "{} à récupérer : {} en plusieurs exemplaires",
        "{} einsparbar: {} mehrfach vorhanden",
    ),
    ("Garder", "Behalten"),
    ("Cocher les copies en trop", "Überzählige Kopien auswählen"),
    (
        "Un exemplaire de chaque fichier reste décoché, ainsi que les copies qui semblent utiles",
        "Ein Exemplar jeder Datei wird nicht ausgewählt, ebenso wenig Kopien, die nützlich scheinen",
    ),
    ("Tout décocher", "Auswahl aufheben"),
    (
        "Par sécurité, {} laissée en place : un fichier a changé depuis la recherche.",
        "Sicherheitshalber nicht gelöscht: {}. Eine Datei hat sich seit der Suche geändert.",
    ),
    (
        "Le logiciel voit que ces fichiers sont identiques, pas s'ils vous sont utiles. Dans le doute, gardez-les.",
        "Das Programm erkennt, dass diese Dateien identisch sind, aber nicht, ob Sie sie brauchen. Behalten Sie sie im Zweifelsfall.",
    ),
    ("Sauvegarde ?", "Sicherung?"),
    ("Utile ici ?", "Hier nützlich?"),
    (
        "Il faut garder au moins un exemplaire de chaque fichier.",
        "Von jeder Datei muss mindestens ein Exemplar behalten werden.",
    ),
    ("Le même fichier, {} fois", "Dieselbe Datei, {} Mal"),
    (
        "sans doute utile à chaque endroit",
        "wohl an jedem Ort nützlich",
    ),
    (
        "sans doute une copie de sauvegarde",
        "wohl eine Sicherungskopie",
    ),
    ("{} à récupérer", "{} einsparbar"),
    ("Gardé", "Wird behalten"),
    ("le mieux rangé", "die am besten abgelegte"),
    ("le plus ancien", "die älteste"),
    ("Tout", "Alle"),
    ("Audio", "Audio"),
    (
        "Archives et installateurs",
        "Archive und Installationsdateien",
    ),
    ("à vérifier vous-même", "selbst zu prüfen"),
    (
        "{} à vérifier vous-même : rien ne dit qu'une copie est de trop. Balai ne coche jamais ces cas.",
        "{} selbst zu prüfen: Nichts deutet darauf hin, dass eine Kopie überzählig ist. Balai wählt solche Fälle nie aus.",
    ),
    ("le plus récent", "die neueste"),
    ("le chemin le plus court", "die mit dem kürzesten Pfad"),
    ("Résultats", "Ergebnisse"),
    ("Vos disques", "Ihre Laufwerke"),
    ("Disque {}", "Laufwerk {}"),
    ("Presque plein", "Fast voll"),
    ("{} libres sur {}", "{} frei von {}"),
    (
        "Voir ce qui prend de la place",
        "Anzeigen, was Platz belegt",
    ),
    ("Vous avez libéré {}", "Sie haben {} freigegeben"),
    ("Analyse en cours…", "Analyse läuft…"),
    (
        "Cela peut prendre quelques minutes. Vous pouvez continuer à utiliser votre PC.",
        "Das kann einige Minuten dauern. Sie können Ihren PC weiter benutzen.",
    ),
    (
        "De la place gagnée pour de bon, depuis l'ouverture de Balai.",
        "Endgültig gewonnener Platz, seit Balai geöffnet wurde.",
    ),
    ("Résultat de l'analyse", "Ergebnis der Analyse"),
    (
        "L'analyse n'a rien supprimé. C'est toujours vous qui décidez.",
        "Die Analyse hat nichts gelöscht. Die Entscheidung liegt immer bei Ihnen.",
    ),
    (
        "Faisons de la place sur votre PC",
        "Schaffen wir Platz auf Ihrem PC",
    ),
    (
        "L'analyse ne supprime rien. C'est toujours vous qui décidez ensuite.",
        "Die Analyse löscht nichts. Danach entscheiden immer Sie.",
    ),
    ("Arrêter l'analyse", "Analyse anhalten"),
    ("Analyser mon PC", "Meinen PC analysieren"),
    ("Recherche interrompue.", "Suche unterbrochen."),
    ("Commencez par là", "Beginnen Sie hier"),
    (
        "Aucun logiciel mal désinstallé",
        "Keine unvollständig deinstallierten Programme",
    ),
    (
        "1 logiciel mal désinstallé",
        "1 unvollständig deinstalliertes Programm",
    ),
    (
        "{} logiciels mal désinstallés",
        "{} unvollständig deinstallierte Programme",
    ),
    (
        "Windows ne garde pas de trace de logiciels disparus.",
        "Windows enthält keine Spuren verschwundener Programme.",
    ),
    (
        "Ils ne sont plus là, mais Windows en garde des traces.",
        "Sie sind nicht mehr da, aber Windows enthält noch Spuren davon.",
    ),
    (
        "Ces logiciels ne sont plus sur votre PC, mais Windows en garde des traces.",
        "Diese Programme sind nicht mehr auf Ihrem PC, aber Windows enthält noch Spuren davon.",
    ),
    ("Voir les sauvegardes", "Sicherungen anzeigen"),
    (
        "Double-cliquez sur une sauvegarde pour tout remettre",
        "Doppelklicken Sie auf eine Sicherung, um alles wiederherzustellen",
    ),
    (
        "Certaines traces concernent tous les comptes du PC : il faut l'accord d'un administrateur.",
        "Einige Spuren betreffen alle Konten des PCs: Die Zustimmung eines Administrators ist nötig.",
    ),
    ("Retirer les traces ({})", "Spuren entfernen ({})"),
    (
        "Rien à signaler : aucun logiciel mal désinstallé.",
        "Alles in Ordnung: keine unvollständig deinstallierten Programme.",
    ),
    ("Retirer ces traces ?", "Diese Spuren entfernen?"),
    ("Retirer", "Entfernen"),
    (
        "Ce logiciel a installé un pilote ({}). Je n'y touche pas : l'enlever à la main peut bloquer un appareil. Pour le retirer, réinstallez le logiciel depuis le site de son éditeur, puis désinstallez-le.",
        "Dieses Programm hat einen Treiber installiert ({}). Balai rührt ihn nicht an: Wird er von Hand entfernt, funktioniert ein Gerät möglicherweise nicht mehr. Um ihn zu entfernen, installieren Sie das Programm von der Website des Herausgebers neu, und deinstallieren Sie es dann.",
    ),
    (
        "Retirer aussi ses réglages",
        "Auch die Einstellungen entfernen",
    ),
    (
        "Mettre aussi ses réglages à la Corbeille ({})",
        "Auch die Einstellungen in den Papierkorb verschieben ({})",
    ),
    (
        "Ils peuvent contenir des sauvegardes ou des préférences",
        "Sie können gespeicherte Daten oder Vorlieben enthalten",
    ),
    ("Voir le détail", "Details anzeigen"),
    ("Chercher plus loin", "Weitersuchen"),
    (
        "Cherche ses services, ses tâches et ses fichiers rangés ailleurs",
        "Sucht Dienste, Aufgaben und Dateien des Programms an anderen Orten",
    ),
    ("À vérifier", "Zu prüfen"),
    (
        "Un travail est en cours sur une autre page. Attendez qu'il finisse.",
        "Auf einer anderen Seite läuft noch ein Vorgang. Warten Sie, bis er beendet ist.",
    ),
    ("Fermer Balai à la fin ?", "Balai danach schließen?"),
    (
        "Balai travaille encore sur vos fichiers. Le couper maintenant laisserait ce travail à moitié fait. Il peut se fermer tout seul dès qu'il a fini.",
        "Balai arbeitet noch an Ihren Dateien. Wenn Sie es jetzt beenden, bleibt diese Arbeit halb fertig. Es kann sich von selbst schließen, sobald es fertig ist.",
    ),
    ("Fermer à la fin", "Danach schließen"),
    ("Tout cocher", "Alle auswählen"),
    (
        "Ces éléments portent le nom du logiciel ou la signature de son éditeur. Cochez ceux dont vous n'avez plus besoin.",
        "Diese Elemente tragen den Namen des Programms oder die Signatur seines Herausgebers. Wählen Sie aus, was Sie nicht mehr brauchen.",
    ),
    ("Dossier restant : {}", "Verbliebener Ordner: {}"),
    ("Dossier disparu : {}", "Verschwundener Ordner: {}"),
    ("Liste des logiciels : {}", "Programmliste: {}"),
    ("Démarrage du PC : {}", "Autostart: {}"),
    ("Raccourci : {}", "Verknüpfung: {}"),
    ("Service : {}", "Dienst: {}"),
    ("Tâche planifiée : {}", "Geplante Aufgabe: {}"),
    ("Autorisation du pare-feu", "Firewallregel"),
    ("Registre : {}", "Registrierung: {}"),
    ("Réglages : {} ({})", "Einstellungen: {} ({})"),
    (
        "Réglages dans le registre : {}",
        "Einstellungen in der Registrierung: {}",
    ),
    ("{} dans la liste des logiciels", "{} in der Programmliste"),
    ("{} dans le démarrage du PC", "{} im Autostart"),
    ("{} en arrière-plan", "{} im Hintergrund"),
    (
        "{} dans les réglages de Windows",
        "{} in den Windows-Einstellungen",
    ),
    ("le dossier du logiciel ({})", "der Programmordner ({})"),
    ("Il reste {}.", "Noch vorhanden: {}."),
    (
        "Il ne reste que ses réglages.",
        "Nur die Einstellungen sind noch vorhanden.",
    ),
    (
        "Ces éléments semblent liés à ce logiciel.",
        "Diese Elemente scheinen zu diesem Programm zu gehören.",
    ),
    (
        "{}.\n\nLes raccourcis iront à la Corbeille. Le reste est sauvegardé avant d'être retiré : vous pourrez tout remettre.\n\nSi l'un de ces logiciels est sur un disque débranché, annulez et rebranchez-le d'abord.",
        "{}.\n\nVerknüpfungen kommen in den Papierkorb. Der Rest wird vor dem Entfernen gesichert: Sie können alles wiederherstellen.\n\nWenn eines dieser Programme auf einem nicht angeschlossenen Laufwerk liegt, brechen Sie ab und schließen Sie es zuerst wieder an.",
    ),
    (
        "\n\nVous avez aussi coché des réglages ({}). Ils peuvent contenir des sauvegardes : ils resteront dans la Corbeille tant que vous ne la videz pas.",
        "\n\nSie haben auch Einstellungen ausgewählt ({}). Sie können gespeicherte Daten enthalten: Sie bleiben im Papierkorb, bis Sie ihn leeren.",
    ),
    (
        "C'est fait ! Traces retirées : {}.",
        "Fertig! Spuren entfernt: {}.",
    ),
    (
        "Windows n'a pas tout laissé retirer pour : {}. Une partie est peut-être encore utilisée, ou réservée à l'administrateur.",
        "Windows hat nicht alles entfernen lassen für: {}. Ein Teil wird vielleicht noch verwendet oder ist Administratoren vorbehalten.",
    ),
    (
        "Retrait annulé : rien n'a changé.",
        "Entfernen abgebrochen: Es wurde nichts geändert.",
    ),
    (
        "{}, soit {} % de ce dossier",
        "{}, also {} % dieses Ordners",
    ),
    ("Liens cassés : {}", "Defekte Links: {}"),
    (
        "Cliquez pour revenir en arrière",
        "Klicken Sie, um zurückzugehen",
    ),
    ("De « {} » vers « {} »", "Von „{}“ nach „{}“"),
    (
        "Cliquez pour en savoir plus",
        "Klicken Sie, um mehr zu erfahren",
    ),
    ("Lien entre dossiers", "Link zwischen Ordnern"),
    (
        "C'est un raccourci créé dans Windows : l'ouvrir revient à ouvrir le vrai dossier.",
        "Das ist eine in Windows angelegte Verknüpfung: Wenn Sie sie öffnen, öffnen Sie den echten Ordner.",
    ),
    (
        "Les fichiers n'existent qu'une fois. Si vous supprimez le vrai dossier, le lien ne marchera plus.",
        "Die Dateien gibt es nur einmal. Wenn Sie den echten Ordner löschen, funktioniert der Link nicht mehr.",
    ),
    ("Rangé dans {}", "Abgelegt in {}"),
    (
        "Et {} de plus dans la liste des liens",
        "Und {} weitere in der Liste der Links",
    ),
    (
        "Cliquez pour voir ce qu'il contient",
        "Klicken Sie, um den Inhalt zu sehen",
    ),
    ("Ouvrir dans l'Explorateur", "Im Explorer öffnen"),
    ("Copier le chemin", "Pfad kopieren"),
    ("Autres", "Andere"),
    ("Fichiers", "Dateien"),
    ("Forcer la suppression", "Löschen erzwingen"),
    (
        "Un déplacement a été interrompu la dernière fois. Ce dossier est de retour à sa place, au complet : {}.",
        "Das Verschieben wurde beim letzten Mal unterbrochen. Dieser Ordner ist vollständig zurück an seinem Platz: {}.",
    ),
    (
        "Une erreur interne a interrompu le déplacement.",
        "Ein interner Fehler hat das Verschieben unterbrochen.",
    ),
    (
        "Annulé : rien n'a bougé.",
        "Abgebrochen: Es wurde nichts verschoben.",
    ),
    (
        "C'est fait ! « {} » est sur le {}, et {} sont libérés. Vous le retrouvez au même endroit qu'avant.",
        "Fertig! „{}“ ist auf {}, und {} sind frei geworden. Sie finden den Ordner am selben Ort wie zuvor.",
    ),
    (
        "« {} » est de retour à sa place.",
        "„{}“ ist zurück an seinem Platz.",
    ),
    (
        "L'ancien dossier est effacé.",
        "Der alte Ordner ist gelöscht.",
    ),
    (
        "\n\nWindows n'a pas laissé effacer une partie de l'ancien dossier, devenu inutile : {}",
        "\n\nWindows hat einen Teil des alten, nun unnötigen Ordners nicht löschen lassen: {}",
    ),
    (
        "Un disque est plein ? Envoyez un gros dossier sur un autre, sans rien casser.",
        "Ist ein Laufwerk voll? Verschieben Sie einen großen Ordner auf ein anderes, ohne dass etwas kaputtgeht.",
    ),
    ("Il faut un second disque", "Ein zweites Laufwerk ist nötig"),
    (
        "Balai n'a trouvé qu'un seul disque interne sur ce PC. Les clés USB et les disques du réseau ne conviennent pas : une fois débranchés, vos logiciels ne trouveraient plus rien.",
        "Balai hat auf diesem PC nur ein internes Laufwerk gefunden. USB-Sticks und Netzlaufwerke sind nicht geeignet: Sobald sie getrennt sind, würden Ihre Programme nichts mehr finden.",
    ),
    (
        "Glissez ici le dossier à déplacer",
        "Ziehen Sie den zu verschiebenden Ordner hierher",
    ),
    (
        "Vos logiciels le retrouveront au même endroit. Vous pourrez revenir en arrière.",
        "Ihre Programme finden ihn am selben Ort wieder. Sie können es rückgängig machen.",
    ),
    ("Vos plus gros dossiers", "Ihre größten Ordner"),
    ("À déplacer : {}", "Zu verschieben: {}"),
    ("Déplacer ({})", "Verschieben ({})"),
    ("Choisir un autre dossier", "Anderen Ordner auswählen"),
    ("Où l'envoyer ?", "Wohin damit?"),
    (
        "Aucun autre disque interne ne convient.",
        "Kein anderes internes Laufwerk ist geeignet.",
    ),
    (
        "Il ira dans « {} ». À son ancienne place, un lien mènera vers lui.",
        "Er kommt nach „{}“. An seinem alten Platz führt ein Link zu ihm.",
    ),
    ("Déjà déplacés", "Bereits verschoben"),
    ("Remettre à sa place", "Zurückverschieben"),
    ("Finir d'effacer l'ancien", "Alten Ordner fertig löschen"),
    ("Introuvable", "Nicht gefunden"),
    ("Rangé dans « {} »", "Abgelegt in „{}“"),
    (
        "Le déplacement a réussi, mais l'ancien dossier prend encore de la place.",
        "Das Verschieben hat geklappt, aber der alte Ordner belegt noch Platz.",
    ),
    (
        "Il devrait être dans « {} ». Ce disque est-il bien branché ?",
        "Er müsste in „{}“ liegen. Ist dieses Laufwerk angeschlossen?",
    ),
    ("Déplacer « {} » ?", "„{}“ verschieben?"),
    (
        "Fermez d'abord les logiciels qui l'utilisent. L'original n'est effacé qu'une fois la copie vérifiée, et vous pourrez le remettre à sa place.\n\nSi ce PC a plusieurs comptes, les autres pourront peut-être ouvrir ce dossier.",
        "Schließen Sie zuerst die Programme, die ihn verwenden. Das Original wird erst gelöscht, wenn die Kopie überprüft ist, und Sie können den Ordner zurückverschieben.\n\nWenn dieser PC mehrere Konten hat, können die anderen diesen Ordner vielleicht öffnen.",
    ),
    ("Déplacer", "Verschieben"),
    ("Remettre « {} » à sa place ?", "„{}“ zurückverschieben?"),
    (
        "Il reviendra sur le {}, où il reprendra de la place. Fermez d'abord les logiciels qui l'utilisent.",
        "Er kommt zurück auf {} und belegt dort wieder Platz. Schließen Sie zuerst die Programme, die ihn verwenden.",
    ),
    ("{} libres", "{} frei"),
    ("Pas assez de place", "Nicht genug Platz"),
    ("disque {}", "Laufwerk {}"),
    ("Mises à jour", "Updates"),
    ("Vous avez la version {}.", "Sie haben Version {}."),
    (
        "À chaque lancement, le logiciel demande à GitHub le numéro de la dernière version. Rien n'est installé sans vous.",
        "Bei jedem Start fragt das Programm GitHub nach der Nummer der neuesten Version. Ohne Sie wird nichts installiert.",
    ),
    ("C'est la plus récente.", "Das ist die neueste Version."),
    ("La version {} est disponible.", "Version {} ist verfügbar."),
    ("Version {} disponible", "Version {} verfügbar"),
    (
        "Téléchargez l'installateur, puis lancez-le : il remplace votre version et garde vos réglages.",
        "Laden Sie das Installationsprogramm herunter, und starten Sie es: Es ersetzt Ihre Version und behält Ihre Einstellungen.",
    ),
    (
        "Impossible de vérifier. Êtes-vous connecté à Internet ?",
        "Prüfung nicht möglich. Sind Sie mit dem Internet verbunden?",
    ),
    ("Vérification…", "Wird geprüft…"),
    ("Ouvrir la page de téléchargement", "Downloadseite öffnen"),
    ("Vérifier les mises à jour", "Nach Updates suchen"),
    (
        "Vos choix sont gardés pour la prochaine fois.",
        "Ihre Auswahl bleibt für das nächste Mal gespeichert.",
    ),
    ("Comme Windows", "Wie Windows"),
    ("Langue", "Sprache"),
    ("Sombres", "Dunkel"),
    ("Claires", "Hell"),
    ("Petit", "Klein"),
    ("Grand", "Groß"),
    ("Très grand", "Sehr groß"),
    ("Taille du texte", "Textgröße"),
    (
        "Pour les connaisseurs. Le logiciel ajoute alors :\n•  Nettoyer : fichiers techniques de Windows et caches de développement\n•  Espace utilisé : alertes réglables, liste des dossiers, fichiers de logiciels\n•  Fichiers en double : taille minimale, copie à garder, fichiers de logiciels\n•  Désinstaller : composants utiles à d'autres logiciels\nVous n'en avez pas besoin pour un usage courant.",
        "Für erfahrene Benutzer. Das Programm zeigt dann zusätzlich:\n•  Bereinigen: technische Windows-Dateien und Entwicklungs-Caches\n•  Speicherbelegung: einstellbare Warnungen, Ordnerliste, Programmdateien\n•  Doppelte Dateien: Mindestgröße, zu behaltende Kopie, Programmdateien\n•  Deinstallieren: Komponenten, die andere Programme brauchen\nFür den normalen Gebrauch brauchen Sie das nicht.",
    ),
    ("Désactivé", "Deaktiviert"),
    ("Activé", "Aktiviert"),
    ("Mode avancé", "Erweiterter Modus"),
    ("Clic droit de Windows", "Windows-Rechtsklickmenü"),
    (
        "Ajoute « Supprimer avec Balai » au clic droit sur un fichier ou un dossier. Sous Windows 11, il se trouve dans « Afficher plus d'options ».",
        "Fügt beim Rechtsklick auf eine Datei oder einen Ordner „Mit Balai löschen“ hinzu. Unter Windows 11 finden Sie es unter „Weitere Optionen anzeigen“.",
    ),
    ("Sans", "Ohne"),
    ("Avec", "Mit"),
    ("Supprimer avec Balai", "Mit Balai löschen"),
    ("Sauvegardes", "Sicherungen"),
    (
        "Avant de modifier le registre, le logiciel garde une copie de ce qu'il retire. Double-cliquez sur une sauvegarde pour tout remettre.",
        "Bevor das Programm die Registrierung ändert, bewahrt es eine Kopie von allem auf, was es entfernt. Doppelklicken Sie auf eine Sicherung, um alles wiederherzustellen.",
    ),
    ("Aucune sauvegarde pour l'instant.", "Noch keine Sicherung."),
    ("Analyses passées", "Frühere Analysen"),
    (
        "Pour montrer ce qui a grossi, le logiciel retient le nom et la taille de vos dossiers, sur ce PC uniquement.",
        "Um zu zeigen, was gewachsen ist, merkt sich das Programm Namen und Größe Ihrer Ordner, nur auf diesem PC.",
    ),
    ("Oublier les analyses passées", "Frühere Analysen vergessen"),
    ("À propos", "Info"),
    ("Balai, version {}", "Balai, Version {}"),
    (
        "Tout se passe sur votre PC. Le logiciel ne va sur Internet que pour demander à GitHub s'il existe une version plus récente, et ne dit rien de vos fichiers.",
        "Alles geschieht auf Ihrem PC. Das Programm geht nur ins Internet, um GitHub zu fragen, ob es eine neuere Version gibt, und verrät nichts über Ihre Dateien.",
    ),
    (
        "Police Inter, libre, sous licence SIL Open Font License.",
        "Schriftart Inter, frei, unter der SIL Open Font License.",
    ),
    (
        "Aucun logiciel ne démarre avec votre PC",
        "Kein Programm startet mit Ihrem PC",
    ),
    (
        "1 logiciel démarre avec votre PC",
        "1 Programm startet mit Ihrem PC",
    ),
    (
        "{} logiciels démarrent avec votre PC",
        "{} Programme starten mit Ihrem PC",
    ),
    (
        "Moins il y en a, plus votre PC s'allume vite.",
        "Je weniger es sind, desto schneller startet Ihr PC.",
    ),
    (
        "Ces logiciels s'ouvrent tout seuls quand vous allumez votre PC.",
        "Diese Programme öffnen sich von selbst, wenn Sie Ihren PC einschalten.",
    ),
    (
        "Décochez ceux dont vous n'avez pas besoin tout de suite. Ils restent installés, et vous pouvez les recocher à tout moment.",
        "Deaktivieren Sie die Programme, die Sie nicht sofort brauchen. Sie bleiben installiert, und Sie können sie jederzeit wieder aktivieren.",
    ),
    ("{} au démarrage", "{} im Autostart"),
    (
        "Pour régler aussi ceux communs à tous les comptes",
        "Um auch die Programme zu ändern, die für alle Konten gelten",
    ),
    (
        "À ne pas changer, ou réservé à l'administrateur",
        "Nicht ändern oder Administratoren vorbehalten",
    ),
    (
        "Protège votre PC : à laisser activé.",
        "Schützt Ihren PC: aktiviert lassen.",
    ),
    (
        "Commun à tous les comptes : réservé à l'administrateur.",
        "Gilt für alle Konten: Administratoren vorbehalten.",
    ),
    (
        "Programme introuvable : désinstallé, ou abîmé. Cette ligne est sans effet.",
        "Programm nicht gefunden: deinstalliert oder beschädigt. Dieser Eintrag hat keine Wirkung.",
    ),
    ("S'ouvre tout seul", "Öffnet sich von selbst"),
    (
        "{} s'ouvrira de nouveau avec Windows.",
        "{} öffnet sich wieder mit Windows.",
    ),
    (
        "{} ne s'ouvrira plus tout seul. Vous pouvez toujours l'ouvrir vous-même.",
        "{} öffnet sich nicht mehr von selbst. Sie können es weiterhin selbst öffnen.",
    ),
    (
        "Windows a refusé de modifier le réglage de {}.",
        "Windows hat die Änderung der Einstellung für {} verweigert.",
    ),
    (
        "{} est désinstallé, sans aucun reste.",
        "{} ist restlos deinstalliert.",
    ),
    (
        "{} est encore installé. Si vous avez annulé, c'est normal. Sinon, recommencez quand son désinstalleur a terminé.",
        "{} ist noch installiert. Wenn Sie abgebrochen haben, ist das normal. Versuchen Sie es andernfalls erneut, sobald das Deinstallationsprogramm fertig ist.",
    ),
    (
        "Windows a refusé de retirer {}. Fermez l'application, puis recommencez.",
        "Windows hat das Entfernen von {} verweigert. Schließen Sie die App, und versuchen Sie es erneut.",
    ),
    (
        "Le désinstalleur de {} ne s'est pas ouvert : autorisation refusée, ou fichier abîmé.",
        "Das Deinstallationsprogramm von {} wurde nicht geöffnet: Berechtigung verweigert oder Datei beschädigt.",
    ),
    (
        "Retirer sans son désinstalleur",
        "Ohne Deinstallationsprogramm entfernen",
    ),
    (
        "Si son désinstalleur ne marche pas, je peux retirer le logiciel moi-même",
        "Wenn das Deinstallationsprogramm nicht funktioniert, kann Balai das Programm selbst entfernen",
    ),
    (
        "Lecture de vos logiciels…",
        "Ihre Programme werden gelesen…",
    ),
    ("Il reste des traces de {}", "Es gibt noch Spuren von {}"),
    (
        "Les fichiers iront à la Corbeille, et les lignes du registre seront sauvegardées.",
        "Die Dateien kommen in den Papierkorb, und die Registrierungseinträge werden gesichert.",
    ),
    ("Nettoyer les restes", "Reste bereinigen"),
    ("Laisser tel quel", "So lassen"),
    (
        "Encore ouvert : {}. Fermez-le, puis cliquez à nouveau sur « Nettoyer les restes ».",
        "Noch geöffnet: {}. Schließen Sie alles, und klicken Sie dann erneut auf „Reste bereinigen“.",
    ),
    ("Rechercher un logiciel", "Programm suchen"),
    ("Trier par", "Sortieren nach"),
    ("Nom", "Name"),
    (" · non affiché : {}", " · nicht angezeigt: {}"),
    (
        "Ils servent à d'autres logiciels. Le mode avancé, dans les options, les montre.",
        "Andere Programme brauchen sie. Der erweiterte Modus in den Optionen zeigt sie an.",
    ),
    (
        "À n'utiliser que si son désinstalleur ne marche pas : lui seul connaît tous ses composants.\n\nJe cherche moi-même ses fichiers et ses traces, et je vous les montre avant de retirer quoi que ce soit.",
        "Nur verwenden, wenn das Deinstallationsprogramm nicht funktioniert: Nur dieses kennt alle Komponenten des Programms.\n\nBalai sucht selbst nach Dateien und Spuren und zeigt sie Ihnen, bevor etwas entfernt wird.",
    ),
    (
        "1. Le désinstalleur du logiciel s'ouvre : suivez ses étapes.\n2. Je cherche ensuite ce qu'il a oublié, et je vous le montre avant de retirer quoi que ce soit.",
        "1. Das Deinstallationsprogramm öffnet sich: Folgen Sie den Schritten.\n2. Danach sucht Balai, was vergessen wurde, und zeigt es Ihnen, bevor etwas entfernt wird.",
    ),
    (
        "Windows retire l'application et tout ce qu'elle garde pour elle : réglages, parties sauvegardées, notes… Ces données n'iront pas à la Corbeille.",
        "Windows entfernt die App und alles, was sie für sich speichert: Einstellungen, Spielstände, Notizen… Diese Daten kommen nicht in den Papierkorb.",
    ),
    (
        "\n\nVous pourrez réinstaller l'application depuis le Microsoft Store, mais sans ces données, sauf si elle les garde aussi en ligne.",
        "\n\nSie können die App aus dem Microsoft Store neu installieren, aber ohne diese Daten, außer wenn die App sie auch online speichert.",
    ),
    (
        "Son désinstalleur a disparu. Je cherche moi-même ses fichiers et ses traces, et je vous les montre avant de retirer quoi que ce soit.",
        "Das Deinstallationsprogramm ist verschwunden. Balai sucht selbst nach Dateien und Spuren und zeigt sie Ihnen, bevor etwas entfernt wird.",
    ),
    (
        "\n\nAttention : d'autres logiciels, ou votre matériel, peuvent en avoir besoin pour fonctionner.",
        "\n\nAchtung: Andere Programme oder Ihre Hardware brauchen es möglicherweise, um zu funktionieren.",
    ),
    (
        "Retirer {} sans son désinstalleur ?",
        "{} ohne Deinstallationsprogramm entfernen?",
    ),
    ("Désinstaller {} ?", "{} deinstallieren?"),
    ("Continuer", "Weiter"),
    ("Désinstallation de {}…", "{} wird deinstalliert…"),
    (
        "Windows s'en occupe. Il n'y a rien à faire.",
        "Windows kümmert sich darum. Sie müssen nichts tun.",
    ),
    (
        "Suivez les étapes de sa fenêtre. Elle est peut-être derrière celle-ci.",
        "Folgen Sie den Schritten im Fenster des Deinstallationsprogramms. Es liegt vielleicht hinter diesem hier.",
    ),
    ("J'ai terminé", "Ich bin fertig"),
    (
        "À utiliser si cette page ne détecte pas la fin toute seule",
        "Verwenden Sie dies, wenn diese Seite das Ende nicht von selbst erkennt",
    ),
    (
        "Relance d'abord le logiciel en administrateur",
        "Startet das Programm zuerst als Administrator neu",
    ),
    ("Désinstalleur perdu", "Deinstallationsprogramm fehlt"),
    ("Composant", "Komponente"),
    ("Pilotes", "Treiber"),
    (
        "Arrêtez un appareil dont vous ne vous servez pas, sans rien désinstaller.",
        "Schalten Sie ein Gerät ab, das Sie nicht benutzen, ohne etwas zu deinstallieren.",
    ),
    (
        "Un appareil désactivé ne se lance plus, même après un redémarrage. Vous pouvez le réactiver à tout moment.",
        "Ein deaktiviertes Gerät startet nicht mehr, auch nicht nach einem Neustart. Sie können es jederzeit wieder aktivieren.",
    ),
    (
        "Pour désactiver un appareil, Windows demande les droits d'administrateur.",
        "Um ein Gerät zu deaktivieren, verlangt Windows Administratorrechte.",
    ),
    (
        "Montrer aussi les pilotes fournis par Windows",
        "Auch Treiber anzeigen, die mit Windows geliefert werden",
    ),
    ("Changement en cours…", "Wird geändert…"),
    ("Lecture des appareils…", "Geräte werden gelesen…"),
    ("Aucun appareil à montrer.", "Keine Geräte anzuzeigen."),
    ("Tout réactiver", "Alle wieder aktivieren"),
    (
        "Remet en marche tout ce que Balai a désactivé",
        "Aktiviert alles wieder, was Balai deaktiviert hat",
    ),
    ("{} est de nouveau en marche.", "{} ist wieder aktiv."),
    (
        "{} est désactivé. Vous pouvez le réactiver ici à tout moment.",
        "{} ist deaktiviert. Sie können es hier jederzeit wieder aktivieren.",
    ),
    (
        "Le changement de {} se fera au prochain redémarrage du PC.",
        "Die Änderung an {} wird beim nächsten Neustart des PCs wirksam.",
    ),
    (
        "Windows a refusé de changer {}.",
        "Windows hat die Änderung an {} verweigert.",
    ),
    (
        "Certains appareils n'ont pas pu être réactivés : ils sont peut-être débranchés.",
        "Einige Geräte konnten nicht wieder aktiviert werden: Vielleicht sind sie nicht angeschlossen.",
    ),
    (
        "Certains changements se feront au prochain redémarrage du PC.",
        "Einige Änderungen werden beim nächsten Neustart des PCs wirksam.",
    ),
    (
        "Tout ce que Balai avait désactivé est de nouveau en marche.",
        "Alles, was Balai deaktiviert hatte, ist wieder aktiv.",
    ),
    (
        "Vous pourrez le réactiver ici à tout moment.",
        "Sie können es hier jederzeit wieder aktivieren.",
    ),
    ("Désactiver {} ?", "{} deaktivieren?"),
    ("Désactiver", "Deaktivieren"),
    ("Ajoutés par des logiciels", "Von Programmen hinzugefügt"),
    ("Matériel", "Hardware"),
    ("Débranchés en ce moment", "Derzeit nicht angeschlossen"),
    ("Son", "Audio"),
    ("Caméra", "Kamera"),
    ("Bluetooth", "Bluetooth"),
    ("Lecteur d'empreintes", "Fingerabdruckleser"),
    ("Carte réseau virtuelle", "Virtueller Netzwerkadapter"),
    ("Réseau", "Netzwerk"),
    ("Capteur", "Sensor"),
    ("Téléphone ou appareil photo", "Telefon oder Kamera"),
    ("Imprimante", "Drucker"),
    ("Appareil", "Gerät"),
    (
        "Le son ne passera plus par cet appareil.",
        "Über dieses Gerät wird kein Ton mehr laufen.",
    ),
    (
        "Plus aucune appli ne pourra se servir de cette caméra.",
        "Keine App kann diese Kamera mehr verwenden.",
    ),
    (
        "Les claviers, souris et casques Bluetooth ne marcheront plus.",
        "Bluetooth-Tastaturen, -Mäuse und -Headsets funktionieren dann nicht mehr.",
    ),
    (
        "Il faudra vous connecter avec votre code ou votre mot de passe.",
        "Sie müssen sich dann mit Ihrer PIN oder Ihrem Kennwort anmelden.",
    ),
    (
        "Ce qui passe par cette carte réseau sera coupé, par exemple un VPN.",
        "Alles, was über diesen Netzwerkadapter läuft, wird getrennt, zum Beispiel ein VPN.",
    ),
    (
        "Ce qui se sert de cet appareil ne marchera plus.",
        "Alles, was dieses Gerät nutzt, funktioniert dann nicht mehr.",
    ),
    (
        "Votre PC en a besoin : à laisser en marche.",
        "Ihr PC braucht es: aktiviert lassen.",
    ),
    (
        "Windows ne permet pas d'arrêter cet appareil.",
        "Windows erlaubt nicht, dieses Gerät abzuschalten.",
    ),
    (
        "Débranché : branchez-le pour le régler.",
        "Nicht angeschlossen: Schließen Sie es an, um es einzustellen.",
    ),
    ("Désactivé par Balai", "Von Balai deaktiviert"),
    ("En marche", "Aktiv"),
    ("Rechercher un appareil", "Gerät suchen"),
    (
        "Aucun appareil ne correspond à « {} ».",
        "Kein Gerät passt zu „{}“.",
    ),
    (
        "Montrer les appareils cachés",
        "Ausgeblendete Geräte anzeigen",
    ),
    (
        "Comme « Afficher les périphériques cachés » du Gestionnaire de périphériques",
        "Wie „Ausgeblendete Geräte anzeigen“ im Geräte-Manager",
    ),
    (
        "Problème signalé par Windows",
        "Von Windows gemeldetes Problem",
    ),
    (
        "Windows n'a pas trouvé de pilote pour cet appareil.",
        "Windows hat keinen Treiber für dieses Gerät gefunden.",
    ),
    (
        "Redémarrez le PC pour finir le changement.",
        "Starten Sie den PC neu, um die Änderung abzuschließen.",
    ),
    (
        "Le pilote doit être réinstallé.",
        "Der Treiber muss neu installiert werden.",
    ),
    (
        "Le pilote est absent ou abîmé.",
        "Der Treiber fehlt oder ist beschädigt.",
    ),
    (
        "L'appareil ne peut pas démarrer.",
        "Das Gerät kann nicht starten.",
    ),
    (
        "Pas assez de ressources libres pour cet appareil.",
        "Nicht genügend freie Ressourcen für dieses Gerät.",
    ),
    (
        "Sa configuration dans le registre est abîmée.",
        "Seine Einstellungen in der Registrierung sind beschädigt.",
    ),
    (
        "Il ne fonctionne pas correctement.",
        "Es funktioniert nicht richtig.",
    ),
    (
        "Windows l'a arrêté après un problème signalé par l'appareil.",
        "Windows hat es angehalten, nachdem das Gerät ein Problem gemeldet hat.",
    ),
    (
        "Son pilote a été bloqué, car il pose problème avec Windows.",
        "Sein Treiber wurde blockiert, weil er Probleme mit Windows verursacht.",
    ),
    (
        "Windows ne peut pas vérifier la signature de son pilote.",
        "Windows kann die Signatur seines Treibers nicht überprüfen.",
    ),
    (
        "Windows signale un problème.",
        "Windows meldet ein Problem.",
    ),
    ("{} (code {})", "{} (Code {})"),
    ("Débranché", "Nicht angeschlossen"),
    ("Arrêté", "Angehalten"),
    ("Pilote manquant", "Treiber fehlt"),
    ("Redémarrage nécessaire", "Neustart erforderlich"),
    ("Problème", "Problem"),
    ("Pilote {}, du {}", "Treiber {} vom {}"),
    ("Pilote {}", "Treiber {}"),
    ("{0}/{1}/{2}", "{0}.{1}.{2}"),
    ("installé le {}", "installiert am {}"),
    (
        "Votre clavier, votre souris ou un disque passe par cet appareil : à laisser en marche.",
        "Ihre Tastatur, Ihre Maus oder ein Laufwerk hängt an diesem Gerät: aktiviert lassen.",
    ),
    (
        "Attention : Balai déconseille d'arrêter cet appareil. Si votre clavier, votre souris ou votre écran cesse de marcher, vous ne pourrez peut-être plus vous en servir pour le réactiver.",
        "Achtung: Balai rät davon ab, dieses Gerät abzuschalten. Wenn Ihre Tastatur, Ihre Maus oder Ihr Bildschirm nicht mehr funktioniert, können Sie es damit vielleicht nicht wieder aktivieren.",
    ),
];

pub const NOUNS: &[(&str, &[&str])] = &[
    ("fichier", &["{} Datei", "{} Dateien"]),
    ("dossier", &["{} Ordner", "{} Ordner"]),
    ("lien", &["{} Link", "{} Links"]),
    ("autre", &["{} weitere", "{} weitere"]),
    ("copie", &["{} Kopie", "{} Kopien"]),
    ("logiciel", &["{} Programm", "{} Programme"]),
    ("composant", &["{} Komponente", "{} Komponenten"]),
    ("ligne", &["{} Eintrag", "{} Einträge"]),
    ("raccourci", &["{} Verknüpfung", "{} Verknüpfungen"]),
    ("programme", &["{} Programm", "{} Programme"]),
    ("jour", &["{} Tag", "{} Tage"]),
    ("mois", &["{} Monat", "{} Monate"]),
    ("an", &["{} Jahr", "{} Jahre"]),
];
