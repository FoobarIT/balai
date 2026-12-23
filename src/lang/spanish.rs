//! Traductions espagnoles : texte français, puis texte espagnol.

pub const TEXTS: &[(&str, &str)] = &[
    ("Accueil", "Inicio"),
    ("Espace", "Espacio"),
    ("Nettoyer", "Limpiar"),
    ("Espace utilisé", "Espacio usado"),
    ("Carte", "Mapa"),
    ("Fichiers en double", "Archivos duplicados"),
    ("Déplacer un dossier", "Mover una carpeta"),
    ("Logiciels", "Aplicaciones"),
    ("Désinstaller", "Desinstalar"),
    ("Démarrage du PC", "Arranque del equipo"),
    ("Outils", "Herramientas"),
    ("Santé des disques", "Salud de los discos"),
    ("Forcer une suppression", "Forzar eliminación"),
    ("Options", "Opciones"),
    (
        "Retire un logiciel, puis cherche tout ce qu'il a oublié derrière lui.",
        "Quita una aplicación y luego busca todo lo que dejó atrás.",
    ),
    ("Logiciels installés", "Aplicaciones instaladas"),
    (
        "Logiciels mal désinstallés",
        "Aplicaciones mal desinstaladas",
    ),
    (
        "Recherche des fichiers inutiles…",
        "Buscando archivos innecesarios…",
    ),
    (
        "Recherche des fichiers en double…",
        "Buscando archivos duplicados…",
    ),
    ("Trier", "Revisar"),
    ("Mesure de l'espace utilisé…", "Midiendo el espacio usado…"),
    ("Voir", "Ver"),
    (
        "Lecture de l'état des disques…",
        "Leyendo el estado de los discos…",
    ),
    ("Choisir", "Elegir"),
    (
        "Recherche des logiciels mal désinstallés…",
        "Buscando aplicaciones mal desinstaladas…",
    ),
    ("Voir la liste", "Ver la lista"),
    ("Voir ce disque", "Ver este disco"),
    (
        "Dépendances JavaScript : se régénèrent avec npm install.",
        "Dependencias de JavaScript: se recuperan con npm install.",
    ),
    (
        "Probablement une compilation Rust : se nettoie avec cargo clean.",
        "Probablemente una compilación de Rust: se limpia con cargo clean.",
    ),
    (
        "Souvent des installateurs oubliés.",
        "Suelen ser instaladores olvidados.",
    ),
    (
        "Composants de Windows : ne pas supprimer à la main.",
        "Componentes de Windows: no los elimine a mano.",
    ),
    (
        "Cache de Windows Update : voir la page Nettoyer.",
        "Caché de Windows Update: consulte la página Limpiar.",
    ),
    (
        "Peut servir aux désinstallations : ne pas supprimer à la main.",
        "Puede hacer falta para desinstalar: no lo elimine a mano.",
    ),
    (
        "Fichiers temporaires : voir la page Nettoyer.",
        "Archivos temporales: consulte la página Limpiar.",
    ),
    (
        "Cache : généralement recréé automatiquement.",
        "Caché: normalmente se vuelve a crear automáticamente.",
    ),
    (
        "Probablement des jeux : à désinstaller depuis leur lanceur.",
        "Probablemente juegos: desinstálelos desde su plataforma de juegos.",
    ),
    (
        "Historique Git : contient vos versions, ne pas supprimer.",
        "Historial de Git: contiene sus versiones, no lo elimine.",
    ),
    (
        "Recherche du logiciel responsable",
        "Buscando la aplicación responsable",
    ),
    ("Fermeture des logiciels", "Cerrando aplicaciones"),
    (
        "Fichiers temporaires d'Internet",
        "Archivos temporales de Internet",
    ),
    ("Restes de vos logiciels", "Restos de sus aplicaciones"),
    (
        "Fichiers temporaires oubliés depuis plus d'un jour.",
        "Archivos temporales olvidados desde hace más de un día.",
    ),
    (
        "Chrome, Edge, Firefox… Vos mots de passe, favoris et historique sont conservés.",
        "Chrome, Edge, Firefox… Se conservan sus contraseñas, favoritos e historial.",
    ),
    ("Rapports de plantage", "Informes de errores"),
    (
        "Notes techniques écrites quand un logiciel s'est arrêté brutalement.",
        "Notas técnicas escritas cuando una aplicación se cerró de golpe.",
    ),
    ("Corbeille", "Papelera de reciclaje"),
    (
        "Ce que vous avez déjà jeté. Vous ne pourrez plus le récupérer.",
        "Lo que ya tiró. No podrá recuperarlo.",
    ),
    (
        "Dossiers « Temp » de vos disques",
        "Carpetas «Temp» de sus discos",
    ),
    (
        "Fichiers de plus d'un mois. Vérifiez que vous n'y rangez rien vous-même.",
        "Archivos de más de un mes. Compruebe que no guarda nada suyo ahí.",
    ),
    ("Cache des miniatures", "Caché de miniaturas"),
    (
        "Aperçus de l'Explorateur, recréés à la demande.",
        "Vistas previas del Explorador de archivos; se vuelven a crear cuando hacen falta.",
    ),
    (
        "Fichiers graphiques des jeux",
        "Archivos gráficos de los juegos",
    ),
    (
        "Recréés tout seuls. Vos jeux peuvent être plus lents au premier lancement.",
        "Se vuelven a crear solos. Sus juegos pueden ir más lentos la primera vez que los abra.",
    ),
    ("Caches de développement", "Cachés de desarrollo"),
    (
        "npm, pip et cargo. Les paquets seront retéléchargés au besoin.",
        "npm, pip y cargo. Los paquetes se descargarán de nuevo si hacen falta.",
    ),
    ("Temporaires de Windows", "Archivos temporales de Windows"),
    (
        "Contenu de Windows\\Temp datant de plus de 24 h.",
        "Contenido de Windows\\Temp de más de 24 h.",
    ),
    (
        "Téléchargements de Windows Update",
        "Descargas de Windows Update",
    ),
    (
        "Mises à jour déjà téléchargées. À éviter pendant une mise à jour.",
        "Actualizaciones ya descargadas. Evítelo durante una actualización.",
    ),
    ("Recherche approfondie", "Búsqueda a fondo"),
    (
        "Le disque annonce lui-même qu'il risque de tomber en panne.",
        "El propio disco avisa de que puede fallar.",
    ),
    (
        "Il n'accepte plus aucune écriture, pour protéger ce qu'il contient.",
        "Ya no admite escritura, para proteger lo que contiene.",
    ),
    (
        "Sa mémoire de secours, qui remplace les zones usées, est presque épuisée.",
        "Su memoria de reserva, que sustituye las zonas desgastadas, está casi agotada.",
    ),
    (
        "Certaines zones sont abîmées, ou n'ont pas pu être relues.",
        "Algunas zonas están dañadas o no se pudieron volver a leer.",
    ),
    (
        "Il arrive au bout de la durée de vie prévue par son fabricant.",
        "Está llegando al final de la vida útil prevista por su fabricante.",
    ),
    (
        "Il est très chaud en ce moment : vérifiez que l'air circule bien.",
        "Está muy caliente en este momento: compruebe que el aire circula bien.",
    ),
    ("SSD (sans pièce mobile)", "SSD (sin piezas móviles)"),
    ("Carte mémoire", "Tarjeta de memoria"),
    ("Disque virtuel", "Disco virtual"),
    (
        "Clé USB ou carte mémoire",
        "Memoria USB o tarjeta de memoria",
    ),
    ("Disque dur (à plateaux)", "Disco duro (de platos)"),
    ("Non précisé", "Sin especificar"),
    ("Recherche des fichiers", "Buscando archivos"),
    ("Première comparaison", "Primera comparación"),
    ("Comparaison du contenu", "Comparando el contenido"),
    (
        "Recherche des logiciels mal désinstallés",
        "Buscando aplicaciones mal desinstaladas",
    ),
    (
        "Ce dossier a changé pendant la copie. Rien n'a été déplacé : réessayez.",
        "Esta carpeta cambió durante la copia. No se ha movido nada: inténtelo de nuevo.",
    ),
    (
        "Un logiciel utilise ce dossier. Fermez-le, ainsi que les fenêtres ouvertes sur ce dossier, puis réessayez. Rien n'a été déplacé.",
        "Una aplicación está usando esta carpeta. Ciérrela, junto con las ventanas abiertas en esta carpeta, e inténtelo de nuevo. No se ha movido nada.",
    ),
    (
        "Un fichier n'a pas pu être copié. Rien n'a été déplacé.",
        "No se pudo copiar un archivo. No se ha movido nada.",
    ),
    (
        "Windows a refusé de créer le lien. Rien n'a été déplacé.",
        "Windows no permitió crear el vínculo. No se ha movido nada.",
    ),
    (
        "Ce dossier n'existe plus, ou Windows en refuse l'accès.",
        "Esta carpeta ya no existe o Windows deniega el acceso a ella.",
    ),
    (
        "Ce dossier est déjà un lien vers un autre endroit.",
        "Esta carpeta ya es un vínculo a otro lugar.",
    ),
    (
        "C'est un fichier : choisissez le dossier qui le contient.",
        "Es un archivo: elija la carpeta que lo contiene.",
    ),
    (
        "Windows ou un logiciel installé gère ce dossier. Pour un jeu, utilisez plutôt le déplacement prévu dans Steam, Epic Games ou l'appli Xbox.",
        "Windows o una aplicación instalada gestiona esta carpeta. Para un juego, use mejor la opción de mover de Steam, Epic Games o la aplicación Xbox.",
    ),
    (
        "Ce dossier est trop important pour être déplacé. Choisissez plutôt un dossier qui s'y trouve.",
        "Esta carpeta es demasiado importante para moverla. Elija mejor una carpeta que esté dentro.",
    ),
    (
        "Ce dossier contient les réglages d'un logiciel, qui pourrait ne plus marcher.",
        "Esta carpeta contiene la configuración de una aplicación, que podría dejar de funcionar.",
    ),
    (
        "OneDrive surveille ce dossier : le déplacer le retirerait du nuage.",
        "OneDrive supervisa esta carpeta: moverla la quitaría de la nube.",
    ),
    ("Mesure du dossier", "Midiendo la carpeta"),
    (
        "Windows refuse de lire une partie de ce dossier : il ne peut pas être déplacé.",
        "Windows no permite leer una parte de esta carpeta: no se puede mover.",
    ),
    (
        "Ce dossier contient des liens vers d'autres endroits : ils ne survivraient pas au déplacement.",
        "Esta carpeta contiene vínculos a otros lugares: dejarían de funcionar al moverla.",
    ),
    (
        "Ce dossier contient des fichiers qui sont seulement en ligne.",
        "Esta carpeta contiene archivos que solo están en línea.",
    ),
    ("Copie des fichiers", "Copiando archivos"),
    ("Vérification de la copie", "Comprobando la copia"),
    ("Libération de la place", "Liberando el espacio"),
    (
        "Un autre déplacement est en cours. Attendez qu'il finisse.",
        "Ya se está moviendo otra carpeta. Espere a que termine.",
    ),
    (
        "Balai a déjà déplacé ce dossier ici. Remettez-le d'abord à sa place.",
        "Balai ya movió esta carpeta aquí. Primero devuélvala a su sitio.",
    ),
    ("Mise en place du lien", "Creando el vínculo"),
    (
        "Windows a interrompu le déplacement. Vos fichiers sont intacts : rouvrez Balai pour les remettre à leur place.",
        "Windows interrumpió el traslado. Sus archivos están intactos: vuelva a abrir Balai para devolverlos a su sitio.",
    ),
    (
        "Il n'y a pas assez de place sur le disque d'origine.",
        "No hay espacio suficiente en el disco de origen.",
    ),
    ("Mise en place du dossier", "Colocando la carpeta"),
    ("Tous mes disques", "Todos mis discos"),
    ("Dossier personnel", "Carpeta personal"),
    ("Disque ", "Disco "),
    ("Autres fichiers", "Otros archivos"),
    (
        "Fichiers rangés ailleurs, et réserves que Windows garde pour fonctionner.",
        "Archivos guardados en otros lugares y espacio que Windows reserva para funcionar.",
    ),
    (
        "Tout ce qui n'entre pas dans les autres lignes.",
        "Todo lo que no entra en las demás líneas.",
    ),
    (
        "Souvent rempli de fichiers oubliés : un bon endroit où trier.",
        "Suele estar llena de archivos olvidados: un buen lugar para poner orden.",
    ),
    (
        "Vos fichiers personnels. À vous de choisir ce que vous gardez.",
        "Sus archivos personales. Usted elige qué conservar.",
    ),
    ("Logiciels et jeux", "Aplicaciones y juegos"),
    (
        "Pour gagner de la place, désinstallez ceux que vous n'utilisez plus.",
        "Para ganar espacio, desinstale lo que ya no use.",
    ),
    ("Données de vos logiciels", "Datos de sus aplicaciones"),
    (
        "Réglages et fichiers de travail de vos logiciels. La page Nettoyer enlève ce qui est inutile.",
        "Configuración y archivos de trabajo de sus aplicaciones. La página Limpiar quita lo innecesario.",
    ),
    ("Windows", "Windows"),
    (
        "Indispensable au fonctionnement du PC. N'y touchez pas.",
        "Indispensable para que el equipo funcione. No lo toque.",
    ),
    (
        "Tout ce que contient ce disque. La page Carte montre le détail.",
        "Todo lo que contiene este disco. La página Mapa muestra el detalle.",
    ),
    ("Analyse des dossiers", "Analizando carpetas"),
    ("Sécurité Windows", "Seguridad de Windows"),
    ("Désinstallation en cours", "Desinstalando"),
    ("Désinstallation par Windows", "Windows está desinstalando"),
    ("Préparation", "Preparando"),
    ("moins de 24 h", "menos de 24 h"),
    ("il y a {} min", "hace {} min"),
    ("il y a {} h", "hace {} h"),
    ("il y a {}", "hace {}"),
    (
        "Un disque entier ne se supprime pas.",
        "No se puede eliminar un disco entero.",
    ),
    (
        "Balai se trouve à cet endroit.",
        "Balai se encuentra en este lugar.",
    ),
    (
        "Windows en a besoin : Balai ne le supprime pas.",
        "Windows lo necesita: Balai no lo elimina.",
    ),
    (
        "C'est le dossier personnel d'un utilisateur de ce PC.",
        "Es la carpeta personal de un usuario de este equipo.",
    ),
    ("Envoi à la Corbeille", "Enviando a la Papelera"),
    ("Bureau", "Escritorio"),
    ("Documents", "Documentos"),
    ("Images", "Imágenes"),
    ("Vidéos", "Vídeos"),
    ("Musique", "Música"),
    ("Téléchargements", "Descargas"),
    ("Rien n'est coché", "No hay nada marcado"),
    ("Coché : {}", "Marcado: {}"),
    ("Lâchez-le ici.", "Suéltelo aquí."),
    ("Autre dossier…", "Otra carpeta…"),
    ("{} sur {}", "{} de {}"),
    ("Arrêt en cours…", "Deteniendo…"),
    ("Annuler", "Cancelar"),
    (
        "Fichier nécessaire à Windows ou à un logiciel",
        "Archivo necesario para Windows o para una aplicación",
    ),
    (
        "Une erreur interne a interrompu la recherche.",
        "Un error interno interrumpió la búsqueda.",
    ),
    (
        "Windows n'a pas laissé arrêter « {} ». Il faut peut-être des droits d'administrateur.",
        "Windows no permitió detener «{}». Quizá hagan falta permisos de administrador.",
    ),
    (
        "Windows refuse toujours. Redémarrez le PC, puis réessayez ici avant d'ouvrir autre chose.",
        "Windows sigue sin permitirlo. Reinicie el equipo e inténtelo de nuevo aquí antes de abrir otra cosa.",
    ),
    (
        "C'est fait ! « {} » est dans la Corbeille.",
        "¡Listo! «{}» está en la Papelera.",
    ),
    (
        "C'est fait ! « {} » est supprimé.",
        "¡Listo! Se ha eliminado «{}».",
    ),
    (
        "Pas encore supprimé : il reste un logiciel ouvert. Fermez-le, ou forcez son arrêt ci-dessous.",
        "Aún no se ha eliminado: queda una aplicación abierta. Ciérrela o fuerce su cierre aquí abajo.",
    ),
    (
        "Windows refuse de supprimer un fichier ou un dossier ? Balai ferme ce qui le bloque, puis le supprime.",
        "¿Windows no deja eliminar un archivo o una carpeta? Balai cierra lo que lo bloquea y luego lo elimina.",
    ),
    ("À traiter ensuite : {}", "A continuación: {}"),
    ("Passer au suivant", "Pasar al siguiente"),
    ("Utilisé par : {}", "En uso por: {}"),
    ("Relancer en administrateur", "Reabrir como administrador"),
    (
        "« {} » ira dans la Corbeille de Windows : vous pourrez le récupérer en cas d'erreur.",
        "«{}» irá a la Papelera de Windows: podrá recuperarlo en caso de error.",
    ),
    (
        "« {} » n'est pas sur un disque interne : il peut être supprimé définitivement, sans passer par la Corbeille.",
        "«{}» no está en un disco interno: puede eliminarse definitivamente, sin pasar por la Papelera.",
    ),
    (
        "\n\nAvant, Balai demandera à ces logiciels de se fermer : {}. Enregistrez votre travail.",
        "\n\nAntes, Balai pedirá a estas aplicaciones que se cierren: {}. Guarde su trabajo.",
    ),
    (
        "\n\nSi ce logiciel est encore installé, passez plutôt par la page Désinstaller.",
        "\n\nSi esta aplicación sigue instalada, use mejor la página Desinstalar.",
    ),
    ("Supprimer « {} » ?", "¿Eliminar «{}»?"),
    ("Mettre à la Corbeille", "Enviar a la Papelera"),
    ("Supprimer", "Eliminar"),
    (
        "« {} » sera arrêté tout de suite. Tout ce qui n'y est pas enregistré sera perdu.",
        "«{}» se cerrará de inmediato. Se perderá todo lo que no haya guardado ahí.",
    ),
    (
        "\n\nLa suppression reprendra ensuite.",
        "\n\nDespués continuará la eliminación.",
    ),
    ("Forcer l'arrêt ?", "¿Forzar el cierre?"),
    ("Forcer l'arrêt", "Forzar cierre"),
    ("Vérifier à nouveau", "Comprobar de nuevo"),
    ("Choisir un fichier…", "Elegir un archivo…"),
    ("Choisir un dossier…", "Elegir una carpeta…"),
    (
        "Choisissez ce que Windows refuse de supprimer",
        "Elija lo que Windows no deja eliminar",
    ),
    (
        "Glissez ici ce que Windows refuse de supprimer",
        "Arrastre aquí lo que Windows no deja eliminar",
    ),
    (
        "Un fichier ou un dossier. Rien n'est supprimé sans votre accord.",
        "Un archivo o una carpeta. No se elimina nada sin su permiso.",
    ),
    (
        "Cet élément n'existe plus, ou Windows en refuse l'accès.",
        "Este elemento ya no existe o Windows deniega el acceso a él.",
    ),
    ("Dans : {}", "En: {}"),
    (
        "Plus rien ne l'utilise : vous pouvez le supprimer.",
        "Ya nada lo está usando: puede eliminarlo.",
    ),
    (
        "Votre compte n'a pas le droit de modifier une partie du contenu ({}) : Windows peut demander l'accord d'un administrateur.",
        "Su cuenta no tiene permiso para modificar una parte del contenido ({}): Windows puede pedir la autorización de un administrador.",
    ),
    (
        "Ce dossier contient beaucoup de fichiers : la vérification a été rapide.",
        "Esta carpeta contiene muchos archivos: la comprobación ha sido rápida.",
    ),
    ("Fermer ses fenêtres", "Cerrar sus ventanas"),
    ("Fermer", "Cerrar"),
    (
        "Toujours ouvert : il attend peut-être votre réponse, par exemple pour enregistrer.",
        "Sigue abierta: quizá espera su respuesta, por ejemplo para guardar.",
    ),
    (
        "Il travaille sans fenêtre. Regardez s'il a une icône près de l'horloge.",
        "Funciona sin ventana. Mire si tiene un icono cerca del reloj.",
    ),
    (
        "C'est lui qui affiche vos dossiers.",
        "Es lo que muestra sus carpetas.",
    ),
    (
        "Il fait partie de Windows : Balai ne l'arrête pas de force. Si besoin, redémarrez le PC.",
        "Forma parte de Windows: Balai no fuerza su cierre. Si hace falta, reinicie el equipo.",
    ),
    (
        "Il faut des droits d'administrateur pour en savoir plus.",
        "Hacen falta permisos de administrador para saber más.",
    ),
    (
        "C'est ce logiciel. Attendez la fin de la recherche en cours, puis vérifiez à nouveau.",
        "Es esta misma aplicación. Espere a que termine la búsqueda en curso y compruebe de nuevo.",
    ),
    ("Utilise : {}", "Usa: {}"),
    ("et {}", "y {}"),
    ("{} de fichiers inutiles", "{} de archivos innecesarios"),
    ("Aucun fichier inutile", "Ningún archivo innecesario"),
    (
        "Des restes laissés par Windows et vos logiciels.",
        "Restos que dejaron Windows y sus aplicaciones.",
    ),
    (
        "Recherche des fichiers inutiles",
        "Buscando archivos innecesarios",
    ),
    ("Nettoyage", "Limpiando"),
    (
        "Une erreur interne a interrompu l'opération.",
        "Un error interno interrumpió la operación.",
    ),
    (
        "Des fichiers dont Windows et vos logiciels n'ont plus besoin.",
        "Archivos que Windows y sus aplicaciones ya no necesitan.",
    ),
    ("Rechercher à nouveau", "Buscar de nuevo"),
    (
        "Nécessaire pour les catégories réservées à l'administrateur",
        "Necesario para las categorías reservadas al administrador",
    ),
    ("Disques à nettoyer", "Discos que limpiar"),
    ("Rien à enlever pour l'instant", "Nada que quitar por ahora"),
    ("Nettoyer ({})", "Limpiar ({})"),
    (
        "{} vont être effacés pour de bon. Vos documents, vos photos et vos mots de passe ne sont pas concernés.",
        "Se borrarán {} definitivamente. Sus documentos, fotos y contraseñas no se verán afectados.",
    ),
    (
        "\n\nLa Corbeille sera aussi vidée : ce que vous y avez mis ne pourra plus être récupéré.",
        "\n\nTambién se vaciará la Papelera: ya no podrá recuperar lo que haya en ella.",
    ),
    (
        "\n\nEncore ouvert : {}. Enregistrez votre travail et fermez-le d'abord, sinon une partie des fichiers restera en place.",
        "\n\nTodavía en uso: {}. Primero guarde su trabajo y cierre lo que siga abierto; si no, una parte de los archivos se quedará donde está.",
    ),
    ("Nettoyer maintenant ?", "¿Limpiar ahora?"),
    ("administrateur", "administrador"),
    ("rien à enlever", "nada que quitar"),
    ("C'est fait ! {} libérés.", "¡Listo! Espacio liberado: {}."),
    (
        " {} en cours d'utilisation : laissés en place, sans gravité.",
        " {} en uso, sin tocar: no pasa nada.",
    ),
    (
        "« {} » prend le plus de place : {}",
        "«{}» es lo que más espacio ocupa: {}",
    ),
    (
        "{} de plus qu'{}, surtout dans : {}",
        "{} más que {}, sobre todo en: {}",
    ),
    (
        "Vos plus gros fichiers pèsent {} au total.",
        "Sus archivos más grandes ocupan {} en total.",
    ),
    (
        "Aucun gros fichier personnel à signaler.",
        "Ningún archivo personal grande que señalar.",
    ),
    (
        "Une erreur interne a interrompu l'analyse.",
        "Un error interno interrumpió el análisis.",
    ),
    (
        "Une erreur interne a interrompu la suppression.",
        "Un error interno interrumpió la eliminación.",
    ),
    (
        "Où est passée la place, et ce que vous pouvez y faire.",
        "Adónde se ha ido el espacio y qué puede hacer al respecto.",
    ),
    (
        "Non compté, car illisible sans droits d'administrateur : {}.",
        "Sin contar, por no poder leerse sin permisos de administrador: {}.",
    ),
    ("Vue d'ensemble", "Vista general"),
    ("Ce qui a grossi", "Lo que ha crecido"),
    ("Gros fichiers", "Archivos grandes"),
    ("Alertes ({})", "Alertas ({})"),
    ("Dossiers", "Carpetas"),
    ("Refaire l'analyse", "Repetir el análisis"),
    (
        "Rien n'est encore analysé",
        "Todavía no se ha analizado nada",
    ),
    (
        "Balai mesure vos dossiers pour montrer ce qui prend de la place. Rien n'est supprimé.",
        "Balai mide sus carpetas para mostrar qué ocupa espacio. No se elimina nada.",
    ),
    ("Analyse rapide", "Análisis rápido"),
    (
        "La même analyse, mais l'espace utilisé est mesuré bien plus vite. Les fichiers en double prennent autant de temps. Windows demandera votre accord, puis Balai se rouvrira en administrateur.",
        "El mismo análisis, pero el espacio usado se mide mucho más rápido. Los archivos duplicados tardan lo mismo. Windows le pedirá permiso y Balai se volverá a abrir como administrador.",
    ),
    (
        "Lit directement la liste des fichiers du disque, en quelques secondes. Windows demandera votre accord, puis Balai se rouvrira en administrateur.",
        "Lee directamente la lista de archivos del disco, en unos segundos. Windows le pedirá permiso y Balai se volverá a abrir como administrador.",
    ),
    ("Trop long ?", "¿Tarda demasiado?"),
    ("Analyser tous mes disques", "Analizar todos mis discos"),
    ("Choisir un autre endroit…", "Elegir otro lugar…"),
    (
        "C'est la première analyse de cet endroit. Refaites-en une dans quelques jours : vous verrez ici ce qui a grossi entre-temps.",
        "Es el primer análisis de este lugar. Haga otro dentro de unos días: aquí verá lo que ha crecido mientras tanto.",
    ),
    (
        "Aucune analyse passée n'a été gardée. Refaites l'analyse pour en garder une.",
        "No se ha guardado ningún análisis anterior. Repita el análisis para guardar uno.",
    ),
    (
        "Comparer avec l'analyse faite",
        "Comparar con el análisis hecho",
    ),
    ("Ce qui a diminué", "Lo que ha disminuido"),
    (
        "Signaler un dossier qui pèse au moins",
        "Avisar de una carpeta que ocupe al menos",
    ),
    (
        "la moyenne de ses voisins, et plus de",
        "el promedio de sus vecinas, y más de",
    ),
    (
        "Aucun dossier disproportionné avec ces réglages.",
        "Ninguna carpeta desproporcionada con estos ajustes.",
    ),
    (
        "Vos dossiers en un coup d'œil. Cliquez sur une bulle pour y entrer.",
        "Sus carpetas de un vistazo. Haga clic en una burbuja para entrar.",
    ),
    ("Affichage", "Visualización"),
    ("Liste des liens ({})", "Lista de vínculos ({})"),
    ("Dossier vide ou illisible.", "Carpeta vacía o ilegible."),
    (
        "Fichiers placés directement ici",
        "Archivos guardados directamente aquí",
    ),
    (
        "Aucun gros fichier à signaler.",
        "Ningún archivo grande que señalar.",
    ),
    (
        "Cochez ceux dont vous n'avez plus besoin. À droite : leur âge et leur taille.",
        "Marque los que ya no necesite. A la derecha: su antigüedad y su tamaño.",
    ),
    ("Mettre à la Corbeille ({})", "Enviar a la Papelera ({})"),
    (
        "{} ({}) à jeter. En cas d'erreur, vous pourrez les récupérer dans la Corbeille de Windows.",
        "Para tirar: {} ({}). En caso de error, podrá recuperarlo todo en la Papelera de Windows.",
    ),
    ("Mettre à la Corbeille ?", "¿Enviar a la Papelera?"),
    ("Détail", "Detalle"),
    ("Simple", "Simple"),
    ("Normal", "Normal"),
    ("Complet", "Completo"),
    ("Couleurs", "Colores"),
    ("Par dossier", "Por carpeta"),
    ("Par poids", "Por tamaño"),
    (
        "Du violet au rouge, selon la place occupée",
        "Del violeta al rojo, según el espacio ocupado",
    ),
    ("Petits noms", "Nombres pequeños"),
    (
        "Écrit aussi le nom des petites bulles",
        "Escribe también el nombre de las burbujas pequeñas",
    ),
    ("Animations", "Animaciones"),
    (
        "Décochez pour une carte fixe, qui consomme moins",
        "Desmarque para un mapa fijo, que consume menos",
    ),
    ("Liens entre dossiers", "Vínculos entre carpetas"),
    (
        "Trait pointillé : un dossier qui renvoie vers un autre. Point rouge : un lien cassé.",
        "Línea discontinua: una carpeta que lleva a otra. Punto rojo: un vínculo roto.",
    ),
    (
        "Un lien renvoie vers un autre dossier. Il ne prend pas de place.",
        "Un vínculo lleva a otra carpeta. No ocupa espacio.",
    ),
    (
        "Aucun lien dans ce dossier.",
        "Ningún vínculo en esta carpeta.",
    ),
    ("Actif", "Activo"),
    ("Cassé", "Roto"),
    ("Réseau, non vérifié", "Red, sin comprobar"),
    ("Où il est", "Dónde está"),
    (
        "Montre le dossier qui contient ce lien",
        "Muestra la carpeta que contiene este vínculo",
    ),
    (
        "Ce dossier n'est pas sur la carte",
        "Esta carpeta no está en el mapa",
    ),
    ("Où il mène", "Adónde lleva"),
    ("Ouvrir", "Abrir"),
    ("Corbeille du disque {}", "Papelera del disco {}"),
    ("Presque aussi rempli qu'{}", "Casi tan lleno como {}"),
    ("{} de plus qu'{}", "{} más que {}"),
    ("{} de moins qu'{}", "{} menos que {}"),
    (
        "Seuls les changements de plus de 100 Mo sont détaillés.",
        "Solo se detallan los cambios de más de 100 MB.",
    ),
    ("Pas analysé ce jour-là : {}", "Sin analizar ese día: {}"),
    ("Ce dossier n'existe plus.", "Esta carpeta ya no existe."),
    ("Pèse maintenant {} en tout.", "Ahora ocupa {} en total."),
    (
        "Sans compter les autres lignes.",
        "Sin contar las demás líneas.",
    ),
    (
        "Gros fichier récent : {} ({})",
        "Archivo grande reciente: {} ({})",
    ),
    (
        "Vous pouvez la vider depuis la page Nettoyer.",
        "Puede vaciarla desde la página Limpiar.",
    ),
    (
        "Géré par Windows, souvent à cause de ses mises à jour. N'y touchez pas.",
        "Gestionado por Windows, a menudo por sus actualizaciones. No lo toque.",
    ),
    ("Désinstaller des logiciels", "Desinstalar aplicaciones"),
    (
        "bien plus gros que le reste",
        "mucho más grande que el resto",
    ),
    ("Surtout dans : {} ({})", "Sobre todo en: {} ({})"),
    ("Explorer", "Explorar"),
    (
        "« {} » pèse {} × la moyenne de ses {} voisins. Ce dossier occupe {} % de l'espace analysé.",
        "«{}» ocupa {} × el promedio de sus {} vecinas. Esta carpeta representa el {} % del espacio analizado.",
    ),
    (
        "Dossier système : ne pas le supprimer à la main.",
        "Carpeta del sistema: no la elimine a mano.",
    ),
    ("plus de 1000", "más de 1000"),
    (
        "C'est fait ! {} dans la Corbeille. Pour libérer la place, videz-la depuis la page Nettoyer.",
        "¡Listo! {} en la Papelera. Para liberar el espacio, vacíela desde la página Limpiar.",
    ),
    (" Échec pour {}, dont {}.", " Error con {}, incluido {}."),
    (
        "Un disque risque de tomber en panne : {}. Copiez vos fichiers importants ailleurs dès maintenant.",
        "Un disco puede fallar pronto: {}. Copie ya sus archivos importantes en otro lugar.",
    ),
    (
        "Un disque risque de tomber en panne",
        "Un disco puede fallar pronto",
    ),
    ("Un disque est à surveiller", "Hay que vigilar un disco"),
    (
        "Vos disques ne disent rien de leur santé",
        "Sus discos no informan de su salud",
    ),
    (
        "Vos disques sont en bonne santé",
        "Sus discos están en buen estado",
    ),
    (
        "Marque, numéro de série, température et usure de chaque disque.",
        "Marca, número de serie, temperatura y desgaste de cada disco.",
    ),
    (
        "Ce que chaque disque dit de lui-même, pour être prévenu avant une panne.",
        "Lo que cada disco dice de sí mismo, para avisarle antes de un fallo.",
    ),
    (
        "Impossible de lire l'état des disques.",
        "No se puede leer el estado de los discos.",
    ),
    (
        "Un disque en bonne santé peut quand même tomber en panne sans prévenir : gardez toujours une copie de vos fichiers importants.",
        "Incluso un disco en buen estado puede fallar sin avisar: guarde siempre una copia de sus archivos importantes.",
    ),
    ("Disque sans nom", "Disco sin nombre"),
    ("En bonne santé", "En buen estado"),
    ("À surveiller", "Vigilar"),
    ("À remplacer", "Reemplazar"),
    ("État inconnu", "Estado desconocido"),
    (
        "Gardez une copie de vos fichiers importants, et revenez voir de temps en temps.",
        "Guarde una copia de sus archivos importantes y vuelva a mirar de vez en cuando.",
    ),
    (
        "Copiez vos fichiers importants ailleurs dès maintenant, puis faites remplacer ce disque.",
        "Copie ya sus archivos importantes en otro lugar y haga que le reemplacen este disco.",
    ),
    (
        "Ce disque ne donne pas son état de santé. C'est courant pour les clés USB et les disques externes.",
        "Este disco no informa de su estado de salud. Es habitual en las memorias USB y los discos externos.",
    ),
    ("Marque", "Marca"),
    ("Modèle", "Modelo"),
    ("Numéro de série", "Número de serie"),
    ("Copier", "Copiar"),
    (
        "Utile pour faire jouer la garantie",
        "Útil para reclamar la garantía",
    ),
    ("Type", "Tipo"),
    ("Connexion", "Conexión"),
    ("Taille", "Tamaño"),
    ("Température", "Temperatura"),
    ("Usure", "Desgaste"),
    (
        "Calculée par le disque : ce qu'il a déjà écrit, comparé à ce que son fabricant a prévu",
        "Calculado por el disco: lo que ya ha escrito, comparado con lo que previó su fabricante",
    ),
    ("Temps allumé", "Tiempo encendido"),
    ("Données écrites", "Datos escritos"),
    ("Zones abîmées", "Zonas dañadas"),
    ("Micrologiciel", "Firmware"),
    ("{} h", "{} h"),
    ("{} h, soit {}", "{} h, es decir, {}"),
    ("{} de fichiers en double", "{} de archivos duplicados"),
    ("Aucun doublon inutile", "Ningún duplicado innecesario"),
    (
        "Les mêmes fichiers, enregistrés plusieurs fois.",
        "Los mismos archivos, guardados varias veces.",
    ),
    (
        "Les mêmes photos, vidéos ou documents, enregistrés plusieurs fois.",
        "Las mismas fotos, vídeos o documentos, guardados varias veces.",
    ),
    (
        "Aucun fichier en double ici. Tout est en ordre !",
        "No hay archivos duplicados aquí. ¡Todo en orden!",
    ),
    ("Où chercher des doublons ?", "¿Dónde buscar duplicados?"),
    (
        "Choisissez un endroit en haut, puis cliquez sur « Rechercher ». Rien n'est supprimé : vous verrez d'abord la liste.",
        "Elija un lugar arriba y haga clic en «Buscar». No se elimina nada: primero verá la lista.",
    ),
    (
        "{} à jeter. Un exemplaire de chaque fichier est gardé. En cas d'erreur, vous pourrez récupérer les autres dans la Corbeille de Windows.",
        "Para tirar: {}. Se conserva un ejemplar de cada archivo. En caso de error, podrá recuperar los demás en la Papelera de Windows.",
    ),
    ("Jeter les copies en trop ?", "¿Tirar las copias sobrantes?"),
    ("Rechercher", "Buscar"),
    ("Chercher dans", "Buscar en"),
    ("Taille minimale", "Tamaño mínimo"),
    (
        "Ignorer les fichiers de logiciels (recommandé)",
        "Ignorar los archivos de aplicaciones (recomendado)",
    ),
    (
        "AppData, .git, node_modules, .cargo…, et les .dll, .lib, .sys partout",
        "AppData, .git, node_modules, .cargo…, y los .dll, .lib, .sys en todas partes",
    ),
    (
        "Attention : chaque logiciel a besoin de sa propre copie de certains fichiers. Supprimer ces doublons peut empêcher des logiciels de fonctionner.",
        "Atención: cada aplicación necesita su propia copia de ciertos archivos. Eliminar estos duplicados puede impedir que algunas aplicaciones funcionen.",
    ),
    (
        "{} en plusieurs exemplaires, mais sans doute utiles là où ils sont : plusieurs packs de sons, projets ou jeux partagent souvent les mêmes fichiers.",
        "{} con varios ejemplares, pero seguramente necesarios donde están: los paquetes de sonidos, proyectos o juegos suelen compartir los mismos archivos.",
    ),
    ("Les masquer", "Ocultarlos"),
    ("Les afficher", "Mostrarlos"),
    (
        "{} à récupérer : {} en plusieurs exemplaires",
        "{} por liberar: {} con varios ejemplares",
    ),
    ("Garder", "Conservar"),
    ("Cocher les copies en trop", "Marcar las copias sobrantes"),
    (
        "Un exemplaire de chaque fichier reste décoché, ainsi que les copies qui semblent utiles",
        "Un ejemplar de cada archivo queda sin marcar, al igual que las copias que parecen útiles",
    ),
    ("Tout décocher", "Desmarcar todo"),
    (
        "Par sécurité, {} laissée en place : un fichier a changé depuis la recherche.",
        "Por seguridad, {} sin tocar: un archivo cambió después de la búsqueda.",
    ),
    (
        "Le logiciel voit que ces fichiers sont identiques, pas s'ils vous sont utiles. Dans le doute, gardez-les.",
        "La aplicación ve que estos archivos son idénticos, no si le son útiles. En caso de duda, consérvelos.",
    ),
    ("Sauvegarde ?", "¿Copia de seguridad?"),
    ("Utile ici ?", "¿Útil aquí?"),
    (
        "Il faut garder au moins un exemplaire de chaque fichier.",
        "Hay que conservar al menos un ejemplar de cada archivo.",
    ),
    ("Le même fichier, {} fois", "El mismo archivo, {} veces"),
    (
        "sans doute utile à chaque endroit",
        "seguramente útil en cada lugar",
    ),
    (
        "sans doute une copie de sauvegarde",
        "seguramente una copia de seguridad",
    ),
    ("{} à récupérer", "{} por liberar"),
    ("Gardé", "Se conserva"),
    ("le mieux rangé", "el mejor ubicado"),
    ("le plus ancien", "el más antiguo"),
    ("Tout", "Todo"),
    ("Audio", "Audio"),
    ("Archives et installateurs", "Comprimidos e instaladores"),
    ("à vérifier vous-même", "compruébelo usted"),
    (
        "{} à vérifier vous-même : rien ne dit qu'une copie est de trop. Balai ne coche jamais ces cas.",
        "{} por comprobar usted mismo: nada indica que sobre una copia. Balai nunca marca estos casos.",
    ),
    ("le plus récent", "el más reciente"),
    ("le chemin le plus court", "el de ruta más corta"),
    ("Résultats", "Resultados"),
    ("Vos disques", "Sus discos"),
    ("Disque {}", "Disco {}"),
    ("Presque plein", "Casi lleno"),
    ("{} libres sur {}", "{} libres de {}"),
    ("Voir ce qui prend de la place", "Ver qué ocupa espacio"),
    ("Vous avez libéré {}", "Ha liberado {}"),
    ("Analyse en cours…", "Analizando…"),
    (
        "Cela peut prendre quelques minutes. Vous pouvez continuer à utiliser votre PC.",
        "Puede tardar unos minutos. Puede seguir usando su equipo.",
    ),
    (
        "De la place gagnée pour de bon, depuis l'ouverture de Balai.",
        "Espacio ganado definitivamente desde que abrió Balai.",
    ),
    ("Résultat de l'analyse", "Resultado del análisis"),
    (
        "L'analyse n'a rien supprimé. C'est toujours vous qui décidez.",
        "El análisis no ha eliminado nada. Siempre decide usted.",
    ),
    (
        "Faisons de la place sur votre PC",
        "Hagamos espacio en su equipo",
    ),
    (
        "L'analyse ne supprime rien. C'est toujours vous qui décidez ensuite.",
        "El análisis no elimina nada. Después, siempre decide usted.",
    ),
    ("Arrêter l'analyse", "Detener el análisis"),
    ("Analyser mon PC", "Analizar mi equipo"),
    ("Recherche interrompue.", "Búsqueda interrumpida."),
    ("Commencez par là", "Empiece por aquí"),
    (
        "Aucun logiciel mal désinstallé",
        "Ninguna aplicación mal desinstalada",
    ),
    (
        "1 logiciel mal désinstallé",
        "1 aplicación mal desinstalada",
    ),
    (
        "{} logiciels mal désinstallés",
        "{} aplicaciones mal desinstaladas",
    ),
    (
        "Windows ne garde pas de trace de logiciels disparus.",
        "Windows no guarda rastros de aplicaciones desaparecidas.",
    ),
    (
        "Ils ne sont plus là, mais Windows en garde des traces.",
        "Ya no están, pero Windows guarda rastros de ellas.",
    ),
    (
        "Ces logiciels ne sont plus sur votre PC, mais Windows en garde des traces.",
        "Estas aplicaciones ya no están en su equipo, pero Windows guarda rastros de ellas.",
    ),
    ("Voir les sauvegardes", "Ver las copias de seguridad"),
    (
        "Double-cliquez sur une sauvegarde pour tout remettre",
        "Haga doble clic en una copia de seguridad para restaurarlo todo",
    ),
    (
        "Certaines traces concernent tous les comptes du PC : il faut l'accord d'un administrateur.",
        "Algunos rastros afectan a todas las cuentas del equipo: hace falta la autorización de un administrador.",
    ),
    ("Retirer les traces ({})", "Quitar los rastros ({})"),
    (
        "Rien à signaler : aucun logiciel mal désinstallé.",
        "Nada que señalar: ninguna aplicación mal desinstalada.",
    ),
    ("Retirer ces traces ?", "¿Quitar estos rastros?"),
    ("Retirer", "Quitar"),
    (
        "Ce logiciel a installé un pilote ({}). Je n'y touche pas : l'enlever à la main peut bloquer un appareil. Pour le retirer, réinstallez le logiciel depuis le site de son éditeur, puis désinstallez-le.",
        "Esta aplicación instaló un controlador ({}). No lo toco: quitarlo a mano puede dejar un dispositivo sin funcionar. Para quitarlo, reinstale la aplicación desde el sitio web de su editor y luego desinstálela.",
    ),
    (
        "Retirer aussi ses réglages",
        "Quitar también su configuración",
    ),
    (
        "Mettre aussi ses réglages à la Corbeille ({})",
        "Enviar también su configuración a la Papelera ({})",
    ),
    (
        "Ils peuvent contenir des sauvegardes ou des préférences",
        "Puede contener datos guardados o preferencias",
    ),
    ("Voir le détail", "Ver el detalle"),
    ("Chercher plus loin", "Buscar más a fondo"),
    (
        "Cherche ses services, ses tâches et ses fichiers rangés ailleurs",
        "Busca sus servicios, sus tareas y sus archivos guardados en otros lugares",
    ),
    ("À vérifier", "Por comprobar"),
    (
        "Un travail est en cours sur une autre page. Attendez qu'il finisse.",
        "Hay un trabajo en curso en otra página. Espere a que termine.",
    ),
    ("Fermer Balai à la fin ?", "¿Cerrar Balai al terminar?"),
    (
        "Balai travaille encore sur vos fichiers. Le couper maintenant laisserait ce travail à moitié fait. Il peut se fermer tout seul dès qu'il a fini.",
        "Balai todavía está trabajando con sus archivos. Cerrarlo ahora dejaría el trabajo a medias. Puede cerrarse solo en cuanto termine.",
    ),
    ("Fermer à la fin", "Cerrar al terminar"),
    ("Tout cocher", "Marcar todo"),
    (
        "Ces éléments portent le nom du logiciel ou la signature de son éditeur. Cochez ceux dont vous n'avez plus besoin.",
        "Estos elementos llevan el nombre de la aplicación o la firma de su editor. Marque los que ya no necesite.",
    ),
    ("Dossier restant : {}", "Carpeta restante: {}"),
    ("Dossier disparu : {}", "Carpeta desaparecida: {}"),
    ("Liste des logiciels : {}", "Lista de aplicaciones: {}"),
    ("Démarrage du PC : {}", "Arranque del equipo: {}"),
    ("Raccourci : {}", "Acceso directo: {}"),
    ("Service : {}", "Servicio: {}"),
    ("Tâche planifiée : {}", "Tarea programada: {}"),
    ("Autorisation du pare-feu", "Permiso del firewall"),
    ("Registre : {}", "Registro: {}"),
    ("Réglages : {} ({})", "Configuración: {} ({})"),
    (
        "Réglages dans le registre : {}",
        "Configuración en el registro: {}",
    ),
    (
        "{} dans la liste des logiciels",
        "{} en la lista de aplicaciones",
    ),
    ("{} dans le démarrage du PC", "{} en el arranque del equipo"),
    ("{} en arrière-plan", "{} en segundo plano"),
    (
        "{} dans les réglages de Windows",
        "{} en la configuración de Windows",
    ),
    (
        "le dossier du logiciel ({})",
        "la carpeta de la aplicación ({})",
    ),
    ("Il reste {}.", "Todavía queda: {}."),
    (
        "Il ne reste que ses réglages.",
        "Solo queda su configuración.",
    ),
    (
        "Ces éléments semblent liés à ce logiciel.",
        "Estos elementos parecen relacionados con esta aplicación.",
    ),
    (
        "{}.\n\nLes raccourcis iront à la Corbeille. Le reste est sauvegardé avant d'être retiré : vous pourrez tout remettre.\n\nSi l'un de ces logiciels est sur un disque débranché, annulez et rebranchez-le d'abord.",
        "{}.\n\nLos accesos directos irán a la Papelera. Del resto se guarda una copia de seguridad antes de quitarlo: podrá restaurarlo todo.\n\nSi una de estas aplicaciones está en un disco desconectado, cancele y vuelva a conectarlo primero.",
    ),
    (
        "\n\nVous avez aussi coché des réglages ({}). Ils peuvent contenir des sauvegardes : ils resteront dans la Corbeille tant que vous ne la videz pas.",
        "\n\nTambién ha marcado configuración ({}). Puede contener datos guardados: se quedará en la Papelera mientras no la vacíe.",
    ),
    (
        "C'est fait ! Traces retirées : {}.",
        "¡Listo! Rastros quitados: {}.",
    ),
    (
        "Windows n'a pas tout laissé retirer pour : {}. Une partie est peut-être encore utilisée, ou réservée à l'administrateur.",
        "Windows no permitió quitarlo todo en: {}. Quizá una parte siga en uso o esté reservada al administrador.",
    ),
    (
        "Retrait annulé : rien n'a changé.",
        "Operación cancelada: no ha cambiado nada.",
    ),
    ("{}, soit {} % de ce dossier", "{}, el {} % de esta carpeta"),
    ("Liens cassés : {}", "Vínculos rotos: {}"),
    (
        "Cliquez pour revenir en arrière",
        "Haga clic para volver atrás",
    ),
    ("De « {} » vers « {} »", "De «{}» a «{}»"),
    ("Cliquez pour en savoir plus", "Haga clic para saber más"),
    ("Lien entre dossiers", "Vínculo entre carpetas"),
    (
        "C'est un raccourci créé dans Windows : l'ouvrir revient à ouvrir le vrai dossier.",
        "Es un atajo creado en Windows: abrirlo equivale a abrir la carpeta real.",
    ),
    (
        "Les fichiers n'existent qu'une fois. Si vous supprimez le vrai dossier, le lien ne marchera plus.",
        "Los archivos solo existen una vez. Si elimina la carpeta real, el vínculo dejará de funcionar.",
    ),
    ("Rangé dans {}", "Guardado en {}"),
    (
        "Et {} de plus dans la liste des liens",
        "Y {} más en la lista de vínculos",
    ),
    (
        "Cliquez pour voir ce qu'il contient",
        "Haga clic para ver lo que contiene",
    ),
    (
        "Ouvrir dans l'Explorateur",
        "Abrir en el Explorador de archivos",
    ),
    ("Copier le chemin", "Copiar la ruta"),
    ("Autres", "Otros"),
    ("Fichiers", "Archivos"),
    ("Forcer la suppression", "Forzar eliminación"),
    (
        "Un déplacement a été interrompu la dernière fois. Ce dossier est de retour à sa place, au complet : {}.",
        "La última vez se interrumpió un traslado. Esta carpeta ha vuelto a su sitio, completa: {}.",
    ),
    (
        "Une erreur interne a interrompu le déplacement.",
        "Un error interno interrumpió el traslado.",
    ),
    (
        "Annulé : rien n'a bougé.",
        "Cancelado: no se ha movido nada.",
    ),
    (
        "C'est fait ! « {} » est sur le {}, et {} sont libérés. Vous le retrouvez au même endroit qu'avant.",
        "¡Listo! «{}» está en el {}. Espacio liberado: {}. Encontrará la carpeta en el mismo lugar que antes.",
    ),
    (
        "« {} » est de retour à sa place.",
        "«{}» ha vuelto a su sitio.",
    ),
    (
        "L'ancien dossier est effacé.",
        "Se ha borrado la carpeta antigua.",
    ),
    (
        "\n\nWindows n'a pas laissé effacer une partie de l'ancien dossier, devenu inutile : {}",
        "\n\nWindows no permitió borrar una parte de la carpeta antigua, que ya no hace falta: {}",
    ),
    (
        "Un disque est plein ? Envoyez un gros dossier sur un autre, sans rien casser.",
        "¿Un disco está lleno? Envíe una carpeta grande a otro, sin estropear nada.",
    ),
    ("Il faut un second disque", "Hace falta un segundo disco"),
    (
        "Balai n'a trouvé qu'un seul disque interne sur ce PC. Les clés USB et les disques du réseau ne conviennent pas : une fois débranchés, vos logiciels ne trouveraient plus rien.",
        "Balai solo ha encontrado un disco interno en este equipo. Las memorias USB y los discos de red no sirven: una vez desconectados, sus aplicaciones ya no encontrarían nada.",
    ),
    (
        "Glissez ici le dossier à déplacer",
        "Arrastre aquí la carpeta que quiere mover",
    ),
    (
        "Vos logiciels le retrouveront au même endroit. Vous pourrez revenir en arrière.",
        "Sus aplicaciones la encontrarán en el mismo lugar. Podrá dar marcha atrás.",
    ),
    ("Vos plus gros dossiers", "Sus carpetas más grandes"),
    ("À déplacer : {}", "Para mover: {}"),
    ("Déplacer ({})", "Mover ({})"),
    ("Choisir un autre dossier", "Elegir otra carpeta"),
    ("Où l'envoyer ?", "¿Adónde enviarla?"),
    (
        "Aucun autre disque interne ne convient.",
        "Ningún otro disco interno sirve.",
    ),
    (
        "Il ira dans « {} ». À son ancienne place, un lien mènera vers lui.",
        "Irá a «{}». En su antiguo sitio, un vínculo llevará hasta ella.",
    ),
    ("Déjà déplacés", "Ya movidas"),
    ("Remettre à sa place", "Devolver a su sitio"),
    ("Finir d'effacer l'ancien", "Terminar de borrar la antigua"),
    ("Introuvable", "No se encuentra"),
    ("Rangé dans « {} »", "Guardada en «{}»"),
    (
        "Le déplacement a réussi, mais l'ancien dossier prend encore de la place.",
        "El traslado salió bien, pero la carpeta antigua todavía ocupa espacio.",
    ),
    (
        "Il devrait être dans « {} ». Ce disque est-il bien branché ?",
        "Debería estar en «{}». ¿Está conectado ese disco?",
    ),
    ("Déplacer « {} » ?", "¿Mover «{}»?"),
    (
        "Fermez d'abord les logiciels qui l'utilisent. L'original n'est effacé qu'une fois la copie vérifiée, et vous pourrez le remettre à sa place.\n\nSi ce PC a plusieurs comptes, les autres pourront peut-être ouvrir ce dossier.",
        "Primero cierre las aplicaciones que la usan. La original solo se borra una vez comprobada la copia, y podrá devolverla a su sitio.\n\nSi este equipo tiene varias cuentas, quizá las demás puedan abrir esta carpeta.",
    ),
    ("Déplacer", "Mover"),
    ("Remettre « {} » à sa place ?", "¿Devolver «{}» a su sitio?"),
    (
        "Il reviendra sur le {}, où il reprendra de la place. Fermez d'abord les logiciels qui l'utilisent.",
        "Volverá al {}, donde ocupará espacio de nuevo. Primero cierre las aplicaciones que la usan.",
    ),
    ("{} libres", "{} libres"),
    ("Pas assez de place", "Espacio insuficiente"),
    ("disque {}", "disco {}"),
    ("Mises à jour", "Actualizaciones"),
    ("Vous avez la version {}.", "Tiene la versión {}."),
    (
        "À chaque lancement, le logiciel demande à GitHub le numéro de la dernière version. Rien n'est installé sans vous.",
        "Cada vez que se abre, la aplicación pregunta a GitHub el número de la última versión. No se instala nada sin usted.",
    ),
    ("C'est la plus récente.", "Es la más reciente."),
    (
        "La version {} est disponible.",
        "La versión {} está disponible.",
    ),
    ("Version {} disponible", "Versión {} disponible"),
    (
        "Téléchargez l'installateur, puis lancez-le : il remplace votre version et garde vos réglages.",
        "Descargue el instalador y ejecútelo: reemplaza su versión y conserva su configuración.",
    ),
    (
        "Impossible de vérifier. Êtes-vous connecté à Internet ?",
        "No se puede comprobar. ¿Tiene conexión a Internet?",
    ),
    ("Vérification…", "Comprobando…"),
    (
        "Ouvrir la page de téléchargement",
        "Abrir la página de descarga",
    ),
    ("Vérifier les mises à jour", "Buscar actualizaciones"),
    (
        "Vos choix sont gardés pour la prochaine fois.",
        "Sus elecciones se guardan para la próxima vez.",
    ),
    ("Comme Windows", "Como Windows"),
    ("Langue", "Idioma"),
    ("Sombres", "Oscuros"),
    ("Claires", "Claros"),
    ("Petit", "Pequeño"),
    ("Grand", "Grande"),
    ("Très grand", "Muy grande"),
    ("Taille du texte", "Tamaño del texto"),
    (
        "Pour les connaisseurs. Le logiciel ajoute alors :\n•  Nettoyer : fichiers techniques de Windows et caches de développement\n•  Espace utilisé : alertes réglables, liste des dossiers, fichiers de logiciels\n•  Fichiers en double : taille minimale, copie à garder, fichiers de logiciels\n•  Désinstaller : composants utiles à d'autres logiciels\nVous n'en avez pas besoin pour un usage courant.",
        "Para usuarios expertos. La aplicación añade entonces:\n•  Limpiar: archivos técnicos de Windows y cachés de desarrollo\n•  Espacio usado: alertas ajustables, lista de carpetas, archivos de aplicaciones\n•  Archivos duplicados: tamaño mínimo, copia que conservar, archivos de aplicaciones\n•  Desinstalar: componentes útiles para otras aplicaciones\nNo lo necesita para un uso normal.",
    ),
    ("Désactivé", "Desactivado"),
    ("Activé", "Activado"),
    ("Mode avancé", "Modo avanzado"),
    ("Clic droit de Windows", "Clic derecho de Windows"),
    (
        "Ajoute « Supprimer avec Balai » au clic droit sur un fichier ou un dossier. Sous Windows 11, il se trouve dans « Afficher plus d'options ».",
        "Añade «Eliminar con Balai» al clic derecho en un archivo o una carpeta. En Windows 11, se encuentra en «Mostrar más opciones».",
    ),
    ("Sans", "No"),
    ("Avec", "Sí"),
    ("Supprimer avec Balai", "Eliminar con Balai"),
    ("Sauvegardes", "Copias de seguridad"),
    (
        "Avant de modifier le registre, le logiciel garde une copie de ce qu'il retire. Double-cliquez sur une sauvegarde pour tout remettre.",
        "Antes de modificar el registro, la aplicación guarda una copia de lo que quita. Haga doble clic en una copia de seguridad para restaurarlo todo.",
    ),
    (
        "Aucune sauvegarde pour l'instant.",
        "Ninguna copia de seguridad por ahora.",
    ),
    ("Analyses passées", "Análisis anteriores"),
    (
        "Pour montrer ce qui a grossi, le logiciel retient le nom et la taille de vos dossiers, sur ce PC uniquement.",
        "Para mostrar lo que ha crecido, la aplicación recuerda el nombre y el tamaño de sus carpetas, solo en este equipo.",
    ),
    (
        "Oublier les analyses passées",
        "Olvidar los análisis anteriores",
    ),
    ("À propos", "Acerca de"),
    ("Balai, version {}", "Balai, versión {}"),
    (
        "Tout se passe sur votre PC. Le logiciel ne va sur Internet que pour demander à GitHub s'il existe une version plus récente, et ne dit rien de vos fichiers.",
        "Todo ocurre en su equipo. La aplicación solo se conecta a Internet para preguntar a GitHub si hay una versión más reciente, y no dice nada de sus archivos.",
    ),
    (
        "Police Inter, libre, sous licence SIL Open Font License.",
        "Fuente Inter, libre, con licencia SIL Open Font License.",
    ),
    (
        "Aucun logiciel ne démarre avec votre PC",
        "Ninguna aplicación se inicia con su equipo",
    ),
    (
        "1 logiciel démarre avec votre PC",
        "1 aplicación se inicia con su equipo",
    ),
    (
        "{} logiciels démarrent avec votre PC",
        "{} aplicaciones se inician con su equipo",
    ),
    (
        "Moins il y en a, plus votre PC s'allume vite.",
        "Cuantas menos haya, más rápido se enciende su equipo.",
    ),
    (
        "Ces logiciels s'ouvrent tout seuls quand vous allumez votre PC.",
        "Estas aplicaciones se abren solas cuando enciende su equipo.",
    ),
    (
        "Décochez ceux dont vous n'avez pas besoin tout de suite. Ils restent installés, et vous pouvez les recocher à tout moment.",
        "Desmarque las que no necesite de inmediato. Siguen instaladas y puede volver a marcarlas en cualquier momento.",
    ),
    ("{} au démarrage", "{} en el arranque"),
    (
        "Pour régler aussi ceux communs à tous les comptes",
        "Para ajustar también las comunes a todas las cuentas",
    ),
    (
        "À ne pas changer, ou réservé à l'administrateur",
        "Mejor no cambiar, o reservado al administrador",
    ),
    (
        "Protège votre PC : à laisser activé.",
        "Protege su equipo: déjela activada.",
    ),
    (
        "Commun à tous les comptes : réservé à l'administrateur.",
        "Común a todas las cuentas: reservado al administrador.",
    ),
    (
        "Programme introuvable : désinstallé, ou abîmé. Cette ligne est sans effet.",
        "Programa no encontrado: desinstalado o dañado. Esta línea no tiene efecto.",
    ),
    ("S'ouvre tout seul", "Se abre sola"),
    (
        "{} s'ouvrira de nouveau avec Windows.",
        "{} volverá a abrirse con Windows.",
    ),
    (
        "{} ne s'ouvrira plus tout seul. Vous pouvez toujours l'ouvrir vous-même.",
        "{} ya no se abrirá por su cuenta. Siempre puede abrir la aplicación usted mismo.",
    ),
    (
        "Windows a refusé de modifier le réglage de {}.",
        "Windows no permitió modificar el ajuste de {}.",
    ),
    (
        "{} est désinstallé, sans aucun reste.",
        "Se ha desinstalado {}, sin dejar ningún resto.",
    ),
    (
        "{} est encore installé. Si vous avez annulé, c'est normal. Sinon, recommencez quand son désinstalleur a terminé.",
        "{} sigue en su equipo. Si canceló, es normal. Si no, repita la operación cuando su desinstalador haya terminado.",
    ),
    (
        "Windows a refusé de retirer {}. Fermez l'application, puis recommencez.",
        "Windows no permitió quitar {}. Cierre la aplicación e inténtelo de nuevo.",
    ),
    (
        "Le désinstalleur de {} ne s'est pas ouvert : autorisation refusée, ou fichier abîmé.",
        "El desinstalador de {} no se abrió: permiso denegado o archivo dañado.",
    ),
    (
        "Retirer sans son désinstalleur",
        "Quitar sin su desinstalador",
    ),
    (
        "Si son désinstalleur ne marche pas, je peux retirer le logiciel moi-même",
        "Si su desinstalador no funciona, puedo quitar la aplicación yo mismo",
    ),
    ("Lecture de vos logiciels…", "Leyendo sus aplicaciones…"),
    ("Il reste des traces de {}", "Quedan rastros de {}"),
    (
        "Les fichiers iront à la Corbeille, et les lignes du registre seront sauvegardées.",
        "Los archivos irán a la Papelera y se guardará una copia de seguridad de las líneas del registro.",
    ),
    ("Nettoyer les restes", "Limpiar los restos"),
    ("Laisser tel quel", "Dejar como está"),
    (
        "Encore ouvert : {}. Fermez-le, puis cliquez à nouveau sur « Nettoyer les restes ».",
        "Todavía en uso: {}. Cierre lo que siga abierto y vuelva a hacer clic en «Limpiar los restos».",
    ),
    ("Rechercher un logiciel", "Buscar una aplicación"),
    ("Trier par", "Ordenar por"),
    ("Nom", "Nombre"),
    (" · non affiché : {}", " · sin mostrar: {}"),
    (
        "Ils servent à d'autres logiciels. Le mode avancé, dans les options, les montre.",
        "Otras aplicaciones los necesitan. El modo avanzado, en Opciones, los muestra.",
    ),
    (
        "À n'utiliser que si son désinstalleur ne marche pas : lui seul connaît tous ses composants.\n\nJe cherche moi-même ses fichiers et ses traces, et je vous les montre avant de retirer quoi que ce soit.",
        "Úselo solo si su desinstalador no funciona: es el único que conoce todos sus componentes.\n\nBusco yo mismo sus archivos y sus rastros, y se los muestro antes de quitar nada.",
    ),
    (
        "1. Le désinstalleur du logiciel s'ouvre : suivez ses étapes.\n2. Je cherche ensuite ce qu'il a oublié, et je vous le montre avant de retirer quoi que ce soit.",
        "1. Se abre el desinstalador de la aplicación: siga sus pasos.\n2. Después busco lo que dejó atrás y se lo muestro antes de quitar nada.",
    ),
    (
        "Windows retire l'application et tout ce qu'elle garde pour elle : réglages, parties sauvegardées, notes… Ces données n'iront pas à la Corbeille.",
        "Windows quita la aplicación y todo lo que guarda para ella: configuración, partidas guardadas, notas… Estos datos no irán a la Papelera.",
    ),
    (
        "\n\nVous pourrez réinstaller l'application depuis le Microsoft Store, mais sans ces données, sauf si elle les garde aussi en ligne.",
        "\n\nPodrá reinstalar la aplicación desde Microsoft Store, pero sin estos datos, salvo que también los guarde en línea.",
    ),
    (
        "Son désinstalleur a disparu. Je cherche moi-même ses fichiers et ses traces, et je vous les montre avant de retirer quoi que ce soit.",
        "Su desinstalador ha desaparecido. Busco yo mismo sus archivos y sus rastros, y se los muestro antes de quitar nada.",
    ),
    (
        "\n\nAttention : d'autres logiciels, ou votre matériel, peuvent en avoir besoin pour fonctionner.",
        "\n\nAtención: otras aplicaciones o su hardware pueden necesitarlo para funcionar.",
    ),
    (
        "Retirer {} sans son désinstalleur ?",
        "¿Quitar {} sin su desinstalador?",
    ),
    ("Désinstaller {} ?", "¿Desinstalar {}?"),
    ("Continuer", "Continuar"),
    ("Désinstallation de {}…", "Desinstalando {}…"),
    (
        "Windows s'en occupe. Il n'y a rien à faire.",
        "Windows se encarga. No tiene que hacer nada.",
    ),
    (
        "Suivez les étapes de sa fenêtre. Elle est peut-être derrière celle-ci.",
        "Siga los pasos de su ventana. Quizá esté detrás de esta.",
    ),
    ("J'ai terminé", "He terminado"),
    (
        "À utiliser si cette page ne détecte pas la fin toute seule",
        "Úselo si esta página no detecta el final por sí sola",
    ),
    (
        "Relance d'abord le logiciel en administrateur",
        "Primero vuelve a abrir la aplicación como administrador",
    ),
    ("Désinstalleur perdu", "Desinstalador perdido"),
    ("Composant", "Componente"),
    ("Pilotes", "Controladores"),
    (
        "Arrêtez un appareil dont vous ne vous servez pas, sans rien désinstaller.",
        "Desactive un dispositivo que no utiliza, sin desinstalar nada.",
    ),
    (
        "Un appareil désactivé ne se lance plus, même après un redémarrage. Vous pouvez le réactiver à tout moment.",
        "Un dispositivo desactivado ya no se inicia, ni siquiera después de reiniciar. Puede volver a activarlo en cualquier momento.",
    ),
    (
        "Pour désactiver un appareil, Windows demande les droits d'administrateur.",
        "Para desactivar un dispositivo, Windows pide derechos de administrador.",
    ),
    (
        "Montrer aussi les pilotes fournis par Windows",
        "Mostrar también los controladores incluidos en Windows",
    ),
    ("Changement en cours…", "Cambiando…"),
    ("Lecture des appareils…", "Leyendo los dispositivos…"),
    (
        "Aucun appareil à montrer.",
        "No hay dispositivos que mostrar.",
    ),
    ("Tout réactiver", "Reactivar todo"),
    (
        "Remet en marche tout ce que Balai a désactivé",
        "Vuelve a activar todo lo que Balai desactivó",
    ),
    ("{} est de nouveau en marche.", "{} vuelve a estar activo."),
    (
        "{} est désactivé. Vous pouvez le réactiver ici à tout moment.",
        "{} está desactivado. Puede volver a activarlo aquí en cualquier momento.",
    ),
    (
        "Le changement de {} se fera au prochain redémarrage du PC.",
        "El cambio en {} se aplicará la próxima vez que reinicie el PC.",
    ),
    (
        "Windows a refusé de changer {}.",
        "Windows se negó a cambiar {}.",
    ),
    (
        "Certains appareils n'ont pas pu être réactivés : ils sont peut-être débranchés.",
        "Algunos dispositivos no se pudieron reactivar: quizá estén desconectados.",
    ),
    (
        "Certains changements se feront au prochain redémarrage du PC.",
        "Algunos cambios se aplicarán la próxima vez que reinicie el PC.",
    ),
    (
        "Tout ce que Balai avait désactivé est de nouveau en marche.",
        "Todo lo que Balai había desactivado vuelve a estar activo.",
    ),
    (
        "Vous pourrez le réactiver ici à tout moment.",
        "Podrá volver a activarlo aquí en cualquier momento.",
    ),
    ("Désactiver {} ?", "¿Desactivar {}?"),
    ("Désactiver", "Desactivar"),
    ("Ajoutés par des logiciels", "Añadidos por programas"),
    ("Matériel", "Hardware"),
    ("Débranchés en ce moment", "Desconectados ahora"),
    ("Son", "Sonido"),
    ("Caméra", "Cámara"),
    ("Bluetooth", "Bluetooth"),
    ("Lecteur d'empreintes", "Lector de huellas"),
    ("Carte réseau virtuelle", "Adaptador de red virtual"),
    ("Réseau", "Red"),
    ("Capteur", "Sensor"),
    ("Téléphone ou appareil photo", "Teléfono o cámara"),
    ("Imprimante", "Impresora"),
    ("Appareil", "Dispositivo"),
    (
        "Le son ne passera plus par cet appareil.",
        "El sonido ya no pasará por este dispositivo.",
    ),
    (
        "Plus aucune appli ne pourra se servir de cette caméra.",
        "Ninguna aplicación podrá usar esta cámara.",
    ),
    (
        "Les claviers, souris et casques Bluetooth ne marcheront plus.",
        "Los teclados, ratones y auriculares Bluetooth dejarán de funcionar.",
    ),
    (
        "Il faudra vous connecter avec votre code ou votre mot de passe.",
        "Tendrá que iniciar sesión con su PIN o su contraseña.",
    ),
    (
        "Ce qui passe par cette carte réseau sera coupé, par exemple un VPN.",
        "Se cortará todo lo que pase por este adaptador de red, por ejemplo una VPN.",
    ),
    (
        "Ce qui se sert de cet appareil ne marchera plus.",
        "Lo que use este dispositivo dejará de funcionar.",
    ),
    (
        "Votre PC en a besoin : à laisser en marche.",
        "Su PC lo necesita: déjelo activado.",
    ),
    (
        "Windows ne permet pas d'arrêter cet appareil.",
        "Windows no permite desactivar este dispositivo.",
    ),
    (
        "Débranché : branchez-le pour le régler.",
        "Desconectado: conéctelo para ajustarlo.",
    ),
    ("Désactivé par Balai", "Desactivado por Balai"),
    ("En marche", "Activo"),
    ("Rechercher un appareil", "Buscar un dispositivo"),
    (
        "Aucun appareil ne correspond à « {} ».",
        "Ningún dispositivo coincide con «{}».",
    ),
    (
        "Montrer les appareils cachés",
        "Mostrar dispositivos ocultos",
    ),
    (
        "Comme « Afficher les périphériques cachés » du Gestionnaire de périphériques",
        "Como «Mostrar dispositivos ocultos» en el Administrador de dispositivos",
    ),
    (
        "Problème signalé par Windows",
        "Problema señalado por Windows",
    ),
    (
        "Windows n'a pas trouvé de pilote pour cet appareil.",
        "Windows no encontró ningún controlador para este dispositivo.",
    ),
    (
        "Redémarrez le PC pour finir le changement.",
        "Reinicie el PC para terminar el cambio.",
    ),
    (
        "Le pilote doit être réinstallé.",
        "Hay que reinstalar el controlador.",
    ),
    (
        "Le pilote est absent ou abîmé.",
        "El controlador falta o está dañado.",
    ),
    (
        "L'appareil ne peut pas démarrer.",
        "El dispositivo no puede iniciarse.",
    ),
    (
        "Pas assez de ressources libres pour cet appareil.",
        "No hay suficientes recursos libres para este dispositivo.",
    ),
    (
        "Sa configuration dans le registre est abîmée.",
        "Su configuración en el registro está dañada.",
    ),
    (
        "Il ne fonctionne pas correctement.",
        "No funciona correctamente.",
    ),
    (
        "Windows l'a arrêté après un problème signalé par l'appareil.",
        "Windows lo detuvo después de que el dispositivo señalara un problema.",
    ),
    (
        "Son pilote a été bloqué, car il pose problème avec Windows.",
        "Su controlador se bloqueó porque causa problemas con Windows.",
    ),
    (
        "Windows ne peut pas vérifier la signature de son pilote.",
        "Windows no puede comprobar la firma de su controlador.",
    ),
    (
        "Windows signale un problème.",
        "Windows señala un problema.",
    ),
    ("{} (code {})", "{} (código {})"),
    ("Débranché", "Desconectado"),
    ("Arrêté", "Detenido"),
    ("Pilote manquant", "Falta el controlador"),
    ("Redémarrage nécessaire", "Requiere reinicio"),
    ("Problème", "Problema"),
    ("Pilote {}, du {}", "Controlador {}, del {}"),
    ("Pilote {}", "Controlador {}"),
    ("{0}/{1}/{2}", "{0}/{1}/{2}"),
    ("installé le {}", "instalado el {}"),
    (
        "Votre clavier, votre souris ou un disque passe par cet appareil : à laisser en marche.",
        "Su teclado, su ratón o un disco pasa por este dispositivo: déjelo activado.",
    ),
    (
        "Attention : Balai déconseille d'arrêter cet appareil. Si votre clavier, votre souris ou votre écran cesse de marcher, vous ne pourrez peut-être plus vous en servir pour le réactiver.",
        "Atención: Balai desaconseja desactivar este dispositivo. Si su teclado, su ratón o su pantalla deja de funcionar, quizá no pueda usarlo para volver a activarlo.",
    ),
];

pub const NOUNS: &[(&str, &[&str])] = &[
    ("fichier", &["{} archivo", "{} archivos"]),
    ("dossier", &["{} carpeta", "{} carpetas"]),
    ("lien", &["{} vínculo", "{} vínculos"]),
    ("autre", &["{} otro", "{} otros"]),
    ("copie", &["{} copia", "{} copias"]),
    ("logiciel", &["{} aplicación", "{} aplicaciones"]),
    ("composant", &["{} componente", "{} componentes"]),
    ("ligne", &["{} línea", "{} líneas"]),
    ("raccourci", &["{} acceso directo", "{} accesos directos"]),
    ("programme", &["{} programa", "{} programas"]),
    ("jour", &["{} día", "{} días"]),
    ("mois", &["{} mes", "{} meses"]),
    ("an", &["{} año", "{} años"]),
];
