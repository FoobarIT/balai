//! Traductions italiennes : texte français, puis texte italien.

pub const TEXTS: &[(&str, &str)] = &[
    ("Accueil", "Home"),
    ("Espace", "Spazio"),
    ("Nettoyer", "Pulisci"),
    ("Espace utilisé", "Spazio utilizzato"),
    ("Carte", "Mappa"),
    ("Fichiers en double", "File duplicati"),
    ("Déplacer un dossier", "Sposta una cartella"),
    ("Logiciels", "App"),
    ("Désinstaller", "Disinstalla"),
    ("Démarrage du PC", "App di avvio"),
    ("Outils", "Strumenti"),
    ("Santé des disques", "Salute dei dischi"),
    ("Forcer une suppression", "Forza eliminazione"),
    ("Options", "Impostazioni"),
    (
        "Retire un logiciel, puis cherche tout ce qu'il a oublié derrière lui.",
        "Rimuove un'app, poi cerca tutto ciò che ha lasciato sul PC.",
    ),
    ("Logiciels installés", "App installate"),
    ("Logiciels mal désinstallés", "App disinstallate male"),
    (
        "Recherche des fichiers inutiles…",
        "Ricerca dei file inutili…",
    ),
    (
        "Recherche des fichiers en double…",
        "Ricerca dei file duplicati…",
    ),
    ("Trier", "Riordina"),
    (
        "Mesure de l'espace utilisé…",
        "Misurazione dello spazio utilizzato…",
    ),
    ("Voir", "Mostra"),
    (
        "Lecture de l'état des disques…",
        "Lettura dello stato dei dischi…",
    ),
    ("Choisir", "Scegli"),
    (
        "Recherche des logiciels mal désinstallés…",
        "Ricerca delle app disinstallate male…",
    ),
    ("Voir la liste", "Mostra l'elenco"),
    ("Voir ce disque", "Mostra questo disco"),
    (
        "Dépendances JavaScript : se régénèrent avec npm install.",
        "Dipendenze JavaScript: si rigenerano con npm install.",
    ),
    (
        "Probablement une compilation Rust : se nettoie avec cargo clean.",
        "Probabilmente una compilazione Rust: si pulisce con cargo clean.",
    ),
    (
        "Souvent des installateurs oubliés.",
        "Spesso programmi di installazione dimenticati.",
    ),
    (
        "Composants de Windows : ne pas supprimer à la main.",
        "Componenti di Windows: non eliminare manualmente.",
    ),
    (
        "Cache de Windows Update : voir la page Nettoyer.",
        "Cache di Windows Update: vedi la pagina Pulisci.",
    ),
    (
        "Peut servir aux désinstallations : ne pas supprimer à la main.",
        "Può servire per le disinstallazioni: non eliminare manualmente.",
    ),
    (
        "Fichiers temporaires : voir la page Nettoyer.",
        "File temporanei: vedi la pagina Pulisci.",
    ),
    (
        "Cache : généralement recréé automatiquement.",
        "Cache: di solito si ricrea automaticamente.",
    ),
    (
        "Probablement des jeux : à désinstaller depuis leur lanceur.",
        "Probabilmente giochi: disinstallali dal loro launcher.",
    ),
    (
        "Historique Git : contient vos versions, ne pas supprimer.",
        "Cronologia Git: contiene le tue versioni, non eliminare.",
    ),
    (
        "Recherche du logiciel responsable",
        "Ricerca dell'app responsabile",
    ),
    ("Fermeture des logiciels", "Chiusura delle app"),
    (
        "Fichiers temporaires d'Internet",
        "File temporanei Internet",
    ),
    ("Restes de vos logiciels", "Residui delle tue app"),
    (
        "Fichiers temporaires oubliés depuis plus d'un jour.",
        "File temporanei dimenticati da più di un giorno.",
    ),
    (
        "Chrome, Edge, Firefox… Vos mots de passe, favoris et historique sont conservés.",
        "Chrome, Edge, Firefox… Password, preferiti e cronologia vengono conservati.",
    ),
    ("Rapports de plantage", "Segnalazioni di arresto anomalo"),
    (
        "Notes techniques écrites quand un logiciel s'est arrêté brutalement.",
        "Note tecniche scritte quando un'app si è chiusa all'improvviso.",
    ),
    ("Corbeille", "Cestino"),
    (
        "Ce que vous avez déjà jeté. Vous ne pourrez plus le récupérer.",
        "Ciò che hai già buttato. Non potrai più recuperarlo.",
    ),
    (
        "Dossiers « Temp » de vos disques",
        "Cartelle «Temp» dei tuoi dischi",
    ),
    (
        "Fichiers de plus d'un mois. Vérifiez que vous n'y rangez rien vous-même.",
        "File più vecchi di un mese. Controlla di non tenerci nulla di tuo.",
    ),
    ("Cache des miniatures", "Cache delle anteprime"),
    (
        "Aperçus de l'Explorateur, recréés à la demande.",
        "Anteprime di Esplora file, ricreate quando servono.",
    ),
    ("Fichiers graphiques des jeux", "File grafici dei giochi"),
    (
        "Recréés tout seuls. Vos jeux peuvent être plus lents au premier lancement.",
        "Si ricreano da soli. I giochi possono essere più lenti al primo avvio.",
    ),
    ("Caches de développement", "Cache di sviluppo"),
    (
        "npm, pip et cargo. Les paquets seront retéléchargés au besoin.",
        "npm, pip e cargo. I pacchetti verranno riscaricati se necessario.",
    ),
    ("Temporaires de Windows", "File temporanei di Windows"),
    (
        "Contenu de Windows\\Temp datant de plus de 24 h.",
        "Contenuto di Windows\\Temp più vecchio di 24 ore.",
    ),
    (
        "Téléchargements de Windows Update",
        "Download di Windows Update",
    ),
    (
        "Mises à jour déjà téléchargées. À éviter pendant une mise à jour.",
        "Aggiornamenti già scaricati. Da evitare durante un aggiornamento.",
    ),
    ("Recherche approfondie", "Ricerca approfondita"),
    (
        "Le disque annonce lui-même qu'il risque de tomber en panne.",
        "Il disco stesso segnala che rischia di guastarsi.",
    ),
    (
        "Il n'accepte plus aucune écriture, pour protéger ce qu'il contient.",
        "Non accetta più alcuna scrittura, per proteggere ciò che contiene.",
    ),
    (
        "Sa mémoire de secours, qui remplace les zones usées, est presque épuisée.",
        "La sua memoria di riserva, che sostituisce le zone usurate, è quasi esaurita.",
    ),
    (
        "Certaines zones sont abîmées, ou n'ont pas pu être relues.",
        "Alcune zone sono danneggiate o non è stato possibile rileggerle.",
    ),
    (
        "Il arrive au bout de la durée de vie prévue par son fabricant.",
        "Sta arrivando alla fine della durata prevista dal produttore.",
    ),
    (
        "Il est très chaud en ce moment : vérifiez que l'air circule bien.",
        "È molto caldo in questo momento: verifica che l'aria circoli bene.",
    ),
    ("SSD (sans pièce mobile)", "SSD (senza parti mobili)"),
    ("Carte mémoire", "Scheda di memoria"),
    ("Disque virtuel", "Disco virtuale"),
    (
        "Clé USB ou carte mémoire",
        "Chiavetta USB o scheda di memoria",
    ),
    ("Disque dur (à plateaux)", "Disco rigido (a piatti)"),
    ("Non précisé", "Non specificato"),
    ("Recherche des fichiers", "Ricerca dei file"),
    ("Première comparaison", "Primo confronto"),
    ("Comparaison du contenu", "Confronto del contenuto"),
    (
        "Recherche des logiciels mal désinstallés",
        "Ricerca delle app disinstallate male",
    ),
    (
        "Ce dossier a changé pendant la copie. Rien n'a été déplacé : réessayez.",
        "Questa cartella è cambiata durante la copia. Non è stato spostato nulla: riprova.",
    ),
    (
        "Un logiciel utilise ce dossier. Fermez-le, ainsi que les fenêtres ouvertes sur ce dossier, puis réessayez. Rien n'a été déplacé.",
        "Un'app sta usando questa cartella. Chiudila, insieme alle finestre aperte su questa cartella, poi riprova. Non è stato spostato nulla.",
    ),
    (
        "Un fichier n'a pas pu être copié. Rien n'a été déplacé.",
        "Non è stato possibile copiare un file. Non è stato spostato nulla.",
    ),
    (
        "Windows a refusé de créer le lien. Rien n'a été déplacé.",
        "Windows ha rifiutato di creare il link. Non è stato spostato nulla.",
    ),
    (
        "Ce dossier n'existe plus, ou Windows en refuse l'accès.",
        "Questa cartella non esiste più, oppure Windows ne nega l'accesso.",
    ),
    (
        "Ce dossier est déjà un lien vers un autre endroit.",
        "Questa cartella è già un link verso un'altra posizione.",
    ),
    (
        "C'est un fichier : choisissez le dossier qui le contient.",
        "È un file: scegli la cartella che lo contiene.",
    ),
    (
        "Windows ou un logiciel installé gère ce dossier. Pour un jeu, utilisez plutôt le déplacement prévu dans Steam, Epic Games ou l'appli Xbox.",
        "Questa cartella è gestita da Windows o da un'app installata. Per un gioco, usa piuttosto lo spostamento previsto in Steam, Epic Games o nell'app Xbox.",
    ),
    (
        "Ce dossier est trop important pour être déplacé. Choisissez plutôt un dossier qui s'y trouve.",
        "Questa cartella è troppo importante per essere spostata. Scegli piuttosto una cartella al suo interno.",
    ),
    (
        "Ce dossier contient les réglages d'un logiciel, qui pourrait ne plus marcher.",
        "Questa cartella contiene le impostazioni di un'app, che potrebbe non funzionare più.",
    ),
    (
        "OneDrive surveille ce dossier : le déplacer le retirerait du nuage.",
        "OneDrive sorveglia questa cartella: spostandola verrebbe rimossa dal cloud.",
    ),
    ("Mesure du dossier", "Misurazione della cartella"),
    (
        "Windows refuse de lire une partie de ce dossier : il ne peut pas être déplacé.",
        "Windows nega la lettura di una parte di questa cartella: non può essere spostata.",
    ),
    (
        "Ce dossier contient des liens vers d'autres endroits : ils ne survivraient pas au déplacement.",
        "Questa cartella contiene link verso altre posizioni: non sopravvivrebbero allo spostamento.",
    ),
    (
        "Ce dossier contient des fichiers qui sont seulement en ligne.",
        "Questa cartella contiene file che sono solo online.",
    ),
    ("Copie des fichiers", "Copia dei file"),
    ("Vérification de la copie", "Verifica della copia"),
    ("Libération de la place", "Liberazione dello spazio"),
    (
        "Un autre déplacement est en cours. Attendez qu'il finisse.",
        "È in corso un altro spostamento. Attendi che finisca.",
    ),
    (
        "Balai a déjà déplacé ce dossier ici. Remettez-le d'abord à sa place.",
        "Balai ha già spostato qui questa cartella. Prima rimettila al suo posto.",
    ),
    ("Mise en place du lien", "Creazione del link"),
    (
        "Windows a interrompu le déplacement. Vos fichiers sont intacts : rouvrez Balai pour les remettre à leur place.",
        "Windows ha interrotto lo spostamento. I tuoi file sono intatti: riapri Balai per rimetterli al loro posto.",
    ),
    (
        "Il n'y a pas assez de place sur le disque d'origine.",
        "Non c'è abbastanza spazio sul disco di origine.",
    ),
    (
        "Mise en place du dossier",
        "Ripristino della cartella al suo posto",
    ),
    ("Tous mes disques", "Tutti i miei dischi"),
    ("Dossier personnel", "Cartella personale"),
    ("Disque ", "Disco "),
    ("Autres fichiers", "Altri file"),
    (
        "Fichiers rangés ailleurs, et réserves que Windows garde pour fonctionner.",
        "File che si trovano altrove e spazio che Windows riserva per funzionare.",
    ),
    (
        "Tout ce qui n'entre pas dans les autres lignes.",
        "Tutto ciò che non rientra nelle altre righe.",
    ),
    (
        "Souvent rempli de fichiers oubliés : un bon endroit où trier.",
        "Spesso piena di file dimenticati: un buon posto da riordinare.",
    ),
    (
        "Vos fichiers personnels. À vous de choisir ce que vous gardez.",
        "I tuoi file personali. Sta a te scegliere cosa conservare.",
    ),
    ("Logiciels et jeux", "App e giochi"),
    (
        "Pour gagner de la place, désinstallez ceux que vous n'utilisez plus.",
        "Per guadagnare spazio, disinstalla quelli che non usi più.",
    ),
    ("Données de vos logiciels", "Dati delle tue app"),
    (
        "Réglages et fichiers de travail de vos logiciels. La page Nettoyer enlève ce qui est inutile.",
        "Impostazioni e file di lavoro delle tue app. La pagina Pulisci rimuove ciò che è inutile.",
    ),
    ("Windows", "Windows"),
    (
        "Indispensable au fonctionnement du PC. N'y touchez pas.",
        "Indispensabile per il funzionamento del PC. Non toccare nulla.",
    ),
    (
        "Tout ce que contient ce disque. La page Carte montre le détail.",
        "Tutto ciò che contiene questo disco. La pagina Mappa mostra i dettagli.",
    ),
    ("Analyse des dossiers", "Analisi delle cartelle"),
    ("Sécurité Windows", "Sicurezza di Windows"),
    ("Désinstallation en cours", "Disinstallazione in corso"),
    (
        "Désinstallation par Windows",
        "Disinstallazione da parte di Windows",
    ),
    ("Préparation", "Preparazione"),
    ("moins de 24 h", "meno di 24 h"),
    ("il y a {} min", "{} min fa"),
    ("il y a {} h", "{} h fa"),
    ("il y a {}", "{} fa"),
    (
        "Un disque entier ne se supprime pas.",
        "Un intero disco non si può eliminare.",
    ),
    (
        "Balai se trouve à cet endroit.",
        "Balai si trova in questa posizione.",
    ),
    (
        "Windows en a besoin : Balai ne le supprime pas.",
        "È necessario a Windows: Balai non lo elimina.",
    ),
    (
        "C'est le dossier personnel d'un utilisateur de ce PC.",
        "È la cartella personale di un utente di questo PC.",
    ),
    ("Envoi à la Corbeille", "Spostamento nel Cestino"),
    ("Bureau", "Desktop"),
    ("Documents", "Documenti"),
    ("Images", "Immagini"),
    ("Vidéos", "Video"),
    ("Musique", "Musica"),
    ("Téléchargements", "Download"),
    ("Rien n'est coché", "Nessuna selezione"),
    ("Coché : {}", "Selezione: {}"),
    ("Lâchez-le ici.", "Rilascia qui."),
    ("Autre dossier…", "Altra cartella…"),
    ("{} sur {}", "{} di {}"),
    ("Arrêt en cours…", "Interruzione in corso…"),
    ("Annuler", "Annulla"),
    (
        "Fichier nécessaire à Windows ou à un logiciel",
        "File necessario a Windows o a un'app",
    ),
    (
        "Une erreur interne a interrompu la recherche.",
        "Un errore interno ha interrotto la ricerca.",
    ),
    (
        "Windows n'a pas laissé arrêter « {} ». Il faut peut-être des droits d'administrateur.",
        "Windows non ha permesso di arrestare «{}». Potrebbero servire i diritti di amministratore.",
    ),
    (
        "Windows refuse toujours. Redémarrez le PC, puis réessayez ici avant d'ouvrir autre chose.",
        "Windows continua a rifiutare. Riavvia il PC, poi riprova qui prima di aprire altro.",
    ),
    (
        "C'est fait ! « {} » est dans la Corbeille.",
        "Fatto! «{}» è nel Cestino.",
    ),
    (
        "C'est fait ! « {} » est supprimé.",
        "Fatto! «{}»: eliminazione completata.",
    ),
    (
        "Pas encore supprimé : il reste un logiciel ouvert. Fermez-le, ou forcez son arrêt ci-dessous.",
        "Non ancora eliminato: c'è ancora un'app aperta. Chiudila o forzane l'arresto qui sotto.",
    ),
    (
        "Windows refuse de supprimer un fichier ou un dossier ? Balai ferme ce qui le bloque, puis le supprime.",
        "Windows rifiuta di eliminare un file o una cartella? Balai chiude ciò che lo blocca, poi lo elimina.",
    ),
    ("À traiter ensuite : {}", "Da gestire dopo: {}"),
    ("Passer au suivant", "Passa al successivo"),
    ("Utilisé par : {}", "Utilizzato da: {}"),
    ("Relancer en administrateur", "Riavvia come amministratore"),
    (
        "« {} » ira dans la Corbeille de Windows : vous pourrez le récupérer en cas d'erreur.",
        "«{}» andrà nel Cestino di Windows: potrai recuperarlo in caso di errore.",
    ),
    (
        "« {} » n'est pas sur un disque interne : il peut être supprimé définitivement, sans passer par la Corbeille.",
        "«{}» non si trova su un disco interno: potrebbe essere eliminato definitivamente, senza passare dal Cestino.",
    ),
    (
        "\n\nAvant, Balai demandera à ces logiciels de se fermer : {}. Enregistrez votre travail.",
        "\n\nPrima, Balai chiederà a queste app di chiudersi: {}. Salva il tuo lavoro.",
    ),
    (
        "\n\nSi ce logiciel est encore installé, passez plutôt par la page Désinstaller.",
        "\n\nSe questa app è ancora installata, usa piuttosto la pagina Disinstalla.",
    ),
    ("Supprimer « {} » ?", "Eliminare «{}»?"),
    ("Mettre à la Corbeille", "Sposta nel Cestino"),
    ("Supprimer", "Elimina"),
    (
        "« {} » sera arrêté tout de suite. Tout ce qui n'y est pas enregistré sera perdu.",
        "«{}» verrà arrestato subito. Tutto ciò che non è stato salvato andrà perso.",
    ),
    (
        "\n\nLa suppression reprendra ensuite.",
        "\n\nL'eliminazione riprenderà subito dopo.",
    ),
    ("Forcer l'arrêt ?", "Forzare l'arresto?"),
    ("Forcer l'arrêt", "Forza l'arresto"),
    ("Vérifier à nouveau", "Verifica di nuovo"),
    ("Choisir un fichier…", "Scegli un file…"),
    ("Choisir un dossier…", "Scegli una cartella…"),
    (
        "Choisissez ce que Windows refuse de supprimer",
        "Scegli ciò che Windows rifiuta di eliminare",
    ),
    (
        "Glissez ici ce que Windows refuse de supprimer",
        "Trascina qui ciò che Windows rifiuta di eliminare",
    ),
    (
        "Un fichier ou un dossier. Rien n'est supprimé sans votre accord.",
        "Un file o una cartella. Non viene eliminato nulla senza il tuo consenso.",
    ),
    (
        "Cet élément n'existe plus, ou Windows en refuse l'accès.",
        "Questo elemento non esiste più, oppure Windows ne nega l'accesso.",
    ),
    ("Dans : {}", "In: {}"),
    (
        "Plus rien ne l'utilise : vous pouvez le supprimer.",
        "Nessuno lo sta più usando: puoi eliminarlo.",
    ),
    (
        "Votre compte n'a pas le droit de modifier une partie du contenu ({}) : Windows peut demander l'accord d'un administrateur.",
        "Il tuo account non ha il diritto di modificare una parte del contenuto ({}): Windows potrebbe chiedere il consenso di un amministratore.",
    ),
    (
        "Ce dossier contient beaucoup de fichiers : la vérification a été rapide.",
        "Questa cartella contiene molti file: la verifica è stata rapida.",
    ),
    ("Fermer ses fenêtres", "Chiudi le sue finestre"),
    ("Fermer", "Chiudi"),
    (
        "Toujours ouvert : il attend peut-être votre réponse, par exemple pour enregistrer.",
        "Ancora aperto: forse attende una tua risposta, ad esempio per salvare.",
    ),
    (
        "Il travaille sans fenêtre. Regardez s'il a une icône près de l'horloge.",
        "Funziona senza finestra. Controlla se ha un'icona vicino all'orologio.",
    ),
    (
        "C'est lui qui affiche vos dossiers.",
        "È ciò che mostra le tue cartelle.",
    ),
    (
        "Il fait partie de Windows : Balai ne l'arrête pas de force. Si besoin, redémarrez le PC.",
        "Fa parte di Windows: Balai non ne forza l'arresto. Se necessario, riavvia il PC.",
    ),
    (
        "Il faut des droits d'administrateur pour en savoir plus.",
        "Servono i diritti di amministratore per saperne di più.",
    ),
    (
        "C'est ce logiciel. Attendez la fin de la recherche en cours, puis vérifiez à nouveau.",
        "È questa stessa app. Attendi la fine della ricerca in corso, poi verifica di nuovo.",
    ),
    ("Utilise : {}", "Utilizza: {}"),
    ("et {}", "e {}"),
    ("{} de fichiers inutiles", "{} di file inutili"),
    ("Aucun fichier inutile", "Nessun file inutile"),
    (
        "Des restes laissés par Windows et vos logiciels.",
        "Residui lasciati da Windows e dalle tue app.",
    ),
    (
        "Recherche des fichiers inutiles",
        "Ricerca dei file inutili",
    ),
    ("Nettoyage", "Pulizia"),
    (
        "Une erreur interne a interrompu l'opération.",
        "Un errore interno ha interrotto l'operazione.",
    ),
    (
        "Des fichiers dont Windows et vos logiciels n'ont plus besoin.",
        "File di cui Windows e le tue app non hanno più bisogno.",
    ),
    ("Rechercher à nouveau", "Cerca di nuovo"),
    (
        "Nécessaire pour les catégories réservées à l'administrateur",
        "Necessario per le categorie riservate all'amministratore",
    ),
    ("Disques à nettoyer", "Dischi da pulire"),
    (
        "Rien à enlever pour l'instant",
        "Niente da rimuovere per ora",
    ),
    ("Nettoyer ({})", "Pulisci ({})"),
    (
        "{} vont être effacés pour de bon. Vos documents, vos photos et vos mots de passe ne sont pas concernés.",
        "Verranno cancellati definitivamente {}. I tuoi documenti, le tue foto e le tue password non sono interessati.",
    ),
    (
        "\n\nLa Corbeille sera aussi vidée : ce que vous y avez mis ne pourra plus être récupéré.",
        "\n\nAnche il Cestino verrà svuotato: ciò che ci hai messo non potrà più essere recuperato.",
    ),
    (
        "\n\nEncore ouvert : {}. Enregistrez votre travail et fermez-le d'abord, sinon une partie des fichiers restera en place.",
        "\n\nAncora in esecuzione: {}. Prima salva il tuo lavoro e chiudi tutto, altrimenti una parte dei file resterà al suo posto.",
    ),
    ("Nettoyer maintenant ?", "Pulire adesso?"),
    ("administrateur", "amministratore"),
    ("rien à enlever", "niente da rimuovere"),
    ("C'est fait ! {} libérés.", "Fatto! Spazio liberato: {}."),
    (
        " {} en cours d'utilisation : laissés en place, sans gravité.",
        " Non rimosso perché in uso: {}. Nessun problema.",
    ),
    (
        "« {} » prend le plus de place : {}",
        "«{}» occupa più spazio di tutti: {}",
    ),
    (
        "{} de plus qu'{}, surtout dans : {}",
        "{} in più rispetto a {}, soprattutto in: {}",
    ),
    (
        "Vos plus gros fichiers pèsent {} au total.",
        "I tuoi file più grandi pesano {} in totale.",
    ),
    (
        "Aucun gros fichier personnel à signaler.",
        "Nessun file personale di grandi dimensioni da segnalare.",
    ),
    (
        "Une erreur interne a interrompu l'analyse.",
        "Un errore interno ha interrotto l'analisi.",
    ),
    (
        "Une erreur interne a interrompu la suppression.",
        "Un errore interno ha interrotto l'eliminazione.",
    ),
    (
        "Où est passée la place, et ce que vous pouvez y faire.",
        "Dov'è finito lo spazio e cosa puoi fare.",
    ),
    (
        "Non compté, car illisible sans droits d'administrateur : {}.",
        "Non conteggiato, perché illeggibile senza diritti di amministratore: {}.",
    ),
    ("Vue d'ensemble", "Panoramica"),
    ("Ce qui a grossi", "Cosa è cresciuto"),
    ("Gros fichiers", "File grandi"),
    ("Alertes ({})", "Avvisi ({})"),
    ("Dossiers", "Cartelle"),
    ("Refaire l'analyse", "Ripeti l'analisi"),
    (
        "Rien n'est encore analysé",
        "Non è ancora stato analizzato nulla",
    ),
    (
        "Balai mesure vos dossiers pour montrer ce qui prend de la place. Rien n'est supprimé.",
        "Balai misura le tue cartelle per mostrare cosa occupa spazio. Non viene eliminato nulla.",
    ),
    ("Analyse rapide", "Analisi rapida"),
    (
        "La même analyse, mais l'espace utilisé est mesuré bien plus vite. Les fichiers en double prennent autant de temps. Windows demandera votre accord, puis Balai se rouvrira en administrateur.",
        "La stessa analisi, ma lo spazio utilizzato viene misurato molto più in fretta. I file duplicati richiedono lo stesso tempo. Windows chiederà il tuo consenso, poi Balai si riaprirà come amministratore.",
    ),
    (
        "Lit directement la liste des fichiers du disque, en quelques secondes. Windows demandera votre accord, puis Balai se rouvrira en administrateur.",
        "Legge direttamente l'elenco dei file del disco, in pochi secondi. Windows chiederà il tuo consenso, poi Balai si riaprirà come amministratore.",
    ),
    ("Trop long ?", "Troppo lento?"),
    ("Analyser tous mes disques", "Analizza tutti i miei dischi"),
    ("Choisir un autre endroit…", "Scegli un'altra posizione…"),
    (
        "C'est la première analyse de cet endroit. Refaites-en une dans quelques jours : vous verrez ici ce qui a grossi entre-temps.",
        "È la prima analisi di questa posizione. Ripetila tra qualche giorno: qui vedrai cosa è cresciuto nel frattempo.",
    ),
    (
        "Aucune analyse passée n'a été gardée. Refaites l'analyse pour en garder une.",
        "Non è stata conservata alcuna analisi precedente. Ripeti l'analisi per conservarne una.",
    ),
    (
        "Comparer avec l'analyse faite",
        "Confronta con l'analisi di",
    ),
    ("Ce qui a diminué", "Cosa è diminuito"),
    (
        "Signaler un dossier qui pèse au moins",
        "Segnala una cartella che pesa almeno",
    ),
    (
        "la moyenne de ses voisins, et plus de",
        "la media delle cartelle vicine, e più di",
    ),
    (
        "Aucun dossier disproportionné avec ces réglages.",
        "Nessuna cartella sproporzionata con queste impostazioni.",
    ),
    (
        "Vos dossiers en un coup d'œil. Cliquez sur une bulle pour y entrer.",
        "Le tue cartelle a colpo d'occhio. Fai clic su una bolla per entrarci.",
    ),
    ("Affichage", "Visualizza"),
    ("Liste des liens ({})", "Elenco dei link ({})"),
    (
        "Dossier vide ou illisible.",
        "Cartella vuota o illeggibile.",
    ),
    (
        "Fichiers placés directement ici",
        "File che si trovano direttamente qui",
    ),
    (
        "Aucun gros fichier à signaler.",
        "Nessun file grande da segnalare.",
    ),
    (
        "Cochez ceux dont vous n'avez plus besoin. À droite : leur âge et leur taille.",
        "Seleziona quelli che non ti servono più. A destra: età e dimensioni.",
    ),
    ("Mettre à la Corbeille ({})", "Sposta nel Cestino ({})"),
    (
        "{} ({}) à jeter. En cas d'erreur, vous pourrez les récupérer dans la Corbeille de Windows.",
        "Stai per spostare nel Cestino {} ({}). In caso di errore, potrai recuperare tutto dal Cestino di Windows.",
    ),
    ("Mettre à la Corbeille ?", "Spostare nel Cestino?"),
    ("Détail", "Dettaglio"),
    ("Simple", "Semplice"),
    ("Normal", "Normale"),
    ("Complet", "Completo"),
    ("Couleurs", "Colori"),
    ("Par dossier", "Per cartella"),
    ("Par poids", "Per peso"),
    (
        "Du violet au rouge, selon la place occupée",
        "Dal viola al rosso, in base allo spazio occupato",
    ),
    ("Petits noms", "Nomi piccoli"),
    (
        "Écrit aussi le nom des petites bulles",
        "Scrive anche il nome delle bolle piccole",
    ),
    ("Animations", "Animazioni"),
    (
        "Décochez pour une carte fixe, qui consomme moins",
        "Deseleziona per una mappa fissa, che consuma meno",
    ),
    ("Liens entre dossiers", "Link tra cartelle"),
    (
        "Trait pointillé : un dossier qui renvoie vers un autre. Point rouge : un lien cassé.",
        "Linea tratteggiata: una cartella che rimanda a un'altra. Punto rosso: un link interrotto.",
    ),
    (
        "Un lien renvoie vers un autre dossier. Il ne prend pas de place.",
        "Un link rimanda a un'altra cartella. Non occupa spazio.",
    ),
    (
        "Aucun lien dans ce dossier.",
        "Nessun link in questa cartella.",
    ),
    ("Actif", "Attivo"),
    ("Cassé", "Interrotto"),
    ("Réseau, non vérifié", "Rete, non verificato"),
    ("Où il est", "Dove si trova"),
    (
        "Montre le dossier qui contient ce lien",
        "Mostra la cartella che contiene questo link",
    ),
    (
        "Ce dossier n'est pas sur la carte",
        "Questa cartella non è sulla mappa",
    ),
    ("Où il mène", "Dove porta"),
    ("Ouvrir", "Apri"),
    ("Corbeille du disque {}", "Cestino del disco {}"),
    ("Presque aussi rempli qu'{}", "Pieno quasi quanto {}"),
    ("{} de plus qu'{}", "{} in più rispetto a {}"),
    ("{} de moins qu'{}", "{} in meno rispetto a {}"),
    (
        "Seuls les changements de plus de 100 Mo sont détaillés.",
        "Sono elencate solo le variazioni superiori a 100 MB.",
    ),
    (
        "Pas analysé ce jour-là : {}",
        "Non analizzato quel giorno: {}",
    ),
    (
        "Ce dossier n'existe plus.",
        "Questa cartella non esiste più.",
    ),
    ("Pèse maintenant {} en tout.", "Ora pesa {} in totale."),
    (
        "Sans compter les autres lignes.",
        "Senza contare le altre righe.",
    ),
    (
        "Gros fichier récent : {} ({})",
        "File grande recente: {} ({})",
    ),
    (
        "Vous pouvez la vider depuis la page Nettoyer.",
        "Puoi svuotarlo dalla pagina Pulisci.",
    ),
    (
        "Géré par Windows, souvent à cause de ses mises à jour. N'y touchez pas.",
        "Gestito da Windows, spesso a causa dei suoi aggiornamenti. Non toccare nulla.",
    ),
    ("Désinstaller des logiciels", "Disinstalla app"),
    ("bien plus gros que le reste", "molto più grande del resto"),
    ("Surtout dans : {} ({})", "Soprattutto in: {} ({})"),
    ("Explorer", "Esplora"),
    (
        "« {} » pèse {} × la moyenne de ses {} voisins. Ce dossier occupe {} % de l'espace analysé.",
        "«{}» pesa {} volte la media delle {} cartelle vicine. Quota dello spazio analizzato: {}%.",
    ),
    (
        "Dossier système : ne pas le supprimer à la main.",
        "Cartella di sistema: non eliminarla manualmente.",
    ),
    ("plus de 1000", "più di 1000"),
    (
        "C'est fait ! {} dans la Corbeille. Pour libérer la place, videz-la depuis la page Nettoyer.",
        "Fatto! {} nel Cestino. Per liberare spazio, svuotalo dalla pagina Pulisci.",
    ),
    (
        " Échec pour {}, dont {}.",
        " Operazione non riuscita per {}, tra cui {}.",
    ),
    (
        "Un disque risque de tomber en panne : {}. Copiez vos fichiers importants ailleurs dès maintenant.",
        "Un disco rischia di guastarsi: {}. Copia subito altrove i tuoi file importanti.",
    ),
    (
        "Un disque risque de tomber en panne",
        "Un disco rischia di guastarsi",
    ),
    (
        "Un disque est à surveiller",
        "Un disco è da tenere d'occhio",
    ),
    (
        "Vos disques ne disent rien de leur santé",
        "I tuoi dischi non comunicano il loro stato di salute",
    ),
    (
        "Vos disques sont en bonne santé",
        "I tuoi dischi sono in buona salute",
    ),
    (
        "Marque, numéro de série, température et usure de chaque disque.",
        "Marca, numero di serie, temperatura e usura di ogni disco.",
    ),
    (
        "Ce que chaque disque dit de lui-même, pour être prévenu avant une panne.",
        "Ciò che ogni disco dice di sé, per essere avvisati prima di un guasto.",
    ),
    (
        "Impossible de lire l'état des disques.",
        "Impossibile leggere lo stato dei dischi.",
    ),
    (
        "Un disque en bonne santé peut quand même tomber en panne sans prévenir : gardez toujours une copie de vos fichiers importants.",
        "Anche un disco in buona salute può guastarsi senza preavviso: conserva sempre una copia dei tuoi file importanti.",
    ),
    ("Disque sans nom", "Disco senza nome"),
    ("En bonne santé", "In buona salute"),
    ("À surveiller", "Da tenere d'occhio"),
    ("À remplacer", "Da sostituire"),
    ("État inconnu", "Stato sconosciuto"),
    (
        "Gardez une copie de vos fichiers importants, et revenez voir de temps en temps.",
        "Conserva una copia dei tuoi file importanti e torna a controllare di tanto in tanto.",
    ),
    (
        "Copiez vos fichiers importants ailleurs dès maintenant, puis faites remplacer ce disque.",
        "Copia subito altrove i tuoi file importanti, poi fai sostituire questo disco.",
    ),
    (
        "Ce disque ne donne pas son état de santé. C'est courant pour les clés USB et les disques externes.",
        "Questo disco non comunica il suo stato di salute. È normale per le chiavette USB e i dischi esterni.",
    ),
    ("Marque", "Marca"),
    ("Modèle", "Modello"),
    ("Numéro de série", "Numero di serie"),
    ("Copier", "Copia"),
    (
        "Utile pour faire jouer la garantie",
        "Utile per far valere la garanzia",
    ),
    ("Type", "Tipo"),
    ("Connexion", "Connessione"),
    ("Taille", "Dimensioni"),
    ("Température", "Temperatura"),
    ("Usure", "Usura"),
    (
        "Calculée par le disque : ce qu'il a déjà écrit, comparé à ce que son fabricant a prévu",
        "Calcolata dal disco: quanto ha già scritto, rispetto a quanto previsto dal produttore",
    ),
    ("Temps allumé", "Tempo di accensione"),
    ("Données écrites", "Dati scritti"),
    ("Zones abîmées", "Zone danneggiate"),
    ("Micrologiciel", "Firmware"),
    ("{} h", "{} h"),
    ("{} h, soit {}", "{} h, cioè {}"),
    ("{} de fichiers en double", "{} di file duplicati"),
    ("Aucun doublon inutile", "Nessun duplicato inutile"),
    (
        "Les mêmes fichiers, enregistrés plusieurs fois.",
        "Gli stessi file, salvati più volte.",
    ),
    (
        "Les mêmes photos, vidéos ou documents, enregistrés plusieurs fois.",
        "Le stesse foto, gli stessi video o documenti, salvati più volte.",
    ),
    (
        "Aucun fichier en double ici. Tout est en ordre !",
        "Nessun file duplicato qui. Tutto in ordine!",
    ),
    ("Où chercher des doublons ?", "Dove cercare i duplicati?"),
    (
        "Choisissez un endroit en haut, puis cliquez sur « Rechercher ». Rien n'est supprimé : vous verrez d'abord la liste.",
        "Scegli una posizione in alto, poi fai clic su «Cerca». Non viene eliminato nulla: prima vedrai l'elenco.",
    ),
    (
        "{} à jeter. Un exemplaire de chaque fichier est gardé. En cas d'erreur, vous pourrez récupérer les autres dans la Corbeille de Windows.",
        "Stai per spostare nel Cestino {}. Viene conservata una copia di ogni file. In caso di errore, potrai recuperare le altre dal Cestino di Windows.",
    ),
    ("Jeter les copies en trop ?", "Buttare le copie in eccesso?"),
    ("Rechercher", "Cerca"),
    ("Chercher dans", "Cerca in"),
    ("Taille minimale", "Dimensioni minime"),
    (
        "Ignorer les fichiers de logiciels (recommandé)",
        "Ignora i file delle app (consigliato)",
    ),
    (
        "AppData, .git, node_modules, .cargo…, et les .dll, .lib, .sys partout",
        "AppData, .git, node_modules, .cargo…, e i .dll, .lib, .sys ovunque",
    ),
    (
        "Attention : chaque logiciel a besoin de sa propre copie de certains fichiers. Supprimer ces doublons peut empêcher des logiciels de fonctionner.",
        "Attenzione: ogni app ha bisogno della propria copia di alcuni file. Eliminare questi duplicati può impedire ad alcune app di funzionare.",
    ),
    (
        "{} en plusieurs exemplaires, mais sans doute utiles là où ils sont : plusieurs packs de sons, projets ou jeux partagent souvent les mêmes fichiers.",
        "{} in più copie, probabilmente tutte utili dove si trovano: pacchetti di suoni, progetti o giochi diversi condividono spesso gli stessi file.",
    ),
    ("Les masquer", "Nascondili"),
    ("Les afficher", "Mostrali"),
    (
        "{} à récupérer : {} en plusieurs exemplaires",
        "{} da recuperare: {} in più copie",
    ),
    ("Garder", "Conserva"),
    ("Cocher les copies en trop", "Seleziona le copie in eccesso"),
    (
        "Un exemplaire de chaque fichier reste décoché, ainsi que les copies qui semblent utiles",
        "Una copia di ogni file resta deselezionata, così come le copie che sembrano utili",
    ),
    ("Tout décocher", "Deseleziona tutto"),
    (
        "Par sécurité, {} laissée en place : un fichier a changé depuis la recherche.",
        "Non spostato per sicurezza: {}. Un file è cambiato dopo la ricerca.",
    ),
    (
        "Le logiciel voit que ces fichiers sont identiques, pas s'ils vous sont utiles. Dans le doute, gardez-les.",
        "L'app vede che questi file sono identici, non se ti sono utili. Nel dubbio, conservali.",
    ),
    ("Sauvegarde ?", "Backup?"),
    ("Utile ici ?", "Utile qui?"),
    (
        "Il faut garder au moins un exemplaire de chaque fichier.",
        "Bisogna conservare almeno una copia di ogni file.",
    ),
    ("Le même fichier, {} fois", "Lo stesso file, {} volte"),
    (
        "sans doute utile à chaque endroit",
        "probabilmente utile in ogni posizione",
    ),
    (
        "sans doute une copie de sauvegarde",
        "probabilmente una copia di backup",
    ),
    ("{} à récupérer", "{} da recuperare"),
    ("Gardé", "Conservato"),
    ("le mieux rangé", "il meglio collocato"),
    ("le plus ancien", "il più vecchio"),
    ("Tout", "Tutto"),
    ("Audio", "Audio"),
    ("Archives et installateurs", "Archivi e installer"),
    ("à vérifier vous-même", "da verificare di persona"),
    (
        "{} à vérifier vous-même : rien ne dit qu'une copie est de trop. Balai ne coche jamais ces cas.",
        "{} da verificare di persona: nulla indica che una copia sia di troppo. Balai non seleziona mai questi casi.",
    ),
    ("le plus récent", "il più recente"),
    ("le chemin le plus court", "il percorso più breve"),
    ("Résultats", "Risultati"),
    ("Vos disques", "I tuoi dischi"),
    ("Disque {}", "Disco {}"),
    ("Presque plein", "Quasi pieno"),
    ("{} libres sur {}", "{} liberi su {}"),
    ("Voir ce qui prend de la place", "Mostra cosa occupa spazio"),
    ("Vous avez libéré {}", "Hai liberato {}"),
    ("Analyse en cours…", "Analisi in corso…"),
    (
        "Cela peut prendre quelques minutes. Vous pouvez continuer à utiliser votre PC.",
        "Può richiedere qualche minuto. Puoi continuare a usare il PC.",
    ),
    (
        "De la place gagnée pour de bon, depuis l'ouverture de Balai.",
        "Spazio guadagnato definitivamente, dall'apertura di Balai.",
    ),
    ("Résultat de l'analyse", "Risultato dell'analisi"),
    (
        "L'analyse n'a rien supprimé. C'est toujours vous qui décidez.",
        "L'analisi non ha eliminato nulla. Sei sempre tu a decidere.",
    ),
    (
        "Faisons de la place sur votre PC",
        "Facciamo spazio sul tuo PC",
    ),
    (
        "L'analyse ne supprime rien. C'est toujours vous qui décidez ensuite.",
        "L'analisi non elimina nulla. Poi sei sempre tu a decidere.",
    ),
    ("Arrêter l'analyse", "Interrompi l'analisi"),
    ("Analyser mon PC", "Analizza il mio PC"),
    ("Recherche interrompue.", "Ricerca interrotta."),
    ("Commencez par là", "Inizia da qui"),
    (
        "Aucun logiciel mal désinstallé",
        "Nessuna app disinstallata male",
    ),
    ("1 logiciel mal désinstallé", "1 app disinstallata male"),
    ("{} logiciels mal désinstallés", "{} app disinstallate male"),
    (
        "Windows ne garde pas de trace de logiciels disparus.",
        "Windows non conserva tracce di app scomparse.",
    ),
    (
        "Ils ne sont plus là, mais Windows en garde des traces.",
        "Non ci sono più, ma Windows ne conserva delle tracce.",
    ),
    (
        "Ces logiciels ne sont plus sur votre PC, mais Windows en garde des traces.",
        "Queste app non sono più sul tuo PC, ma Windows ne conserva delle tracce.",
    ),
    ("Voir les sauvegardes", "Mostra i backup"),
    (
        "Double-cliquez sur une sauvegarde pour tout remettre",
        "Fai doppio clic su un backup per ripristinare tutto",
    ),
    (
        "Certaines traces concernent tous les comptes du PC : il faut l'accord d'un administrateur.",
        "Alcune tracce riguardano tutti gli account del PC: serve il consenso di un amministratore.",
    ),
    ("Retirer les traces ({})", "Rimuovi le tracce ({})"),
    (
        "Rien à signaler : aucun logiciel mal désinstallé.",
        "Niente da segnalare: nessuna app disinstallata male.",
    ),
    ("Retirer ces traces ?", "Rimuovere queste tracce?"),
    ("Retirer", "Rimuovi"),
    (
        "Ce logiciel a installé un pilote ({}). Je n'y touche pas : l'enlever à la main peut bloquer un appareil. Pour le retirer, réinstallez le logiciel depuis le site de son éditeur, puis désinstallez-le.",
        "Questa app ha installato un driver ({}). Io non lo tocco: rimuoverlo manualmente può bloccare un dispositivo. Per rimuoverlo, reinstalla l'app dal sito del suo sviluppatore, poi disinstallala.",
    ),
    (
        "Retirer aussi ses réglages",
        "Rimuovi anche le sue impostazioni",
    ),
    (
        "Mettre aussi ses réglages à la Corbeille ({})",
        "Sposta nel Cestino anche le sue impostazioni ({})",
    ),
    (
        "Ils peuvent contenir des sauvegardes ou des préférences",
        "Possono contenere salvataggi o preferenze",
    ),
    ("Voir le détail", "Mostra i dettagli"),
    ("Chercher plus loin", "Cerca più a fondo"),
    (
        "Cherche ses services, ses tâches et ses fichiers rangés ailleurs",
        "Cerca i suoi servizi, le sue attività e i suoi file che si trovano altrove",
    ),
    ("À vérifier", "Da verificare"),
    (
        "Un travail est en cours sur une autre page. Attendez qu'il finisse.",
        "È in corso un'operazione in un'altra pagina. Attendi che finisca.",
    ),
    ("Fermer Balai à la fin ?", "Chiudere Balai al termine?"),
    (
        "Balai travaille encore sur vos fichiers. Le couper maintenant laisserait ce travail à moitié fait. Il peut se fermer tout seul dès qu'il a fini.",
        "Balai sta ancora lavorando sui tuoi file. Interromperlo ora lascerebbe il lavoro a metà. Può chiudersi da solo appena ha finito.",
    ),
    ("Fermer à la fin", "Chiudi al termine"),
    ("Tout cocher", "Seleziona tutto"),
    (
        "Ces éléments portent le nom du logiciel ou la signature de son éditeur. Cochez ceux dont vous n'avez plus besoin.",
        "Questi elementi portano il nome dell'app o la firma del suo sviluppatore. Seleziona quelli che non ti servono più.",
    ),
    ("Dossier restant : {}", "Cartella rimasta: {}"),
    ("Dossier disparu : {}", "Cartella scomparsa: {}"),
    ("Liste des logiciels : {}", "Elenco delle app: {}"),
    ("Démarrage du PC : {}", "App di avvio: {}"),
    ("Raccourci : {}", "Collegamento: {}"),
    ("Service : {}", "Servizio: {}"),
    ("Tâche planifiée : {}", "Attività pianificata: {}"),
    ("Autorisation du pare-feu", "Autorizzazione del firewall"),
    ("Registre : {}", "Registro di sistema: {}"),
    ("Réglages : {} ({})", "Impostazioni: {} ({})"),
    (
        "Réglages dans le registre : {}",
        "Impostazioni nel Registro di sistema: {}",
    ),
    ("{} dans la liste des logiciels", "{} nell'elenco delle app"),
    ("{} dans le démarrage du PC", "{} nelle app di avvio"),
    ("{} en arrière-plan", "{} in background"),
    (
        "{} dans les réglages de Windows",
        "{} nelle impostazioni di Windows",
    ),
    ("le dossier du logiciel ({})", "la cartella dell'app ({})"),
    ("Il reste {}.", "Resta ancora: {}."),
    (
        "Il ne reste que ses réglages.",
        "Restano solo le sue impostazioni.",
    ),
    (
        "Ces éléments semblent liés à ce logiciel.",
        "Questi elementi sembrano legati a questa app.",
    ),
    (
        "{}.\n\nLes raccourcis iront à la Corbeille. Le reste est sauvegardé avant d'être retiré : vous pourrez tout remettre.\n\nSi l'un de ces logiciels est sur un disque débranché, annulez et rebranchez-le d'abord.",
        "{}.\n\nI collegamenti andranno nel Cestino. Del resto viene fatto un backup prima della rimozione: potrai ripristinare tutto.\n\nSe una di queste app si trova su un disco scollegato, annulla e prima ricollegalo.",
    ),
    (
        "\n\nVous avez aussi coché des réglages ({}). Ils peuvent contenir des sauvegardes : ils resteront dans la Corbeille tant que vous ne la videz pas.",
        "\n\nHai selezionato anche delle impostazioni ({}). Possono contenere salvataggi: resteranno nel Cestino finché non lo svuoti.",
    ),
    (
        "C'est fait ! Traces retirées : {}.",
        "Fatto! Tracce rimosse: {}.",
    ),
    (
        "Windows n'a pas tout laissé retirer pour : {}. Une partie est peut-être encore utilisée, ou réservée à l'administrateur.",
        "Windows non ha permesso di rimuovere tutto per: {}. Una parte è forse ancora in uso, o riservata all'amministratore.",
    ),
    (
        "Retrait annulé : rien n'a changé.",
        "Rimozione annullata: non è cambiato nulla.",
    ),
    (
        "{}, soit {} % de ce dossier",
        "{}, cioè {}% di questa cartella",
    ),
    ("Liens cassés : {}", "Link interrotti: {}"),
    (
        "Cliquez pour revenir en arrière",
        "Fai clic per tornare indietro",
    ),
    ("De « {} » vers « {} »", "Da «{}» a «{}»"),
    ("Cliquez pour en savoir plus", "Fai clic per saperne di più"),
    ("Lien entre dossiers", "Link tra cartelle"),
    (
        "C'est un raccourci créé dans Windows : l'ouvrir revient à ouvrir le vrai dossier.",
        "È un collegamento creato in Windows: aprirlo equivale ad aprire la vera cartella.",
    ),
    (
        "Les fichiers n'existent qu'une fois. Si vous supprimez le vrai dossier, le lien ne marchera plus.",
        "I file esistono una sola volta. Se elimini la vera cartella, il link non funzionerà più.",
    ),
    ("Rangé dans {}", "Si trova in {}"),
    (
        "Et {} de plus dans la liste des liens",
        "E ancora {} nell'elenco dei link",
    ),
    (
        "Cliquez pour voir ce qu'il contient",
        "Fai clic per vedere cosa contiene",
    ),
    ("Ouvrir dans l'Explorateur", "Apri in Esplora file"),
    ("Copier le chemin", "Copia il percorso"),
    ("Autres", "Altri"),
    ("Fichiers", "File"),
    ("Forcer la suppression", "Forza eliminazione"),
    (
        "Un déplacement a été interrompu la dernière fois. Ce dossier est de retour à sa place, au complet : {}.",
        "L'ultima volta uno spostamento è stato interrotto. Questa cartella è di nuovo al suo posto, completa: {}.",
    ),
    (
        "Une erreur interne a interrompu le déplacement.",
        "Un errore interno ha interrotto lo spostamento.",
    ),
    (
        "Annulé : rien n'a bougé.",
        "Annullato: non è stato spostato nulla.",
    ),
    (
        "C'est fait ! « {} » est sur le {}, et {} sont libérés. Vous le retrouvez au même endroit qu'avant.",
        "Fatto! «{}» è ora sul {}. Spazio liberato: {}. La trovi nella stessa posizione di prima.",
    ),
    (
        "« {} » est de retour à sa place.",
        "«{}» è di nuovo al suo posto.",
    ),
    (
        "L'ancien dossier est effacé.",
        "La vecchia cartella è stata cancellata.",
    ),
    (
        "\n\nWindows n'a pas laissé effacer une partie de l'ancien dossier, devenu inutile : {}",
        "\n\nWindows non ha permesso di cancellare una parte della vecchia cartella, ormai inutile: {}",
    ),
    (
        "Un disque est plein ? Envoyez un gros dossier sur un autre, sans rien casser.",
        "Un disco è pieno? Sposta una cartella grande su un altro, senza rompere nulla.",
    ),
    ("Il faut un second disque", "Serve un secondo disco"),
    (
        "Balai n'a trouvé qu'un seul disque interne sur ce PC. Les clés USB et les disques du réseau ne conviennent pas : une fois débranchés, vos logiciels ne trouveraient plus rien.",
        "Balai ha trovato un solo disco interno su questo PC. Le chiavette USB e i dischi di rete non sono adatti: una volta scollegati, le tue app non troverebbero più nulla.",
    ),
    (
        "Glissez ici le dossier à déplacer",
        "Trascina qui la cartella da spostare",
    ),
    (
        "Vos logiciels le retrouveront au même endroit. Vous pourrez revenir en arrière.",
        "Le tue app la ritroveranno nella stessa posizione. Potrai tornare indietro.",
    ),
    ("Vos plus gros dossiers", "Le tue cartelle più grandi"),
    ("À déplacer : {}", "Da spostare: {}"),
    ("Déplacer ({})", "Sposta ({})"),
    ("Choisir un autre dossier", "Scegli un'altra cartella"),
    ("Où l'envoyer ?", "Dove spostarla?"),
    (
        "Aucun autre disque interne ne convient.",
        "Nessun altro disco interno è adatto.",
    ),
    (
        "Il ira dans « {} ». À son ancienne place, un lien mènera vers lui.",
        "Andrà in «{}». Nella vecchia posizione, un link porterà alla cartella.",
    ),
    ("Déjà déplacés", "Già spostate"),
    ("Remettre à sa place", "Rimetti al suo posto"),
    (
        "Finir d'effacer l'ancien",
        "Finisci di cancellare la vecchia",
    ),
    ("Introuvable", "Non trovata"),
    ("Rangé dans « {} »", "Si trova in «{}»"),
    (
        "Le déplacement a réussi, mais l'ancien dossier prend encore de la place.",
        "Lo spostamento è riuscito, ma la vecchia cartella occupa ancora spazio.",
    ),
    (
        "Il devrait être dans « {} ». Ce disque est-il bien branché ?",
        "Dovrebbe essere in «{}». Questo disco è collegato?",
    ),
    ("Déplacer « {} » ?", "Spostare «{}»?"),
    (
        "Fermez d'abord les logiciels qui l'utilisent. L'original n'est effacé qu'une fois la copie vérifiée, et vous pourrez le remettre à sa place.\n\nSi ce PC a plusieurs comptes, les autres pourront peut-être ouvrir ce dossier.",
        "Prima chiudi le app che la usano. L'originale viene cancellato solo dopo la verifica della copia, e potrai rimettere la cartella al suo posto.\n\nSe questo PC ha più account, gli altri potrebbero riuscire ad aprire questa cartella.",
    ),
    ("Déplacer", "Sposta"),
    (
        "Remettre « {} » à sa place ?",
        "Rimettere «{}» al suo posto?",
    ),
    (
        "Il reviendra sur le {}, où il reprendra de la place. Fermez d'abord les logiciels qui l'utilisent.",
        "Tornerà sul {}, dove occuperà di nuovo spazio. Prima chiudi le app che la usano.",
    ),
    ("{} libres", "{} liberi"),
    ("Pas assez de place", "Spazio insufficiente"),
    ("disque {}", "disco {}"),
    ("Mises à jour", "Aggiornamenti"),
    ("Vous avez la version {}.", "Hai la versione {}."),
    (
        "À chaque lancement, le logiciel demande à GitHub le numéro de la dernière version. Rien n'est installé sans vous.",
        "A ogni avvio, l'app chiede a GitHub il numero dell'ultima versione. Non viene installato nulla senza di te.",
    ),
    ("C'est la plus récente.", "È la più recente."),
    (
        "La version {} est disponible.",
        "È disponibile la versione {}.",
    ),
    ("Version {} disponible", "Versione {} disponibile"),
    (
        "Téléchargez l'installateur, puis lancez-le : il remplace votre version et garde vos réglages.",
        "Scarica il programma di installazione, poi avvialo: sostituisce la tua versione e conserva le tue impostazioni.",
    ),
    (
        "Impossible de vérifier. Êtes-vous connecté à Internet ?",
        "Impossibile verificare. Sei connesso a Internet?",
    ),
    ("Vérification…", "Verifica in corso…"),
    (
        "Ouvrir la page de téléchargement",
        "Apri la pagina di download",
    ),
    ("Vérifier les mises à jour", "Verifica aggiornamenti"),
    (
        "Vos choix sont gardés pour la prochaine fois.",
        "Le tue scelte vengono conservate per la prossima volta.",
    ),
    ("Comme Windows", "Come Windows"),
    ("Langue", "Lingua"),
    ("Sombres", "Scuri"),
    ("Claires", "Chiari"),
    ("Petit", "Piccolo"),
    ("Grand", "Grande"),
    ("Très grand", "Molto grande"),
    ("Taille du texte", "Dimensioni del testo"),
    (
        "Pour les connaisseurs. Le logiciel ajoute alors :\n•  Nettoyer : fichiers techniques de Windows et caches de développement\n•  Espace utilisé : alertes réglables, liste des dossiers, fichiers de logiciels\n•  Fichiers en double : taille minimale, copie à garder, fichiers de logiciels\n•  Désinstaller : composants utiles à d'autres logiciels\nVous n'en avez pas besoin pour un usage courant.",
        "Per gli esperti. L'app aggiunge:\n•  Pulisci: file tecnici di Windows e cache di sviluppo\n•  Spazio utilizzato: avvisi regolabili, elenco delle cartelle, file delle app\n•  File duplicati: dimensioni minime, copia da conservare, file delle app\n•  Disinstalla: componenti utili ad altre app\nNon ti serve per l'uso quotidiano.",
    ),
    ("Désactivé", "Disattivata"),
    ("Activé", "Attivata"),
    ("Mode avancé", "Modalità avanzata"),
    ("Clic droit de Windows", "Clic destro di Windows"),
    (
        "Ajoute « Supprimer avec Balai » au clic droit sur un fichier ou un dossier. Sous Windows 11, il se trouve dans « Afficher plus d'options ».",
        "Aggiunge «Elimina con Balai» al clic destro su un file o una cartella. In Windows 11 si trova in «Mostra altre opzioni».",
    ),
    ("Sans", "No"),
    ("Avec", "Sì"),
    ("Supprimer avec Balai", "Elimina con Balai"),
    ("Sauvegardes", "Backup"),
    (
        "Avant de modifier le registre, le logiciel garde une copie de ce qu'il retire. Double-cliquez sur une sauvegarde pour tout remettre.",
        "Prima di modificare il Registro di sistema, l'app conserva una copia di ciò che rimuove. Fai doppio clic su un backup per ripristinare tutto.",
    ),
    (
        "Aucune sauvegarde pour l'instant.",
        "Nessun backup per ora.",
    ),
    ("Analyses passées", "Analisi precedenti"),
    (
        "Pour montrer ce qui a grossi, le logiciel retient le nom et la taille de vos dossiers, sur ce PC uniquement.",
        "Per mostrare cosa è cresciuto, l'app ricorda il nome e le dimensioni delle tue cartelle, solo su questo PC.",
    ),
    (
        "Oublier les analyses passées",
        "Dimentica le analisi precedenti",
    ),
    ("À propos", "Informazioni"),
    ("Balai, version {}", "Balai, versione {}"),
    (
        "Tout se passe sur votre PC. Le logiciel ne va sur Internet que pour demander à GitHub s'il existe une version plus récente, et ne dit rien de vos fichiers.",
        "Tutto avviene sul tuo PC. L'app va su Internet solo per chiedere a GitHub se esiste una versione più recente, e non dice nulla dei tuoi file.",
    ),
    (
        "Police Inter, libre, sous licence SIL Open Font License.",
        "Carattere Inter, libero, con licenza SIL Open Font License.",
    ),
    (
        "Aucun logiciel ne démarre avec votre PC",
        "Nessuna app si avvia con il PC",
    ),
    (
        "1 logiciel démarre avec votre PC",
        "1 app si avvia con il PC",
    ),
    (
        "{} logiciels démarrent avec votre PC",
        "{} app si avviano con il PC",
    ),
    (
        "Moins il y en a, plus votre PC s'allume vite.",
        "Meno sono, più in fretta si accende il PC.",
    ),
    (
        "Ces logiciels s'ouvrent tout seuls quand vous allumez votre PC.",
        "Queste app si aprono da sole quando accendi il PC.",
    ),
    (
        "Décochez ceux dont vous n'avez pas besoin tout de suite. Ils restent installés, et vous pouvez les recocher à tout moment.",
        "Deseleziona quelle che non ti servono subito. Restano installate e puoi riselezionarle in qualsiasi momento.",
    ),
    ("{} au démarrage", "{} all'avvio"),
    (
        "Pour régler aussi ceux communs à tous les comptes",
        "Per regolare anche quelle comuni a tutti gli account",
    ),
    (
        "À ne pas changer, ou réservé à l'administrateur",
        "Da non modificare, o riservato all'amministratore",
    ),
    (
        "Protège votre PC : à laisser activé.",
        "Protegge il tuo PC: da lasciare attivata.",
    ),
    (
        "Commun à tous les comptes : réservé à l'administrateur.",
        "Comune a tutti gli account: riservata all'amministratore.",
    ),
    (
        "Programme introuvable : désinstallé, ou abîmé. Cette ligne est sans effet.",
        "Programma non trovato: disinstallato o danneggiato. Questa voce non ha effetto.",
    ),
    ("S'ouvre tout seul", "Si apre da sola"),
    (
        "{} s'ouvrira de nouveau avec Windows.",
        "{} si aprirà di nuovo con Windows.",
    ),
    (
        "{} ne s'ouvrira plus tout seul. Vous pouvez toujours l'ouvrir vous-même.",
        "{} non si aprirà più in automatico. Puoi sempre aprire l'app manualmente.",
    ),
    (
        "Windows a refusé de modifier le réglage de {}.",
        "Windows ha rifiutato di modificare l'impostazione di {}.",
    ),
    (
        "{} est désinstallé, sans aucun reste.",
        "Disinstallazione di {} completata, senza alcun residuo.",
    ),
    (
        "{} est encore installé. Si vous avez annulé, c'est normal. Sinon, recommencez quand son désinstalleur a terminé.",
        "{} è ancora sul PC. Se hai annullato, è normale. Altrimenti, riprova quando il suo disinstallatore ha terminato.",
    ),
    (
        "Windows a refusé de retirer {}. Fermez l'application, puis recommencez.",
        "Windows ha rifiutato di rimuovere {}. Chiudi l'app, poi riprova.",
    ),
    (
        "Le désinstalleur de {} ne s'est pas ouvert : autorisation refusée, ou fichier abîmé.",
        "Il disinstallatore di {} non si è aperto: autorizzazione negata o file danneggiato.",
    ),
    (
        "Retirer sans son désinstalleur",
        "Rimuovi senza il suo disinstallatore",
    ),
    (
        "Si son désinstalleur ne marche pas, je peux retirer le logiciel moi-même",
        "Se il suo disinstallatore non funziona, posso rimuovere l'app io stesso",
    ),
    ("Lecture de vos logiciels…", "Lettura delle tue app…"),
    ("Il reste des traces de {}", "Restano tracce di {}"),
    (
        "Les fichiers iront à la Corbeille, et les lignes du registre seront sauvegardées.",
        "I file andranno nel Cestino e verrà fatto un backup delle voci del Registro di sistema.",
    ),
    ("Nettoyer les restes", "Pulisci i residui"),
    ("Laisser tel quel", "Lascia così"),
    (
        "Encore ouvert : {}. Fermez-le, puis cliquez à nouveau sur « Nettoyer les restes ».",
        "Ancora in esecuzione: {}. Chiudi tutto, poi fai di nuovo clic su «Pulisci i residui».",
    ),
    ("Rechercher un logiciel", "Cerca un'app"),
    ("Trier par", "Ordina per"),
    ("Nom", "Nome"),
    (" · non affiché : {}", " · non in elenco: {}"),
    (
        "Ils servent à d'autres logiciels. Le mode avancé, dans les options, les montre.",
        "Servono ad altre app. La modalità avanzata, nelle impostazioni, li mostra.",
    ),
    (
        "À n'utiliser que si son désinstalleur ne marche pas : lui seul connaît tous ses composants.\n\nJe cherche moi-même ses fichiers et ses traces, et je vous les montre avant de retirer quoi que ce soit.",
        "Da usare solo se il suo disinstallatore non funziona: solo lui conosce tutti i componenti dell'app.\n\nCerco io stesso i suoi file e le sue tracce, e te li mostro prima di rimuovere qualsiasi cosa.",
    ),
    (
        "1. Le désinstalleur du logiciel s'ouvre : suivez ses étapes.\n2. Je cherche ensuite ce qu'il a oublié, et je vous le montre avant de retirer quoi que ce soit.",
        "1. Si apre il disinstallatore dell'app: segui i suoi passaggi.\n2. Poi cerco ciò che ha dimenticato e te lo mostro prima di rimuovere qualsiasi cosa.",
    ),
    (
        "Windows retire l'application et tout ce qu'elle garde pour elle : réglages, parties sauvegardées, notes… Ces données n'iront pas à la Corbeille.",
        "Windows rimuove l'app e tutto ciò che conserva per sé: impostazioni, partite salvate, note… Questi dati non andranno nel Cestino.",
    ),
    (
        "\n\nVous pourrez réinstaller l'application depuis le Microsoft Store, mais sans ces données, sauf si elle les garde aussi en ligne.",
        "\n\nPotrai reinstallare l'app dal Microsoft Store, ma senza questi dati, a meno che non li conservi anche online.",
    ),
    (
        "Son désinstalleur a disparu. Je cherche moi-même ses fichiers et ses traces, et je vous les montre avant de retirer quoi que ce soit.",
        "Il suo disinstallatore è scomparso. Cerco io stesso i suoi file e le sue tracce, e te li mostro prima di rimuovere qualsiasi cosa.",
    ),
    (
        "\n\nAttention : d'autres logiciels, ou votre matériel, peuvent en avoir besoin pour fonctionner.",
        "\n\nAttenzione: altre app, o il tuo hardware, potrebbero averne bisogno per funzionare.",
    ),
    (
        "Retirer {} sans son désinstalleur ?",
        "Rimuovere {} senza il suo disinstallatore?",
    ),
    ("Désinstaller {} ?", "Disinstallare {}?"),
    ("Continuer", "Continua"),
    ("Désinstallation de {}…", "Disinstallazione di {}…"),
    (
        "Windows s'en occupe. Il n'y a rien à faire.",
        "Se ne occupa Windows. Non devi fare nulla.",
    ),
    (
        "Suivez les étapes de sa fenêtre. Elle est peut-être derrière celle-ci.",
        "Segui i passaggi nella sua finestra. Potrebbe essere dietro questa.",
    ),
    ("J'ai terminé", "Ho finito"),
    (
        "À utiliser si cette page ne détecte pas la fin toute seule",
        "Da usare se questa pagina non rileva da sola la fine",
    ),
    (
        "Relance d'abord le logiciel en administrateur",
        "Prima riavvia l'app come amministratore",
    ),
    ("Désinstalleur perdu", "Disinstallatore mancante"),
    ("Composant", "Componente"),
    ("Pilotes", "Driver"),
    (
        "Arrêtez un appareil dont vous ne vous servez pas, sans rien désinstaller.",
        "Disattiva un dispositivo che non usi, senza disinstallare nulla.",
    ),
    (
        "Un appareil désactivé ne se lance plus, même après un redémarrage. Vous pouvez le réactiver à tout moment.",
        "Un dispositivo disattivato non si avvia più, nemmeno dopo un riavvio. Puoi riattivarlo in qualsiasi momento.",
    ),
    (
        "Pour désactiver un appareil, Windows demande les droits d'administrateur.",
        "Per disattivare un dispositivo, Windows chiede i diritti di amministratore.",
    ),
    (
        "Montrer aussi les pilotes fournis par Windows",
        "Mostra anche i driver inclusi in Windows",
    ),
    ("Changement en cours…", "Modifica in corso…"),
    ("Lecture des appareils…", "Lettura dei dispositivi…"),
    (
        "Aucun appareil à montrer.",
        "Nessun dispositivo da mostrare.",
    ),
    ("Tout réactiver", "Riattiva tutto"),
    (
        "Remet en marche tout ce que Balai a désactivé",
        "Riattiva tutto ciò che Balai ha disattivato",
    ),
    ("{} est de nouveau en marche.", "{} è di nuovo attivo."),
    (
        "{} est désactivé. Vous pouvez le réactiver ici à tout moment.",
        "{} è disattivato. Puoi riattivarlo qui in qualsiasi momento.",
    ),
    (
        "Le changement de {} se fera au prochain redémarrage du PC.",
        "La modifica di {} avrà effetto al prossimo riavvio del PC.",
    ),
    (
        "Windows a refusé de changer {}.",
        "Windows ha rifiutato di modificare {}.",
    ),
    (
        "Certains appareils n'ont pas pu être réactivés : ils sont peut-être débranchés.",
        "Alcuni dispositivi non sono stati riattivati: forse sono scollegati.",
    ),
    (
        "Certains changements se feront au prochain redémarrage du PC.",
        "Alcune modifiche avranno effetto al prossimo riavvio del PC.",
    ),
    (
        "Tout ce que Balai avait désactivé est de nouveau en marche.",
        "Tutto ciò che Balai aveva disattivato è di nuovo attivo.",
    ),
    (
        "Vous pourrez le réactiver ici à tout moment.",
        "Potrai riattivarlo qui in qualsiasi momento.",
    ),
    ("Désactiver {} ?", "Disattivare {}?"),
    ("Désactiver", "Disattiva"),
    ("Ajoutés par des logiciels", "Aggiunti da programmi"),
    ("Matériel", "Hardware"),
    ("Débranchés en ce moment", "Scollegati al momento"),
    ("Son", "Audio"),
    ("Caméra", "Fotocamera"),
    ("Bluetooth", "Bluetooth"),
    ("Lecteur d'empreintes", "Lettore di impronte"),
    ("Carte réseau virtuelle", "Scheda di rete virtuale"),
    ("Réseau", "Rete"),
    ("Capteur", "Sensore"),
    ("Téléphone ou appareil photo", "Telefono o fotocamera"),
    ("Imprimante", "Stampante"),
    ("Appareil", "Dispositivo"),
    (
        "Le son ne passera plus par cet appareil.",
        "L'audio non passerà più da questo dispositivo.",
    ),
    (
        "Plus aucune appli ne pourra se servir de cette caméra.",
        "Nessuna app potrà più usare questa fotocamera.",
    ),
    (
        "Les claviers, souris et casques Bluetooth ne marcheront plus.",
        "Tastiere, mouse e cuffie Bluetooth smetteranno di funzionare.",
    ),
    (
        "Il faudra vous connecter avec votre code ou votre mot de passe.",
        "Dovrai accedere con il PIN o la password.",
    ),
    (
        "Ce qui passe par cette carte réseau sera coupé, par exemple un VPN.",
        "Tutto ciò che passa da questa scheda di rete verrà interrotto, per esempio una VPN.",
    ),
    (
        "Ce qui se sert de cet appareil ne marchera plus.",
        "Ciò che usa questo dispositivo smetterà di funzionare.",
    ),
    (
        "Votre PC en a besoin : à laisser en marche.",
        "Il tuo PC ne ha bisogno: lascialo attivo.",
    ),
    (
        "Windows ne permet pas d'arrêter cet appareil.",
        "Windows non consente di disattivare questo dispositivo.",
    ),
    (
        "Débranché : branchez-le pour le régler.",
        "Scollegato: collegalo per modificarlo.",
    ),
    ("Désactivé par Balai", "Disattivato da Balai"),
    ("En marche", "Attivo"),
    ("Rechercher un appareil", "Cerca un dispositivo"),
    (
        "Aucun appareil ne correspond à « {} ».",
        "Nessun dispositivo corrisponde a «{}».",
    ),
    (
        "Montrer les appareils cachés",
        "Mostra dispositivi nascosti",
    ),
    (
        "Comme « Afficher les périphériques cachés » du Gestionnaire de périphériques",
        "Come «Mostra dispositivi nascosti» in Gestione dispositivi",
    ),
    (
        "Problème signalé par Windows",
        "Problema segnalato da Windows",
    ),
    (
        "Windows n'a pas trouvé de pilote pour cet appareil.",
        "Windows non ha trovato un driver per questo dispositivo.",
    ),
    (
        "Redémarrez le PC pour finir le changement.",
        "Riavvia il PC per completare la modifica.",
    ),
    (
        "Le pilote doit être réinstallé.",
        "Il driver deve essere reinstallato.",
    ),
    (
        "Le pilote est absent ou abîmé.",
        "Il driver manca o è danneggiato.",
    ),
    (
        "L'appareil ne peut pas démarrer.",
        "Il dispositivo non può avviarsi.",
    ),
    (
        "Pas assez de ressources libres pour cet appareil.",
        "Risorse libere insufficienti per questo dispositivo.",
    ),
    (
        "Sa configuration dans le registre est abîmée.",
        "La sua configurazione nel registro è danneggiata.",
    ),
    (
        "Il ne fonctionne pas correctement.",
        "Non funziona correttamente.",
    ),
    (
        "Windows l'a arrêté après un problème signalé par l'appareil.",
        "Windows lo ha arrestato dopo un problema segnalato dal dispositivo.",
    ),
    (
        "Son pilote a été bloqué, car il pose problème avec Windows.",
        "Il suo driver è stato bloccato perché crea problemi con Windows.",
    ),
    (
        "Windows ne peut pas vérifier la signature de son pilote.",
        "Windows non può verificare la firma del suo driver.",
    ),
    (
        "Windows signale un problème.",
        "Windows segnala un problema.",
    ),
    ("{} (code {})", "{} (codice {})"),
    ("Débranché", "Scollegato"),
    ("Arrêté", "Arrestato"),
    ("Pilote manquant", "Driver mancante"),
    ("Redémarrage nécessaire", "Riavvio necessario"),
    ("Problème", "Problema"),
    ("Pilote {}, du {}", "Driver {}, del {}"),
    ("Pilote {}", "Driver {}"),
    ("{0}/{1}/{2}", "{0}/{1}/{2}"),
    ("installé le {}", "installato il {}"),
    (
        "Votre clavier, votre souris ou un disque passe par cet appareil : à laisser en marche.",
        "La tastiera, il mouse o un disco passa da questo dispositivo: lascialo attivo.",
    ),
    (
        "Attention : Balai déconseille d'arrêter cet appareil. Si votre clavier, votre souris ou votre écran cesse de marcher, vous ne pourrez peut-être plus vous en servir pour le réactiver.",
        "Attenzione: Balai sconsiglia di disattivare questo dispositivo. Se la tastiera, il mouse o lo schermo smette di funzionare, potresti non riuscire a usarlo per riattivarlo.",
    ),
];

pub const NOUNS: &[(&str, &[&str])] = &[
    ("fichier", &["{} file", "{} file"]),
    ("dossier", &["{} cartella", "{} cartelle"]),
    ("lien", &["{} link", "{} link"]),
    ("autre", &["{} altro", "altri {}"]),
    ("copie", &["{} copia", "{} copie"]),
    ("logiciel", &["{} app", "{} app"]),
    ("composant", &["{} componente", "{} componenti"]),
    ("ligne", &["{} voce", "{} voci"]),
    ("raccourci", &["{} collegamento", "{} collegamenti"]),
    ("programme", &["{} programma", "{} programmi"]),
    ("jour", &["{} giorno", "{} giorni"]),
    ("mois", &["{} mese", "{} mesi"]),
    ("an", &["{} anno", "{} anni"]),
];
