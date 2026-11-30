//! Translations written for this build, not taken from the phone.
//!
//! Two sets of strings need this:
//!  * 16 phone keys that the phone itself only has in en, ar, es and tr
//!    (security, privacy log, online consent, strict offline, wipe, skills,
//!    export, backup passphrase, three task fields).
//!  * the 30 desktop-only strings (settings notes, dialogs, task and download
//!    status) that were written in English and Arabic only.
//!
//! These are machine-written translations, not reviewed by a native speaker;
//! the app says so in its settings note. Placeholders (%1$s, %1$d) are kept as
//! they are, and RTL languages are written in their own script.

type Table = &'static [(&'static str, &'static str)];

const DE: Table = &[
    ("backup_passphrase_title", "Passphrase für die Sicherung"),
    ("export_done", "Sicherung exportiert."),
    ("mission_goal_hint", "Was soll ARA tun?"),
    ("mission_max_steps", "Max. Schritte"),
    ("mission_schedule_repeat_daily", "Täglich wiederholen"),
    ("online_consent_accept", "Verstanden, einschalten"),
    ("online_consent_cancel", "Abbrechen"),
    ("online_consent_title", "ARA Cloud einschalten?"),
    ("privacy_log_empty", "Noch nichts protokolliert."),
    ("privacy_log_title", "Datenschutzprotokoll"),
    ("security_checks_run", "Prüfungen: %1$s"),
    ("security_no_findings", "Keine Befunde."),
    ("security_score", "Wert: %1$d / 100"),
    ("skills_title", "Fähigkeiten und Rechte"),
    ("strict_offline_title", "Strenger Offline-Modus"),
    ("wipe_done_restart", "Alle Daten gelöscht. App neu starten."),
    ("d_security_note", "Begrenzte Prüfung von Modelldateien, Build- und Debugger-Zustand und den TCP-Ports dieser App unter Windows. Kein Scan des ganzen Geräts und keine Sicherheitsgarantie."),
    ("d_strict_note", "Blockiert ARA-Cloud-Chats, bevor eine Verbindung aufgebaut wird. Selbst gestartete Modell-Downloads funktionieren weiter."),
    ("d_backup_note", "Passwortverschlüsselte, portable Sicherung von Chats, Aufgaben, Zeitplänen und Einstellungen. Modelle, Datenschutzprotokoll und Windows-Schlüssel sind ausgenommen. Mindestens 12 Zeichen; das Passwort kann nicht wiederhergestellt werden. Wiederherstellen ersetzt die aktuellen Chats und Einstellungen."),
    ("d_backup_path", "Vollständiger Pfad zur Sicherungsdatei (.arad)"),
    ("d_wipe_body", "Löscht Chats, Aufgaben, Zeitpläne, Einstellungen, Datenschutzprotokoll und Integritätsbasis dieser App von diesem PC. Modelle und exportierte Sicherungen bleiben erhalten. Das lässt sich nicht rückgängig machen."),
    ("d_privacy_note", "Begrenztes lokales Ereignisprotokoll: lokaler und Cloud-Chat, Offline-Sperren, Prüfungen und Sicherungen. Kein Nachrichtentext und keine Dateipfade."),
    ("d_restore_confirm", "Ich bestätige, dass diese Sicherung meine aktuellen Chats und Einstellungen ersetzt"),
    ("d_delete_scope", "Chats, Aufgaben und Einstellungen löschen"),
    ("d_restore_done", "Chats und Einstellungen wiederhergestellt."),
    ("d_tasks_note", "Nur lokale Aufgaben. Wähle ein installiertes lokales Modell. Schritte und Zeitpläne laufen nur, solange die App offen ist; beim erneuten Öffnen geht es weiter. Zahlenfelder: max. Schritte, max. Minuten, Verzögerung in Minuten (0 startet sofort). Derzeit nur reine lokale Werkzeuge, kein Internet und keine externen Aktionen."),
    ("d_create_task", "Aufgabe erstellen"),
    ("d_pause", "Pause"),
    ("d_resume", "Fortsetzen"),
    ("d_max_minutes", "Max. Minuten"),
    ("d_delay_minutes", "Verzögerung in Minuten (0 = sofort)"),
    ("d_scheduled_title", "Geplante Aufgaben"),
    ("d_in_minutes", "in %1$d Min."),
    ("d_retry_nothing", "Es gibt keine frühere Frage zum erneuten Senden."),
    ("d_stopping", "Wird gestoppt ..."),
    ("d_empty", "Starte einen neuen Chat. Lokale Modelle laufen auf diesem PC, nichts verlässt ihn."),
    ("d_online_banner", "Online-Modus: Dein Chat-Text verlässt diesen PC zum ARA-Server und dann zu einem externen Anbieter. Nicht privat."),
    ("d_consent_body", "Wenn ARA Cloud an ist, verlassen deine Chat-Nachrichten diesen Computer über das Internet. Sie gehen über deinen ARA-Proxy an externe KI-Anbieter. Nur der Chat-Text wird gesendet. E-Mails, Telefonnummern, Kartennummern und Ausweisnummern werden so weit wie möglich maskiert, Namen, Adressen und der übrige Text jedoch nicht. Anbieterrichtlinien unterscheiden sich und können sich ändern; wir haben keinen Einfluss darauf. Sende keine Geheimnisse oder sensiblen Daten. Es gibt ein kleines Tageslimit pro Installation."),
    ("d_consent_body_local", "Wenn ARA Cloud an ist, gehen deine Chat-Nachrichten an den ARA-Server auf diesem Computer (Loopback). Dieser Server kann sie über das Internet an seine konfigurierten KI-Anbieter weiterleiten. Ein lokaler Proxy macht die Verarbeitung beim Anbieter nicht lokal. Nur der Chat-Text wird gesendet. E-Mails, Telefonnummern, Kartennummern und Ausweisnummern werden so weit wie möglich maskiert, Namen, Adressen und der übrige Text jedoch nicht. Anbieterrichtlinien unterscheiden sich und können sich ändern; wir haben keinen Einfluss darauf. Sende keine Geheimnisse oder sensiblen Daten."),
    ("d_online_banner_local", "Online-Modus: Dein Text geht über den ARA-Server auf diesem PC und kann dann zu einem externen Anbieter gehen. Nicht garantiert privat."),
    ("d_encrypted", "Chats sind auf der Festplatte verschlüsselt."),
    ("d_chat_default", "Chat"),
    ("d_download_model", "Modell herunterladen"),
    ("d_cloud_model", "ARA Cloud (online)"),
    ("d_cancelled", "Nichts gesendet: Der Online-Modus braucht zuerst deine Zustimmung."),
    ("d_strict", "Strenger Offline-Modus ist an."),
    ("d_error", "Etwas ist schiefgelaufen: "),
    ("d_not_installed", "Das Modell ist nicht heruntergeladen"),
    ("d_dl_start", "Download startet ..."),
    ("d_dl_progress", "Wird heruntergeladen ... "),
    ("d_dl_done", "Heruntergeladen und auf Integrität geprüft (SHA-256)."),
    ("d_dl_fail", "Download fehlgeschlagen: "),
    ("d_stopped", "gestoppt"),
    ("d_auto_note", "Sprachen, die das Telefon als automatisch übersetzt kennzeichnet, wurden von keinem Muttersprachler geprüft. Fehlender Text erscheint auf Englisch."),
];

const FR: Table = &[
    ("backup_passphrase_title", "Phrase secrète de la sauvegarde"),
    ("export_done", "Sauvegarde exportée."),
    ("mission_goal_hint", "Que doit faire ARA ?"),
    ("mission_max_steps", "Étapes max."),
    ("mission_schedule_repeat_daily", "Répéter chaque jour"),
    ("online_consent_accept", "J'ai compris, activer"),
    ("online_consent_cancel", "Annuler"),
    ("online_consent_title", "Activer ARA Cloud ?"),
    ("privacy_log_empty", "Rien n'a encore été journalisé."),
    ("privacy_log_title", "Journal de confidentialité"),
    ("security_checks_run", "Contrôles effectués : %1$s"),
    ("security_no_findings", "Aucun problème détecté."),
    ("security_score", "Score : %1$d / 100"),
    ("skills_title", "Compétences et autorisations"),
    ("strict_offline_title", "Mode hors ligne strict"),
    ("wipe_done_restart", "Toutes les données sont supprimées. Redémarrez l'application."),
    ("d_security_note", "Contrôles limités des fichiers de modèle, de l'état de compilation et de débogage et des ports TCP de cette application sous Windows. Ce n'est pas une analyse de l'appareil entier ni une garantie de sécurité."),
    ("d_strict_note", "Bloque les discussions ARA Cloud avant l'ouverture d'une connexion. Les téléchargements de modèles que vous lancez vous-même fonctionnent toujours."),
    ("d_backup_note", "Sauvegarde portable chiffrée par phrase secrète des discussions, tâches, planifications et réglages. Les modèles, le journal de confidentialité et la clé Windows sont exclus. Au moins 12 caractères ; la phrase secrète ne peut pas être récupérée. La restauration remplace les discussions et réglages actuels."),
    ("d_backup_path", "Chemin complet du fichier de sauvegarde (.arad)"),
    ("d_wipe_body", "Supprime de ce PC les discussions, tâches, planifications, réglages, le journal de confidentialité et la référence d'intégrité de cette application. Les modèles et les sauvegardes exportées sont conservés. Cette action est irréversible."),
    ("d_privacy_note", "Journal d'événements local limité : discussion locale ou cloud, blocages hors ligne, contrôles et sauvegardes. Aucun texte de message ni chemin de fichier."),
    ("d_restore_confirm", "Je confirme remplacer mes discussions et réglages actuels par cette sauvegarde"),
    ("d_delete_scope", "Supprimer les discussions, tâches et réglages"),
    ("d_restore_done", "Discussions et réglages restaurés."),
    ("d_tasks_note", "Tâches locales uniquement. Choisissez un modèle local installé. Les étapes et les planifications ne s'exécutent que lorsque l'application est ouverte ; elles reprennent à la réouverture. Champs numériques : étapes max., minutes max., délai en minutes (0 démarre maintenant). Pour l'instant uniquement des outils purement locaux, sans internet ni actions externes."),
    ("d_create_task", "Créer une tâche"),
    ("d_pause", "Pause"),
    ("d_resume", "Reprendre"),
    ("d_max_minutes", "Minutes max."),
    ("d_delay_minutes", "Délai en minutes (0 = maintenant)"),
    ("d_scheduled_title", "Tâches planifiées"),
    ("d_in_minutes", "dans %1$d min"),
    ("d_retry_nothing", "Il n'y a pas de question précédente à renvoyer."),
    ("d_stopping", "Arrêt en cours..."),
    ("d_empty", "Démarrez une nouvelle discussion. Les modèles locaux tournent sur ce PC et rien n'en sort."),
    ("d_online_banner", "Mode en ligne : le texte de votre discussion quitte ce PC vers le serveur ARA puis vers un fournisseur externe. Pas confidentiel."),
    ("d_consent_body", "Quand ARA Cloud est activé, vos messages quittent cet ordinateur par internet. Ils passent par votre proxy ARA vers des fournisseurs d'IA externes. Seul le texte de la discussion est envoyé. Les e-mails, numéros de téléphone, numéros de carte et numéros de pièce d'identité sont masqués autant que possible, mais pas les noms, les adresses ni le reste du texte. Les politiques des fournisseurs diffèrent et peuvent changer, et nous ne les contrôlons pas. N'envoyez pas de secrets ni d'informations sensibles. Il existe une petite limite quotidienne par installation."),
    ("d_consent_body_local", "Quand ARA Cloud est activé, vos messages vont au serveur ARA qui tourne sur cet ordinateur (boucle locale). Ce serveur peut les transmettre par internet à ses fournisseurs d'IA configurés. Un proxy local ne rend pas le traitement du fournisseur local. Seul le texte de la discussion est envoyé. Les e-mails, numéros de téléphone, numéros de carte et numéros de pièce d'identité sont masqués autant que possible, mais pas les noms, les adresses ni le reste du texte. Les politiques des fournisseurs diffèrent et peuvent changer, et nous ne les contrôlons pas. N'envoyez pas de secrets ni d'informations sensibles."),
    ("d_online_banner_local", "Mode en ligne : votre texte passe par le serveur ARA de ce PC et peut ensuite aller vers un fournisseur externe. Confidentialité non garantie."),
    ("d_encrypted", "Les discussions sont chiffrées sur le disque."),
    ("d_chat_default", "Discussion"),
    ("d_download_model", "Télécharger le modèle"),
    ("d_cloud_model", "ARA Cloud (en ligne)"),
    ("d_cancelled", "Rien n'a été envoyé : le mode en ligne nécessite d'abord votre accord."),
    ("d_strict", "Le mode hors ligne strict est activé."),
    ("d_error", "Une erreur est survenue : "),
    ("d_not_installed", "Le modèle n'est pas téléchargé"),
    ("d_dl_start", "Démarrage du téléchargement..."),
    ("d_dl_progress", "Téléchargement... "),
    ("d_dl_done", "Téléchargé et intégrité vérifiée (SHA-256)."),
    ("d_dl_fail", "Échec du téléchargement : "),
    ("d_stopped", "arrêté"),
    ("d_auto_note", "Les langues que le téléphone marque comme traduites automatiquement n'ont pas été relues par un locuteur natif. Le texte manquant apparaît en anglais."),
];

const IT: Table = &[
    ("backup_passphrase_title", "Passphrase del backup"),
    ("export_done", "Backup esportato."),
    ("mission_goal_hint", "Cosa deve fare ARA?"),
    ("mission_max_steps", "Passi max"),
    ("mission_schedule_repeat_daily", "Ripeti ogni giorno"),
    ("online_consent_accept", "Ho capito, attiva"),
    ("online_consent_cancel", "Annulla"),
    ("online_consent_title", "Attivare ARA Cloud?"),
    ("privacy_log_empty", "Non è ancora stato registrato nulla."),
    ("privacy_log_title", "Registro privacy"),
    ("security_checks_run", "Controlli eseguiti: %1$s"),
    ("security_no_findings", "Nessun problema."),
    ("security_score", "Punteggio: %1$d / 100"),
    ("skills_title", "Competenze e permessi"),
    ("strict_offline_title", "Modalità offline rigorosa"),
    ("wipe_done_restart", "Tutti i dati sono stati eliminati. Riavvia l'app."),
    ("d_security_note", "Controlli limitati dei file dei modelli, dello stato di build e debug e delle porte TCP di questa app su Windows. Non è una scansione dell'intero dispositivo né una garanzia di sicurezza."),
    ("d_strict_note", "Blocca le chat di ARA Cloud prima di aprire una connessione. I download dei modelli avviati da te funzionano comunque."),
    ("d_backup_note", "Backup portatile cifrato con passphrase di chat, attività, pianificazioni e impostazioni. Modelli, registro privacy e chiave di Windows sono esclusi. Almeno 12 caratteri; la passphrase non è recuperabile. Il ripristino sostituisce chat e impostazioni attuali."),
    ("d_backup_path", "Percorso completo del file di backup (.arad)"),
    ("d_wipe_body", "Elimina da questo PC chat, attività, pianificazioni, impostazioni, registro privacy e base di integrità di questa app. I modelli e i backup esportati restano. Non è possibile annullare."),
    ("d_privacy_note", "Registro eventi locale limitato: chat locale e cloud, blocchi offline, controlli e backup. Nessun testo dei messaggi né percorsi di file."),
    ("d_restore_confirm", "Confermo di sostituire le chat e le impostazioni attuali con questo backup"),
    ("d_delete_scope", "Elimina chat, attività e impostazioni"),
    ("d_restore_done", "Chat e impostazioni ripristinate."),
    ("d_tasks_note", "Solo attività locali. Scegli un modello locale installato. I passi e le pianificazioni girano solo con l'app aperta; riprendono alla riapertura. Campi numerici: passi max, minuti max, ritardo in minuti (0 inizia subito). Per ora solo strumenti puramente locali, senza internet né azioni esterne."),
    ("d_create_task", "Crea attività"),
    ("d_pause", "Pausa"),
    ("d_resume", "Riprendi"),
    ("d_max_minutes", "Minuti max"),
    ("d_delay_minutes", "Ritardo in minuti (0 = subito)"),
    ("d_scheduled_title", "Attività pianificate"),
    ("d_in_minutes", "tra %1$d min"),
    ("d_retry_nothing", "Non c'è una domanda precedente da inviare di nuovo."),
    ("d_stopping", "Arresto..."),
    ("d_empty", "Inizia una nuova chat. I modelli locali girano su questo PC e nulla esce."),
    ("d_online_banner", "Modalità online: il testo della chat lascia questo PC per il server ARA e poi per un fornitore esterno. Non è privato."),
    ("d_consent_body", "Con ARA Cloud attivo, i tuoi messaggi lasciano questo computer via internet. Passano dal tuo proxy ARA verso fornitori di IA esterni. Viene inviato solo il testo della chat. Email, numeri di telefono, numeri di carta e documenti d'identità sono mascherati per quanto possibile, ma nomi, indirizzi e il resto del testo no. Le politiche dei fornitori sono diverse e possono cambiare, e non le controlliamo. Non inviare segreti o informazioni sensibili. C'è un piccolo limite giornaliero per installazione."),
    ("d_consent_body_local", "Con ARA Cloud attivo, i tuoi messaggi vanno al server ARA in esecuzione su questo stesso computer (loopback). Quel server può inoltrarli via internet ai fornitori di IA configurati. Un proxy locale non rende locale l'elaborazione del fornitore. Viene inviato solo il testo della chat. Email, numeri di telefono, numeri di carta e documenti d'identità sono mascherati per quanto possibile, ma nomi, indirizzi e il resto del testo no. Le politiche dei fornitori sono diverse e possono cambiare, e non le controlliamo. Non inviare segreti o informazioni sensibili."),
    ("d_online_banner_local", "Modalità online: il testo passa dal server ARA su questo PC e poi può andare a un fornitore esterno. Privacy non garantita."),
    ("d_encrypted", "Le chat sono cifrate su disco."),
    ("d_chat_default", "Chat"),
    ("d_download_model", "Scarica modello"),
    ("d_cloud_model", "ARA Cloud (online)"),
    ("d_cancelled", "Non è stato inviato nulla: la modalità online richiede prima il tuo consenso."),
    ("d_strict", "La modalità offline rigorosa è attiva."),
    ("d_error", "Qualcosa è andato storto: "),
    ("d_not_installed", "Il modello non è scaricato"),
    ("d_dl_start", "Avvio del download..."),
    ("d_dl_progress", "Download in corso... "),
    ("d_dl_done", "Scaricato e integrità verificata (SHA-256)."),
    ("d_dl_fail", "Download non riuscito: "),
    ("d_stopped", "fermato"),
    ("d_auto_note", "Le lingue che il telefono segna come tradotte automaticamente non sono state riviste da un madrelingua. Il testo mancante appare in inglese."),
];

const NL: Table = &[
    ("backup_passphrase_title", "Wachtwoordzin voor back-up"),
    ("export_done", "Back-up geëxporteerd."),
    ("mission_goal_hint", "Wat moet ARA doen?"),
    ("mission_max_steps", "Max. stappen"),
    ("mission_schedule_repeat_daily", "Dagelijks herhalen"),
    ("online_consent_accept", "Ik begrijp het, inschakelen"),
    ("online_consent_cancel", "Annuleren"),
    ("online_consent_title", "ARA Cloud inschakelen?"),
    ("privacy_log_empty", "Nog niets vastgelegd."),
    ("privacy_log_title", "Privacylogboek"),
    ("security_checks_run", "Controles uitgevoerd: %1$s"),
    ("security_no_findings", "Geen bevindingen."),
    ("security_score", "Score: %1$d / 100"),
    ("skills_title", "Vaardigheden en rechten"),
    ("strict_offline_title", "Strikte offline modus"),
    ("wipe_done_restart", "Alle gegevens gewist. Herstart de app."),
    ("d_security_note", "Beperkte controles van modelbestanden, build- en debugstatus en de TCP-poorten van deze app op Windows. Geen scan van het hele apparaat en geen beveiligingsgarantie."),
    ("d_strict_note", "Blokkeert ARA Cloud-chats voordat een verbinding wordt geopend. Modeldownloads die je zelf start werken nog."),
    ("d_backup_note", "Draagbare met een wachtwoordzin versleutelde back-up van chats, taken, planningen en instellingen. Modellen, het privacylogboek en de Windows-sleutel zijn uitgesloten. Minimaal 12 tekens; de wachtwoordzin kan niet worden hersteld. Herstellen vervangt je huidige chats en instellingen."),
    ("d_backup_path", "Volledig pad naar het back-upbestand (.arad)"),
    ("d_wipe_body", "Wist de chats, taken, planningen, instellingen, het privacylogboek en de integriteitsbasis van deze app van deze pc. Modellen en geëxporteerde back-ups blijven bewaard. Dit kan niet ongedaan worden gemaakt."),
    ("d_privacy_note", "Beperkt lokaal gebeurtenissenlogboek: lokale en cloudchat, offlineblokkades, scans en back-ups. Geen berichttekst en geen bestandspaden."),
    ("d_restore_confirm", "Ik bevestig dat deze back-up mijn huidige chats en instellingen vervangt"),
    ("d_delete_scope", "Chats, taken en instellingen wissen"),
    ("d_restore_done", "Chats en instellingen hersteld."),
    ("d_tasks_note", "Alleen lokale taken. Kies een geïnstalleerd lokaal model. Stappen en planningen lopen alleen zolang de app open is; ze gaan verder bij heropening. Getalvelden: max. stappen, max. minuten, vertraging in minuten (0 start nu). Voorlopig alleen puur lokale hulpmiddelen, geen internet of externe acties."),
    ("d_create_task", "Taak maken"),
    ("d_pause", "Pauze"),
    ("d_resume", "Hervatten"),
    ("d_max_minutes", "Max. minuten"),
    ("d_delay_minutes", "Vertraging in minuten (0 = nu)"),
    ("d_scheduled_title", "Geplande taken"),
    ("d_in_minutes", "over %1$d min"),
    ("d_retry_nothing", "Er is geen eerdere vraag om opnieuw te sturen."),
    ("d_stopping", "Stoppen..."),
    ("d_empty", "Begin een nieuwe chat. Lokale modellen draaien op deze pc en er gaat niets naar buiten."),
    ("d_online_banner", "Onlinemodus: je chattekst verlaat deze pc naar de ARA-server en daarna naar een externe aanbieder. Niet privé."),
    ("d_consent_body", "Als ARA Cloud aan staat, verlaten je chatberichten deze computer via internet. Ze gaan via je ARA-proxy naar externe AI-aanbieders. Alleen de chattekst wordt verzonden. E-mailadressen, telefoonnummers, kaartnummers en identificatienummers worden zo veel mogelijk gemaskeerd, maar namen, adressen en de rest van de tekst niet. Het beleid van aanbieders verschilt en kan veranderen; wij hebben daar geen invloed op. Stuur geen geheimen of gevoelige informatie. Er is een kleine daglimiet per installatie."),
    ("d_consent_body_local", "Als ARA Cloud aan staat, gaan je chatberichten naar de ARA-server op deze computer (loopback). Die server kan ze via internet doorsturen naar de ingestelde AI-aanbieders. Een lokale proxy maakt de verwerking bij de aanbieder niet lokaal. Alleen de chattekst wordt verzonden. E-mailadressen, telefoonnummers, kaartnummers en identificatienummers worden zo veel mogelijk gemaskeerd, maar namen, adressen en de rest van de tekst niet. Het beleid van aanbieders verschilt en kan veranderen; wij hebben daar geen invloed op. Stuur geen geheimen of gevoelige informatie."),
    ("d_online_banner_local", "Onlinemodus: je tekst gaat via de ARA-server op deze pc en kan daarna naar een externe aanbieder gaan. Niet gegarandeerd privé."),
    ("d_encrypted", "Chats zijn versleuteld op schijf."),
    ("d_chat_default", "Chat"),
    ("d_download_model", "Model downloaden"),
    ("d_cloud_model", "ARA Cloud (online)"),
    ("d_cancelled", "Niets verzonden: onlinemodus heeft eerst je toestemming nodig."),
    ("d_strict", "Strikte offline modus staat aan."),
    ("d_error", "Er ging iets mis: "),
    ("d_not_installed", "Het model is niet gedownload"),
    ("d_dl_start", "Download starten..."),
    ("d_dl_progress", "Downloaden... "),
    ("d_dl_done", "Gedownload en integriteit gecontroleerd (SHA-256)."),
    ("d_dl_fail", "Download mislukt: "),
    ("d_stopped", "gestopt"),
    ("d_auto_note", "Talen die de telefoon als automatisch vertaald markeert, zijn niet door een moedertaalspreker nagekeken. Ontbrekende tekst verschijnt in het Engels."),
];

const ES: Table = &[
    ("d_security_note", "Comprobaciones limitadas de los archivos de modelo, el estado de compilación y depuración y los puertos TCP de esta app en Windows. No es un análisis de todo el dispositivo ni una garantía de seguridad."),
    ("d_strict_note", "Bloquea los chats de ARA Cloud antes de abrir una conexión. Las descargas de modelos que inicias tú siguen funcionando."),
    ("d_backup_note", "Copia portátil cifrada con frase de paso de chats, tareas, programaciones y ajustes. Los modelos, el registro de privacidad y la clave de Windows quedan fuera. Al menos 12 caracteres; la frase de paso no se puede recuperar. Restaurar reemplaza los chats y ajustes actuales."),
    ("d_backup_path", "Ruta completa del archivo de copia (.arad)"),
    ("d_wipe_body", "Borra de este PC los chats, tareas, programaciones, ajustes, el registro de privacidad y la base de integridad de esta app. Los modelos y las copias exportadas se conservan. No se puede deshacer."),
    ("d_privacy_note", "Registro local limitado de eventos: chat local y en la nube, bloqueos sin conexión, comprobaciones y copias. Sin texto de mensajes ni rutas de archivos."),
    ("d_restore_confirm", "Confirmo que esta copia reemplaza mis chats y ajustes actuales"),
    ("d_delete_scope", "Borrar chats, tareas y ajustes"),
    ("d_restore_done", "Chats y ajustes restaurados."),
    ("d_tasks_note", "Solo tareas locales. Elige un modelo local instalado. Los pasos y las programaciones solo se ejecutan con la app abierta; siguen al reabrirla. Campos numéricos: pasos máx., minutos máx., retraso en minutos (0 empieza ahora). Por ahora solo herramientas puramente locales, sin internet ni acciones externas."),
    ("d_create_task", "Crear tarea"),
    ("d_pause", "Pausar"),
    ("d_resume", "Reanudar"),
    ("d_max_minutes", "Minutos máx."),
    ("d_delay_minutes", "Retraso en minutos (0 = ahora)"),
    ("d_scheduled_title", "Tareas programadas"),
    ("d_in_minutes", "en %1$d min"),
    ("d_retry_nothing", "No hay una pregunta anterior que reenviar."),
    ("d_stopping", "Deteniendo..."),
    ("d_empty", "Inicia un chat nuevo. Los modelos locales se ejecutan en este PC y nada sale de él."),
    ("d_online_banner", "Modo en línea: el texto de tu chat sale de este PC hacia el servidor ARA y luego hacia un proveedor externo. No es privado."),
    ("d_consent_body", "Con ARA Cloud activado, tus mensajes salen de este ordenador por internet. Pasan por tu proxy ARA hacia proveedores externos de IA. Solo se envía el texto del chat. Los correos, teléfonos, números de tarjeta y documentos de identidad se enmascaran en lo posible, pero los nombres, las direcciones y el resto del texto no. Las políticas de los proveedores son distintas y pueden cambiar, y no las controlamos. No envíes secretos ni información sensible. Hay un pequeño límite diario por instalación."),
    ("d_consent_body_local", "Con ARA Cloud activado, tus mensajes van al servidor ARA que se ejecuta en este mismo ordenador (loopback). Ese servidor puede reenviarlos por internet a sus proveedores de IA configurados. Un proxy local no hace local el procesamiento del proveedor. Solo se envía el texto del chat. Los correos, teléfonos, números de tarjeta y documentos de identidad se enmascaran en lo posible, pero los nombres, las direcciones y el resto del texto no. Las políticas de los proveedores son distintas y pueden cambiar, y no las controlamos. No envíes secretos ni información sensible."),
    ("d_online_banner_local", "Modo en línea: tu texto pasa por el servidor ARA de este PC y luego puede ir a un proveedor externo. Privacidad no garantizada."),
    ("d_encrypted", "Los chats están cifrados en el disco."),
    ("d_chat_default", "Chat"),
    ("d_download_model", "Descargar modelo"),
    ("d_cloud_model", "ARA Cloud (en línea)"),
    ("d_cancelled", "No se envió nada: el modo en línea necesita tu permiso primero."),
    ("d_strict", "El modo sin conexión estricto está activado."),
    ("d_error", "Algo salió mal: "),
    ("d_not_installed", "El modelo no está descargado"),
    ("d_dl_start", "Iniciando descarga..."),
    ("d_dl_progress", "Descargando... "),
    ("d_dl_done", "Descargado e integridad comprobada (SHA-256)."),
    ("d_dl_fail", "La descarga falló: "),
    ("d_stopped", "detenido"),
    ("d_auto_note", "Los idiomas que el teléfono marca como traducidos automáticamente no fueron revisados por un hablante nativo. El texto que falta aparece en inglés."),
];

const TR: Table = &[
    ("d_security_note", "Windows'ta model dosyaları, derleme/hata ayıklama durumu ve bu uygulamanın TCP bağlantı noktaları için sınırlı denetimler. Cihazın tamamını taramaz ve güvenlik garantisi vermez."),
    ("d_strict_note", "Bağlantı açılmadan önce ARA Cloud sohbetlerini engeller. Kendi başlattığın model indirmeleri çalışmaya devam eder."),
    ("d_backup_note", "Sohbetler, görevler, zamanlamalar ve ayarlar için parola cümlesiyle şifrelenmiş taşınabilir yedek. Modeller, gizlilik günlüğü ve Windows anahtarı hariçtir. En az 12 karakter; parola cümlesi kurtarılamaz. Geri yükleme mevcut sohbetleri ve ayarları değiştirir."),
    ("d_backup_path", "Yedek dosyasının tam yolu (.arad)"),
    ("d_wipe_body", "Bu uygulamanın sohbetlerini, görevlerini, zamanlamalarını, ayarlarını, gizlilik günlüğünü ve bütünlük temelini bu bilgisayardan siler. Modeller ve dışa aktarılan yedekler korunur. Bu işlem geri alınamaz."),
    ("d_privacy_note", "Sınırlı yerel olay günlüğü: yerel ve bulut sohbeti, çevrimdışı engellemeler, taramalar ve yedekler. Mesaj metni veya dosya yolu yok."),
    ("d_restore_confirm", "Bu yedeğin mevcut sohbetlerimin ve ayarlarımın yerini almasını onaylıyorum"),
    ("d_delete_scope", "Sohbetleri, görevleri ve ayarları sil"),
    ("d_restore_done", "Sohbetler ve ayarlar geri yüklendi."),
    ("d_tasks_note", "Yalnızca yerel görevler. Kurulu bir yerel model seç. Adımlar ve zamanlamalar yalnızca uygulama açıkken çalışır; yeniden açıldığında devam eder. Sayı alanları: en fazla adım, en fazla dakika, dakika cinsinden gecikme (0 hemen başlar). Şimdilik yalnızca tamamen yerel araçlar; internet veya dış eylem yok."),
    ("d_create_task", "Görev oluştur"),
    ("d_pause", "Duraklat"),
    ("d_resume", "Sürdür"),
    ("d_max_minutes", "En fazla dakika"),
    ("d_delay_minutes", "Gecikme (dakika, 0 = şimdi)"),
    ("d_scheduled_title", "Zamanlanmış görevler"),
    ("d_in_minutes", "%1$d dk sonra"),
    ("d_retry_nothing", "Yeniden gönderilecek önceki bir soru yok."),
    ("d_stopping", "Durduruluyor..."),
    ("d_empty", "Yeni bir sohbet başlat. Yerel modeller bu bilgisayarda çalışır ve hiçbir şey dışarı çıkmaz."),
    ("d_online_banner", "Çevrimiçi mod: sohbet metnin bu bilgisayardan ARA sunucusuna, oradan da dış bir sağlayıcıya gider. Gizli değil."),
    ("d_consent_body", "ARA Cloud açıkken sohbet mesajların internet üzerinden bu bilgisayardan çıkar. Yapılandırdığın ARA proxy'si üzerinden dış yapay zeka sağlayıcılarına gider. Yalnızca sohbet metni gönderilir. E-postalar, telefon numaraları, kart numaraları ve kimlik numaraları olabildiğince maskelenir; ancak isimler, adresler ve metnin geri kalanı maskelenmez. Sağlayıcı politikaları farklıdır ve değişebilir; bunları kontrol etmiyoruz. Sır veya hassas bilgi gönderme. Kurulum başına küçük bir günlük sınır vardır."),
    ("d_consent_body_local", "ARA Cloud açıkken sohbet mesajların bu bilgisayarda çalışan ARA sunucusuna gider (yerel döngü). Bu sunucu onları internet üzerinden yapılandırılmış yapay zeka sağlayıcılarına iletebilir. Proxy'nin yerelde çalışması, sağlayıcıdaki işlemeyi yerel yapmaz. Yalnızca sohbet metni gönderilir. E-postalar, telefon numaraları, kart numaraları ve kimlik numaraları olabildiğince maskelenir; ancak isimler, adresler ve metnin geri kalanı maskelenmez. Sağlayıcı politikaları farklıdır ve değişebilir; bunları kontrol etmiyoruz. Sır veya hassas bilgi gönderme."),
    ("d_online_banner_local", "Çevrimiçi mod: metnin bu bilgisayardaki ARA sunucusundan geçer ve sonra dış bir sağlayıcıya gidebilir. Gizlilik garanti değil."),
    ("d_encrypted", "Sohbetler diskte şifrelenir."),
    ("d_chat_default", "Sohbet"),
    ("d_download_model", "Model indir"),
    ("d_cloud_model", "ARA Cloud (çevrimiçi)"),
    ("d_cancelled", "Hiçbir şey gönderilmedi: çevrimiçi mod önce onayını gerektirir."),
    ("d_strict", "Katı çevrimdışı mod açık."),
    ("d_error", "Bir şeyler ters gitti: "),
    ("d_not_installed", "Model indirilmedi"),
    ("d_dl_start", "İndirme başlıyor..."),
    ("d_dl_progress", "İndiriliyor... "),
    ("d_dl_done", "İndirildi ve bütünlük doğrulandı (SHA-256)."),
    ("d_dl_fail", "İndirme başarısız: "),
    ("d_stopped", "durdu"),
    ("d_auto_note", "Telefonun otomatik çevrildi olarak işaretlediği diller ana dili konuşuru tarafından gözden geçirilmedi. Eksik metin İngilizce görünür."),
];

const RU: Table = &[
    ("backup_passphrase_title", "Парольная фраза резервной копии"),
    ("export_done", "Резервная копия экспортирована."),
    ("mission_goal_hint", "Что должна сделать ARA?"),
    ("mission_max_steps", "Макс. шагов"),
    ("mission_schedule_repeat_daily", "Повторять ежедневно"),
    ("online_consent_accept", "Понятно, включить"),
    ("online_consent_cancel", "Отмена"),
    ("online_consent_title", "Включить ARA Cloud?"),
    ("privacy_log_empty", "Пока ничего не записано."),
    ("privacy_log_title", "Журнал конфиденциальности"),
    ("security_checks_run", "Выполнено проверок: %1$s"),
    ("security_no_findings", "Замечаний нет."),
    ("security_score", "Оценка: %1$d / 100"),
    ("skills_title", "Навыки и разрешения"),
    ("strict_offline_title", "Строгий автономный режим"),
    ("wipe_done_restart", "Все данные удалены. Перезапустите приложение."),
    ("d_security_note", "Ограниченные проверки файлов моделей, состояния сборки и отладчика и TCP-портов этого приложения в Windows. Это не проверка всего устройства и не гарантия безопасности."),
    ("d_strict_note", "Блокирует чаты ARA Cloud до установки соединения. Загрузки моделей, запущенные вами, продолжают работать."),
    ("d_backup_note", "Переносимая резервная копия чатов, задач, расписаний и настроек, зашифрованная парольной фразой. Модели, журнал конфиденциальности и ключ Windows не входят. Не менее 12 символов; парольную фразу нельзя восстановить. Восстановление заменяет текущие чаты и настройки."),
    ("d_backup_path", "Полный путь к файлу резервной копии (.arad)"),
    ("d_wipe_body", "Удаляет с этого ПК чаты, задачи, расписания, настройки, журнал конфиденциальности и базовую линию целостности этого приложения. Модели и экспортированные копии сохраняются. Отменить нельзя."),
    ("d_privacy_note", "Ограниченный локальный журнал событий: локальный и облачный чат, блокировки офлайн, проверки и резервные копии. Без текста сообщений и путей к файлам."),
    ("d_restore_confirm", "Подтверждаю замену текущих чатов и настроек этой резервной копией"),
    ("d_delete_scope", "Удалить чаты, задачи и настройки"),
    ("d_restore_done", "Чаты и настройки восстановлены."),
    ("d_tasks_note", "Только локальные задачи. Выберите установленную локальную модель. Шаги и расписания выполняются только пока приложение открыто; после открытия они продолжаются. Числовые поля: макс. шагов, макс. минут, задержка в минутах (0 — сразу). Сейчас только чисто локальные инструменты, без интернета и внешних действий."),
    ("d_create_task", "Создать задачу"),
    ("d_pause", "Пауза"),
    ("d_resume", "Продолжить"),
    ("d_max_minutes", "Макс. минут"),
    ("d_delay_minutes", "Задержка в минутах (0 = сейчас)"),
    ("d_scheduled_title", "Запланированные задачи"),
    ("d_in_minutes", "через %1$d мин"),
    ("d_retry_nothing", "Нет предыдущего вопроса, чтобы отправить снова."),
    ("d_stopping", "Остановка..."),
    ("d_empty", "Начните новый чат. Локальные модели работают на этом ПК, ничего не уходит наружу."),
    ("d_online_banner", "Онлайн-режим: текст чата покидает этот ПК, идёт на сервер ARA и затем внешнему провайдеру. Это не приватно."),
    ("d_consent_body", "Когда ARA Cloud включён, ваши сообщения покидают этот компьютер через интернет. Они идут через настроенный прокси ARA к внешним провайдерам ИИ. Передаётся только текст чата. Почта, телефоны, номера карт и документов маскируются по возможности, но имена, адреса и остальной текст — нет. Политики провайдеров различаются и могут меняться, мы их не контролируем. Не отправляйте секреты и чувствительные данные. Есть небольшой суточный лимит на установку."),
    ("d_consent_body_local", "Когда ARA Cloud включён, ваши сообщения идут на сервер ARA на этом же компьютере (loopback). Этот сервер может пересылать их через интернет настроенным провайдерам ИИ. Локальный прокси не делает обработку у провайдера локальной. Передаётся только текст чата. Почта, телефоны, номера карт и документов маскируются по возможности, но имена, адреса и остальной текст — нет. Политики провайдеров различаются и могут меняться, мы их не контролируем. Не отправляйте секреты и чувствительные данные."),
    ("d_online_banner_local", "Онлайн-режим: текст идёт через сервер ARA на этом ПК и затем может уйти внешнему провайдеру. Приватность не гарантирована."),
    ("d_encrypted", "Чаты шифруются на диске."),
    ("d_chat_default", "Чат"),
    ("d_download_model", "Скачать модель"),
    ("d_cloud_model", "ARA Cloud (онлайн)"),
    ("d_cancelled", "Ничего не отправлено: онлайн-режим сначала требует вашего согласия."),
    ("d_strict", "Строгий автономный режим включён."),
    ("d_error", "Что-то пошло не так: "),
    ("d_not_installed", "Модель не скачана"),
    ("d_dl_start", "Загрузка начинается..."),
    ("d_dl_progress", "Загрузка... "),
    ("d_dl_done", "Скачано, целостность проверена (SHA-256)."),
    ("d_dl_fail", "Загрузка не удалась: "),
    ("d_stopped", "остановлено"),
    ("d_auto_note", "Языки, которые телефон помечает как автоматически переведённые, не проверены носителем языка. Отсутствующий текст показывается на английском."),
];

const PT: Table = &[
    ("backup_passphrase_title", "Frase-passe da cópia de segurança"),
    ("export_done", "Cópia de segurança exportada."),
    ("mission_goal_hint", "O que deve a ARA fazer?"),
    ("mission_max_steps", "Passos máx."),
    ("mission_schedule_repeat_daily", "Repetir diariamente"),
    ("online_consent_accept", "Entendi, ativar"),
    ("online_consent_cancel", "Cancelar"),
    ("online_consent_title", "Ativar o ARA Cloud?"),
    ("privacy_log_empty", "Ainda não há registos."),
    ("privacy_log_title", "Registo de privacidade"),
    ("security_checks_run", "Verificações executadas: %1$s"),
    ("security_no_findings", "Sem problemas."),
    ("security_score", "Pontuação: %1$d / 100"),
    ("skills_title", "Competências e permissões"),
    ("strict_offline_title", "Modo offline rigoroso"),
    ("wipe_done_restart", "Todos os dados foram apagados. Reinicie a aplicação."),
    ("d_security_note", "Verificações limitadas dos ficheiros dos modelos, do estado de compilação e depuração e das portas TCP desta aplicação no Windows. Não é uma análise ao dispositivo inteiro nem uma garantia de segurança."),
    ("d_strict_note", "Bloqueia as conversas do ARA Cloud antes de abrir uma ligação. Os downloads de modelos que inicia continuam a funcionar."),
    ("d_backup_note", "Cópia portátil cifrada com frase-passe de conversas, tarefas, agendamentos e definições. Modelos, registo de privacidade e chave do Windows ficam de fora. Pelo menos 12 caracteres; a frase-passe não pode ser recuperada. Restaurar substitui as conversas e definições atuais."),
    ("d_backup_path", "Caminho completo do ficheiro de cópia (.arad)"),
    ("d_wipe_body", "Apaga deste PC as conversas, tarefas, agendamentos, definições, o registo de privacidade e a base de integridade desta aplicação. Os modelos e as cópias exportadas são mantidos. Não pode ser anulado."),
    ("d_privacy_note", "Registo local limitado de eventos: conversa local e na nuvem, bloqueios offline, verificações e cópias. Sem texto de mensagens nem caminhos de ficheiros."),
    ("d_restore_confirm", "Confirmo substituir as minhas conversas e definições atuais por esta cópia"),
    ("d_delete_scope", "Apagar conversas, tarefas e definições"),
    ("d_restore_done", "Conversas e definições restauradas."),
    ("d_tasks_note", "Apenas tarefas locais. Escolha um modelo local instalado. Os passos e agendamentos só correm com a aplicação aberta; retomam ao reabrir. Campos numéricos: passos máx., minutos máx., atraso em minutos (0 começa já). Por agora apenas ferramentas puramente locais, sem internet nem ações externas."),
    ("d_create_task", "Criar tarefa"),
    ("d_pause", "Pausar"),
    ("d_resume", "Retomar"),
    ("d_max_minutes", "Minutos máx."),
    ("d_delay_minutes", "Atraso em minutos (0 = agora)"),
    ("d_scheduled_title", "Tarefas agendadas"),
    ("d_in_minutes", "em %1$d min"),
    ("d_retry_nothing", "Não há uma pergunta anterior para reenviar."),
    ("d_stopping", "A parar..."),
    ("d_empty", "Comece uma conversa nova. Os modelos locais correm neste PC e nada sai dele."),
    ("d_online_banner", "Modo online: o texto da conversa sai deste PC para o servidor ARA e depois para um fornecedor externo. Não é privado."),
    ("d_consent_body", "Com o ARA Cloud ativo, as suas mensagens saem deste computador pela internet. Passam pelo seu proxy ARA para fornecedores externos de IA. Só o texto da conversa é enviado. E-mails, números de telefone, de cartão e de identificação são mascarados na medida do possível, mas nomes, endereços e o resto do texto não. As políticas dos fornecedores diferem e podem mudar, e não as controlamos. Não envie segredos nem informação sensível. Há um pequeno limite diário por instalação."),
    ("d_consent_body_local", "Com o ARA Cloud ativo, as suas mensagens vão para o servidor ARA que corre neste mesmo computador (loopback). Esse servidor pode reencaminhá-las pela internet para os fornecedores de IA configurados. Um proxy local não torna local o processamento do fornecedor. Só o texto da conversa é enviado. E-mails, números de telefone, de cartão e de identificação são mascarados na medida do possível, mas nomes, endereços e o resto do texto não. As políticas dos fornecedores diferem e podem mudar, e não as controlamos. Não envie segredos nem informação sensível."),
    ("d_online_banner_local", "Modo online: o seu texto passa pelo servidor ARA neste PC e pode depois ir para um fornecedor externo. Privacidade não garantida."),
    ("d_encrypted", "As conversas são cifradas no disco."),
    ("d_chat_default", "Conversa"),
    ("d_download_model", "Transferir modelo"),
    ("d_cloud_model", "ARA Cloud (online)"),
    ("d_cancelled", "Nada foi enviado: o modo online precisa primeiro da sua autorização."),
    ("d_strict", "O modo offline rigoroso está ativo."),
    ("d_error", "Algo correu mal: "),
    ("d_not_installed", "O modelo não está transferido"),
    ("d_dl_start", "A iniciar transferência..."),
    ("d_dl_progress", "A transferir... "),
    ("d_dl_done", "Transferido e integridade verificada (SHA-256)."),
    ("d_dl_fail", "A transferência falhou: "),
    ("d_stopped", "parado"),
    ("d_auto_note", "Os idiomas que o telemóvel marca como traduzidos automaticamente não foram revistos por um falante nativo. O texto em falta aparece em inglês."),
];

const PL: Table = &[
    ("backup_passphrase_title", "Hasło kopii zapasowej"),
    ("export_done", "Kopia zapasowa wyeksportowana."),
    ("mission_goal_hint", "Co ma zrobić ARA?"),
    ("mission_max_steps", "Maks. kroków"),
    ("mission_schedule_repeat_daily", "Powtarzaj codziennie"),
    ("online_consent_accept", "Rozumiem, włącz"),
    ("online_consent_cancel", "Anuluj"),
    ("online_consent_title", "Włączyć ARA Cloud?"),
    ("privacy_log_empty", "Nic jeszcze nie zapisano."),
    ("privacy_log_title", "Dziennik prywatności"),
    ("security_checks_run", "Wykonane kontrole: %1$s"),
    ("security_no_findings", "Brak uwag."),
    ("security_score", "Ocena: %1$d / 100"),
    ("skills_title", "Umiejętności i uprawnienia"),
    ("strict_offline_title", "Tryb ścisłej pracy offline"),
    ("wipe_done_restart", "Wszystkie dane usunięte. Uruchom aplikację ponownie."),
    ("d_security_note", "Ograniczone kontrole plików modeli, stanu kompilacji i debugera oraz portów TCP tej aplikacji w Windows. To nie jest skanowanie całego urządzenia ani gwarancja bezpieczeństwa."),
    ("d_strict_note", "Blokuje czaty ARA Cloud przed otwarciem połączenia. Pobieranie modeli uruchomione przez Ciebie nadal działa."),
    ("d_backup_note", "Przenośna kopia zapasowa czatów, zadań, harmonogramów i ustawień zaszyfrowana hasłem. Modele, dziennik prywatności i klucz Windows są wyłączone. Co najmniej 12 znaków; hasła nie można odzyskać. Przywracanie zastępuje obecne czaty i ustawienia."),
    ("d_backup_path", "Pełna ścieżka pliku kopii (.arad)"),
    ("d_wipe_body", "Usuwa z tego komputera czaty, zadania, harmonogramy, ustawienia, dziennik prywatności i punkt odniesienia integralności tej aplikacji. Modele i wyeksportowane kopie zostają. Tego nie można cofnąć."),
    ("d_privacy_note", "Ograniczony lokalny dziennik zdarzeń: czat lokalny i w chmurze, blokady offline, kontrole i kopie. Bez treści wiadomości i ścieżek plików."),
    ("d_restore_confirm", "Potwierdzam zastąpienie obecnych czatów i ustawień tą kopią"),
    ("d_delete_scope", "Usuń czaty, zadania i ustawienia"),
    ("d_restore_done", "Czaty i ustawienia przywrócone."),
    ("d_tasks_note", "Tylko zadania lokalne. Wybierz zainstalowany model lokalny. Kroki i harmonogramy działają tylko przy otwartej aplikacji; wznawiają się po ponownym otwarciu. Pola liczbowe: maks. kroków, maks. minut, opóźnienie w minutach (0 startuje teraz). Na razie tylko czysto lokalne narzędzia, bez internetu i działań zewnętrznych."),
    ("d_create_task", "Utwórz zadanie"),
    ("d_pause", "Wstrzymaj"),
    ("d_resume", "Wznów"),
    ("d_max_minutes", "Maks. minut"),
    ("d_delay_minutes", "Opóźnienie w minutach (0 = teraz)"),
    ("d_scheduled_title", "Zaplanowane zadania"),
    ("d_in_minutes", "za %1$d min"),
    ("d_retry_nothing", "Nie ma wcześniejszego pytania do ponownego wysłania."),
    ("d_stopping", "Zatrzymywanie..."),
    ("d_empty", "Zacznij nowy czat. Modele lokalne działają na tym komputerze i nic z niego nie wychodzi."),
    ("d_online_banner", "Tryb online: tekst czatu opuszcza ten komputer i trafia do serwera ARA, a potem do zewnętrznego dostawcy. To nie jest prywatne."),
    ("d_consent_body", "Gdy ARA Cloud jest włączony, Twoje wiadomości opuszczają ten komputer przez internet. Przechodzą przez skonfigurowane proxy ARA do zewnętrznych dostawców AI. Wysyłany jest tylko tekst czatu. E-maile, numery telefonów, kart i dokumentów są maskowane w miarę możliwości, ale imiona, adresy i reszta tekstu nie. Zasady dostawców są różne i mogą się zmieniać, a my ich nie kontrolujemy. Nie wysyłaj sekretów ani danych wrażliwych. Obowiązuje niewielki dzienny limit na instalację."),
    ("d_consent_body_local", "Gdy ARA Cloud jest włączony, Twoje wiadomości trafiają do serwera ARA działającego na tym samym komputerze (loopback). Ten serwer może przekazywać je przez internet skonfigurowanym dostawcom AI. Lokalne proxy nie czyni przetwarzania u dostawcy lokalnym. Wysyłany jest tylko tekst czatu. E-maile, numery telefonów, kart i dokumentów są maskowane w miarę możliwości, ale imiona, adresy i reszta tekstu nie. Zasady dostawców są różne i mogą się zmieniać, a my ich nie kontrolujemy. Nie wysyłaj sekretów ani danych wrażliwych."),
    ("d_online_banner_local", "Tryb online: tekst przechodzi przez serwer ARA na tym komputerze i może potem trafić do zewnętrznego dostawcy. Prywatność nie jest gwarantowana."),
    ("d_encrypted", "Czaty są szyfrowane na dysku."),
    ("d_chat_default", "Czat"),
    ("d_download_model", "Pobierz model"),
    ("d_cloud_model", "ARA Cloud (online)"),
    ("d_cancelled", "Nic nie wysłano: tryb online wymaga najpierw Twojej zgody."),
    ("d_strict", "Tryb ścisłej pracy offline jest włączony."),
    ("d_error", "Coś poszło nie tak: "),
    ("d_not_installed", "Model nie został pobrany"),
    ("d_dl_start", "Rozpoczynanie pobierania..."),
    ("d_dl_progress", "Pobieranie... "),
    ("d_dl_done", "Pobrano i sprawdzono integralność (SHA-256)."),
    ("d_dl_fail", "Pobieranie nie powiodło się: "),
    ("d_stopped", "zatrzymano"),
    ("d_auto_note", "Języki oznaczone w telefonie jako tłumaczone automatycznie nie zostały sprawdzone przez native speakera. Brakujący tekst pokazuje się po angielsku."),
];

const UK: Table = &[
    ("backup_passphrase_title", "Парольна фраза резервної копії"),
    ("export_done", "Резервну копію експортовано."),
    ("mission_goal_hint", "Що має зробити ARA?"),
    ("mission_max_steps", "Макс. кроків"),
    ("mission_schedule_repeat_daily", "Повторювати щодня"),
    ("online_consent_accept", "Зрозуміло, увімкнути"),
    ("online_consent_cancel", "Скасувати"),
    ("online_consent_title", "Увімкнути ARA Cloud?"),
    ("privacy_log_empty", "Поки нічого не записано."),
    ("privacy_log_title", "Журнал приватності"),
    ("security_checks_run", "Виконано перевірок: %1$s"),
    ("security_no_findings", "Зауважень немає."),
    ("security_score", "Оцінка: %1$d / 100"),
    ("skills_title", "Навички та дозволи"),
    ("strict_offline_title", "Суворий автономний режим"),
    ("wipe_done_restart", "Усі дані видалено. Перезапустіть застосунок."),
    ("d_security_note", "Обмежені перевірки файлів моделей, стану збірки й налагоджувача та TCP-портів цього застосунку в Windows. Це не перевірка всього пристрою і не гарантія безпеки."),
    ("d_strict_note", "Блокує чати ARA Cloud до відкриття з'єднання. Завантаження моделей, які ви запускаєте самі, продовжують працювати."),
    ("d_backup_note", "Переносна резервна копія чатів, завдань, розкладів і налаштувань, зашифрована парольною фразою. Моделі, журнал приватності та ключ Windows не входять. Щонайменше 12 символів; парольну фразу неможливо відновити. Відновлення замінює поточні чати й налаштування."),
    ("d_backup_path", "Повний шлях до файлу резервної копії (.arad)"),
    ("d_wipe_body", "Видаляє з цього ПК чати, завдання, розклади, налаштування, журнал приватності та базову лінію цілісності цього застосунку. Моделі та експортовані копії залишаються. Скасувати неможливо."),
    ("d_privacy_note", "Обмежений локальний журнал подій: локальний і хмарний чат, офлайн-блокування, перевірки та копії. Без тексту повідомлень і шляхів до файлів."),
    ("d_restore_confirm", "Підтверджую заміну поточних чатів і налаштувань цією копією"),
    ("d_delete_scope", "Видалити чати, завдання та налаштування"),
    ("d_restore_done", "Чати й налаштування відновлено."),
    ("d_tasks_note", "Лише локальні завдання. Виберіть встановлену локальну модель. Кроки й розклади виконуються лише коли застосунок відкритий; після відкриття вони продовжуються. Числові поля: макс. кроків, макс. хвилин, затримка в хвилинах (0 — одразу). Наразі лише суто локальні інструменти, без інтернету та зовнішніх дій."),
    ("d_create_task", "Створити завдання"),
    ("d_pause", "Пауза"),
    ("d_resume", "Продовжити"),
    ("d_max_minutes", "Макс. хвилин"),
    ("d_delay_minutes", "Затримка в хвилинах (0 = зараз)"),
    ("d_scheduled_title", "Заплановані завдання"),
    ("d_in_minutes", "через %1$d хв"),
    ("d_retry_nothing", "Немає попереднього питання, щоб надіслати знову."),
    ("d_stopping", "Зупиняємо..."),
    ("d_empty", "Почніть новий чат. Локальні моделі працюють на цьому ПК, нічого не виходить назовні."),
    ("d_online_banner", "Онлайн-режим: текст чату залишає цей ПК, іде на сервер ARA, а потім до зовнішнього постачальника. Це не приватно."),
    ("d_consent_body", "Коли ARA Cloud увімкнено, ваші повідомлення залишають цей комп'ютер через інтернет. Вони йдуть через налаштований проксі ARA до зовнішніх постачальників ШІ. Передається лише текст чату. Пошта, телефони, номери карток і документів маскуються за можливості, але імена, адреси та решта тексту — ні. Політики постачальників різняться і можуть змінюватися, ми їх не контролюємо. Не надсилайте секрети й чутливі дані. Є невеликий добовий ліміт на встановлення."),
    ("d_consent_body_local", "Коли ARA Cloud увімкнено, ваші повідомлення йдуть на сервер ARA на цьому ж комп'ютері (loopback). Цей сервер може пересилати їх через інтернет налаштованим постачальникам ШІ. Локальний проксі не робить обробку в постачальника локальною. Передається лише текст чату. Пошта, телефони, номери карток і документів маскуються за можливості, але імена, адреси та решта тексту — ні. Політики постачальників різняться і можуть змінюватися, ми їх не контролюємо. Не надсилайте секрети й чутливі дані."),
    ("d_online_banner_local", "Онлайн-режим: текст проходить через сервер ARA на цьому ПК і потім може піти зовнішньому постачальнику. Приватність не гарантована."),
    ("d_encrypted", "Чати шифруються на диску."),
    ("d_chat_default", "Чат"),
    ("d_download_model", "Завантажити модель"),
    ("d_cloud_model", "ARA Cloud (онлайн)"),
    ("d_cancelled", "Нічого не надіслано: онлайн-режим спершу потребує вашої згоди."),
    ("d_strict", "Суворий автономний режим увімкнено."),
    ("d_error", "Щось пішло не так: "),
    ("d_not_installed", "Модель не завантажена"),
    ("d_dl_start", "Починаємо завантаження..."),
    ("d_dl_progress", "Завантаження... "),
    ("d_dl_done", "Завантажено, цілісність перевірено (SHA-256)."),
    ("d_dl_fail", "Завантаження не вдалося: "),
    ("d_stopped", "зупинено"),
    ("d_auto_note", "Мови, які телефон позначає як автоматично перекладені, не перевірені носієм мови. Відсутній текст показується англійською."),
];

const FA: Table = &[
    ("backup_passphrase_title", "عبارت عبور پشتیبان"),
    ("export_done", "پشتیبان صادر شد."),
    ("mission_goal_hint", "ARA چه کاری انجام دهد؟"),
    ("mission_max_steps", "حداکثر گام‌ها"),
    ("mission_schedule_repeat_daily", "تکرار روزانه"),
    ("online_consent_accept", "متوجه شدم، روشن کن"),
    ("online_consent_cancel", "لغو"),
    ("online_consent_title", "ARA Cloud روشن شود؟"),
    ("privacy_log_empty", "هنوز چیزی ثبت نشده است."),
    ("privacy_log_title", "گزارش حریم خصوصی"),
    ("security_checks_run", "بررسی‌های انجام‌شده: %1$s"),
    ("security_no_findings", "موردی یافت نشد."),
    ("security_score", "امتیاز: %1$d / 100"),
    ("skills_title", "مهارت‌ها و مجوزها"),
    ("strict_offline_title", "حالت سخت‌گیرانه آفلاین"),
    ("wipe_done_restart", "همه داده‌ها پاک شد. برنامه را دوباره اجرا کنید."),
    ("d_security_note", "بررسی محدود فایل‌های مدل، وضعیت ساخت و اشکال‌زدایی و پورت‌های TCP این برنامه در ویندوز. اسکن کل دستگاه یا تضمین امنیت نیست."),
    ("d_strict_note", "گفتگوهای ARA Cloud را پیش از باز شدن اتصال مسدود می‌کند. دانلود مدل‌هایی که خودتان شروع می‌کنید همچنان کار می‌کند."),
    ("d_backup_note", "پشتیبان قابل حمل و رمزگذاری‌شده با عبارت عبور از گفتگوها، کارها، زمان‌بندی‌ها و تنظیمات. مدل‌ها، گزارش حریم خصوصی و کلید ویندوز شامل نمی‌شوند. حداقل ۱۲ نویسه؛ عبارت عبور قابل بازیابی نیست. بازگردانی گفتگوها و تنظیمات فعلی را جایگزین می‌کند."),
    ("d_backup_path", "مسیر کامل فایل پشتیبان (.arad)"),
    ("d_wipe_body", "گفتگوها، کارها، زمان‌بندی‌ها، تنظیمات، گزارش حریم خصوصی و مبنای یکپارچگی این برنامه را از این رایانه پاک می‌کند. مدل‌ها و پشتیبان‌های صادرشده باقی می‌مانند. این کار برگشت‌پذیر نیست."),
    ("d_privacy_note", "گزارش رویداد محلی محدود: گفتگوی محلی و ابری، مسدودسازی آفلاین، بررسی‌ها و پشتیبان‌گیری. بدون متن پیام و مسیر فایل."),
    ("d_restore_confirm", "تأیید می‌کنم که این پشتیبان جایگزین گفتگوها و تنظیمات فعلی من شود"),
    ("d_delete_scope", "حذف گفتگوها، کارها و تنظیمات"),
    ("d_restore_done", "گفتگوها و تنظیمات بازگردانی شد."),
    ("d_tasks_note", "فقط کارهای محلی. یک مدل محلی نصب‌شده انتخاب کنید. گام‌ها و زمان‌بندی‌ها فقط تا وقتی برنامه باز است اجرا می‌شوند؛ با باز کردن دوباره ادامه می‌یابند. فیلدهای عددی: حداکثر گام، حداکثر دقیقه، تأخیر به دقیقه (۰ یعنی همین حالا). فعلاً فقط ابزارهای کاملاً محلی، بدون اینترنت یا اقدام بیرونی."),
    ("d_create_task", "ایجاد کار"),
    ("d_pause", "توقف موقت"),
    ("d_resume", "ادامه"),
    ("d_max_minutes", "حداکثر دقیقه"),
    ("d_delay_minutes", "تأخیر به دقیقه (۰ = اکنون)"),
    ("d_scheduled_title", "کارهای زمان‌بندی‌شده"),
    ("d_in_minutes", "تا %1$d دقیقه"),
    ("d_retry_nothing", "پرسش قبلی برای ارسال دوباره وجود ندارد."),
    ("d_stopping", "در حال توقف..."),
    ("d_empty", "گفتگوی تازه‌ای شروع کنید. مدل‌های محلی روی همین رایانه اجرا می‌شوند و چیزی از آن خارج نمی‌شود."),
    ("d_online_banner", "حالت آنلاین: متن گفتگوی شما این رایانه را به مقصد سرور ARA و سپس یک ارائه‌دهنده بیرونی ترک می‌کند. خصوصی نیست."),
    ("d_consent_body", "وقتی ARA Cloud روشن است، پیام‌های شما از طریق اینترنت این رایانه را ترک می‌کنند. از پروکسی ARA تنظیم‌شده شما به ارائه‌دهندگان بیرونی هوش مصنوعی می‌روند. فقط متن گفتگو فرستاده می‌شود. ایمیل‌ها، شماره تلفن، شماره کارت و شماره شناسایی تا حد امکان پوشانده می‌شوند، اما نام‌ها، نشانی‌ها و بقیه متن پوشانده نمی‌شوند. سیاست ارائه‌دهندگان متفاوت است و می‌تواند تغییر کند و ما آن را کنترل نمی‌کنیم. راز یا اطلاعات حساس نفرستید. سقف روزانه کوچکی برای هر نصب وجود دارد."),
    ("d_consent_body_local", "وقتی ARA Cloud روشن است، پیام‌های شما به سرور ARA روی همین رایانه (حلقه محلی) می‌روند. آن سرور می‌تواند آن‌ها را از طریق اینترنت به ارائه‌دهندگان هوش مصنوعی تنظیم‌شده بفرستد. اجرای پروکسی به‌صورت محلی پردازش در ارائه‌دهنده را محلی نمی‌کند. فقط متن گفتگو فرستاده می‌شود. ایمیل‌ها، شماره تلفن، شماره کارت و شماره شناسایی تا حد امکان پوشانده می‌شوند، اما نام‌ها، نشانی‌ها و بقیه متن پوشانده نمی‌شوند. سیاست ارائه‌دهندگان متفاوت است و می‌تواند تغییر کند و ما آن را کنترل نمی‌کنیم. راز یا اطلاعات حساس نفرستید."),
    ("d_online_banner_local", "حالت آنلاین: متن شما از سرور ARA روی این رایانه می‌گذرد و سپس ممکن است به ارائه‌دهنده بیرونی برود. حریم خصوصی تضمین‌شده نیست."),
    ("d_encrypted", "گفتگوها روی دیسک رمزگذاری می‌شوند."),
    ("d_chat_default", "گفتگو"),
    ("d_download_model", "دانلود مدل"),
    ("d_cloud_model", "ARA Cloud (آنلاین)"),
    ("d_cancelled", "چیزی فرستاده نشد: حالت آنلاین ابتدا به اجازه شما نیاز دارد."),
    ("d_strict", "حالت سخت‌گیرانه آفلاین روشن است."),
    ("d_error", "مشکلی پیش آمد: "),
    ("d_not_installed", "مدل دانلود نشده است"),
    ("d_dl_start", "شروع دانلود..."),
    ("d_dl_progress", "در حال دانلود... "),
    ("d_dl_done", "دانلود شد و یکپارچگی بررسی شد (SHA-256)."),
    ("d_dl_fail", "دانلود ناموفق بود: "),
    ("d_stopped", "متوقف شد"),
    ("d_auto_note", "زبان‌هایی که تلفن آن‌ها را ترجمه خودکار علامت زده است توسط گویشور بومی بازبینی نشده‌اند. متن نبوده به انگلیسی نشان داده می‌شود."),
];

const UR: Table = &[
    ("backup_passphrase_title", "بیک اپ پاس فریز"),
    ("export_done", "بیک اپ ایکسپورٹ ہو گیا۔"),
    ("mission_goal_hint", "ARA کو کیا کرنا ہے؟"),
    ("mission_max_steps", "زیادہ سے زیادہ مراحل"),
    ("mission_schedule_repeat_daily", "روزانہ دہرائیں"),
    ("online_consent_accept", "سمجھ گیا، آن کریں"),
    ("online_consent_cancel", "منسوخ"),
    ("online_consent_title", "ARA Cloud آن کریں؟"),
    ("privacy_log_empty", "ابھی کچھ ریکارڈ نہیں ہوا۔"),
    ("privacy_log_title", "پرائیویسی لاگ"),
    ("security_checks_run", "کی گئی جانچ: %1$s"),
    ("security_no_findings", "کوئی بات نہیں ملی۔"),
    ("security_score", "اسکور: %1$d / 100"),
    ("skills_title", "مہارتیں اور اجازتیں"),
    ("strict_offline_title", "سخت آف لائن موڈ"),
    ("wipe_done_restart", "تمام ڈیٹا حذف ہو گیا۔ ایپ دوبارہ چلائیں۔"),
    ("d_security_note", "ونڈوز پر ماڈل فائلوں، بلڈ اور ڈیبگر حالت اور اس ایپ کے TCP پورٹس کی محدود جانچ۔ پورے ڈیوائس کا اسکین یا سیکیورٹی کی ضمانت نہیں۔"),
    ("d_strict_note", "کنکشن کھلنے سے پہلے ARA Cloud چیٹس کو روکتا ہے۔ آپ کی شروع کردہ ماڈل ڈاؤن لوڈز پھر بھی چلتی رہتی ہیں۔"),
    ("d_backup_note", "چیٹس، ٹاسکس، شیڈولز اور سیٹنگز کا پاس فریز سے خفیہ اور پورٹیبل بیک اپ۔ ماڈلز، پرائیویسی لاگ اور ونڈوز کلید شامل نہیں۔ کم از کم 12 حروف؛ پاس فریز بحال نہیں ہو سکتا۔ ریسٹور موجودہ چیٹس اور سیٹنگز کو بدل دیتا ہے۔"),
    ("d_backup_path", "بیک اپ فائل کا مکمل راستہ (.arad)"),
    ("d_wipe_body", "اس ایپ کی چیٹس، ٹاسکس، شیڈولز، سیٹنگز، پرائیویسی لاگ اور انٹیگریٹی بیس لائن اس کمپیوٹر سے حذف کرتا ہے۔ ماڈلز اور ایکسپورٹ شدہ بیک اپ محفوظ رہتے ہیں۔ اسے واپس نہیں کیا جا سکتا۔"),
    ("d_privacy_note", "محدود مقامی ایونٹ لاگ: مقامی اور کلاؤڈ چیٹ، آف لائن بلاکس، اسکینز اور بیک اپس۔ کوئی پیغام کا متن یا فائل راستہ نہیں۔"),
    ("d_restore_confirm", "میں تصدیق کرتا ہوں کہ یہ بیک اپ میری موجودہ چیٹس اور سیٹنگز کو بدل دے"),
    ("d_delete_scope", "چیٹس، ٹاسکس اور سیٹنگز حذف کریں"),
    ("d_restore_done", "چیٹس اور سیٹنگز بحال ہو گئیں۔"),
    ("d_tasks_note", "صرف مقامی ٹاسکس۔ انسٹال شدہ مقامی ماڈل منتخب کریں۔ مراحل اور شیڈولز صرف اس وقت چلتے ہیں جب ایپ کھلی ہو؛ دوبارہ کھلنے پر جاری رہتے ہیں۔ عددی خانے: زیادہ سے زیادہ مراحل، زیادہ سے زیادہ منٹ، منٹ میں تاخیر (0 ابھی شروع)۔ فی الحال صرف خالص مقامی ٹولز، انٹرنیٹ یا بیرونی کارروائی نہیں۔"),
    ("d_create_task", "ٹاسک بنائیں"),
    ("d_pause", "روکیں"),
    ("d_resume", "جاری رکھیں"),
    ("d_max_minutes", "زیادہ سے زیادہ منٹ"),
    ("d_delay_minutes", "منٹ میں تاخیر (0 = ابھی)"),
    ("d_scheduled_title", "شیڈول شدہ ٹاسکس"),
    ("d_in_minutes", "%1$d منٹ میں"),
    ("d_retry_nothing", "دوبارہ بھیجنے کے لیے کوئی پچھلا سوال نہیں۔"),
    ("d_stopping", "روکا جا رہا ہے..."),
    ("d_empty", "نئی چیٹ شروع کریں۔ مقامی ماڈلز اسی کمپیوٹر پر چلتے ہیں اور کچھ باہر نہیں جاتا۔"),
    ("d_online_banner", "آن لائن موڈ: آپ کی چیٹ کا متن اس کمپیوٹر سے ARA سرور اور پھر بیرونی فراہم کنندہ کو جاتا ہے۔ نجی نہیں۔"),
    ("d_consent_body", "جب ARA Cloud آن ہو تو آپ کے پیغامات انٹرنیٹ کے ذریعے اس کمپیوٹر سے نکلتے ہیں۔ وہ آپ کے ترتیب شدہ ARA پروکسی کے ذریعے بیرونی AI فراہم کنندگان کو جاتے ہیں۔ صرف چیٹ کا متن بھیجا جاتا ہے۔ ای میلز، فون نمبر، کارڈ نمبر اور شناختی نمبر جہاں تک ممکن ہو چھپائے جاتے ہیں، لیکن نام، پتے اور باقی متن نہیں۔ فراہم کنندگان کی پالیسیاں مختلف ہیں اور بدل سکتی ہیں، اور ہم ان پر قابو نہیں رکھتے۔ راز یا حساس معلومات نہ بھیجیں۔ فی انسٹال روزانہ کی چھوٹی حد ہے۔"),
    ("d_consent_body_local", "جب ARA Cloud آن ہو تو آپ کے پیغامات اسی کمپیوٹر پر چلنے والے ARA سرور (لوپ بیک) کو جاتے ہیں۔ وہ سرور انہیں انٹرنیٹ کے ذریعے اپنے ترتیب شدہ AI فراہم کنندگان کو بھیج سکتا ہے۔ پروکسی کا مقامی ہونا فراہم کنندہ کی پراسیسنگ کو مقامی نہیں بناتا۔ صرف چیٹ کا متن بھیجا جاتا ہے۔ ای میلز، فون نمبر، کارڈ نمبر اور شناختی نمبر جہاں تک ممکن ہو چھپائے جاتے ہیں، لیکن نام، پتے اور باقی متن نہیں۔ فراہم کنندگان کی پالیسیاں مختلف ہیں اور بدل سکتی ہیں، اور ہم ان پر قابو نہیں رکھتے۔ راز یا حساس معلومات نہ بھیجیں۔"),
    ("d_online_banner_local", "آن لائن موڈ: آپ کا متن اس کمپیوٹر کے ARA سرور سے گزر کر بیرونی فراہم کنندہ کو جا سکتا ہے۔ پرائیویسی کی ضمانت نہیں۔"),
    ("d_encrypted", "چیٹس ڈسک پر خفیہ ہیں۔"),
    ("d_chat_default", "چیٹ"),
    ("d_download_model", "ماڈل ڈاؤن لوڈ کریں"),
    ("d_cloud_model", "ARA Cloud (آن لائن)"),
    ("d_cancelled", "کچھ نہیں بھیجا گیا: آن لائن موڈ کے لیے پہلے آپ کی اجازت ضروری ہے۔"),
    ("d_strict", "سخت آف لائن موڈ آن ہے۔"),
    ("d_error", "کچھ غلط ہو گیا: "),
    ("d_not_installed", "ماڈل ڈاؤن لوڈ نہیں ہے"),
    ("d_dl_start", "ڈاؤن لوڈ شروع ہو رہا ہے..."),
    ("d_dl_progress", "ڈاؤن لوڈ ہو رہا ہے... "),
    ("d_dl_done", "ڈاؤن لوڈ ہوا اور انٹیگریٹی جانچی گئی (SHA-256)۔"),
    ("d_dl_fail", "ڈاؤن لوڈ ناکام: "),
    ("d_stopped", "رک گیا"),
    ("d_auto_note", "وہ زبانیں جنہیں فون خودکار ترجمہ شدہ کہتا ہے کسی مقامی بولنے والے نے نہیں دیکھیں۔ غائب متن انگریزی میں دکھائی دیتا ہے۔"),
];

const ID: Table = &[
    ("backup_passphrase_title", "Frasa sandi cadangan"),
    ("export_done", "Cadangan diekspor."),
    ("mission_goal_hint", "Apa yang harus ARA lakukan?"),
    ("mission_max_steps", "Maks. langkah"),
    ("mission_schedule_repeat_daily", "Ulangi setiap hari"),
    ("online_consent_accept", "Saya mengerti, aktifkan"),
    ("online_consent_cancel", "Batal"),
    ("online_consent_title", "Aktifkan ARA Cloud?"),
    ("privacy_log_empty", "Belum ada yang dicatat."),
    ("privacy_log_title", "Log privasi"),
    ("security_checks_run", "Pemeriksaan dijalankan: %1$s"),
    ("security_no_findings", "Tidak ada temuan."),
    ("security_score", "Skor: %1$d / 100"),
    ("skills_title", "Kemampuan dan izin"),
    ("strict_offline_title", "Mode offline ketat"),
    ("wipe_done_restart", "Semua data dihapus. Jalankan ulang aplikasi."),
    ("d_security_note", "Pemeriksaan terbatas pada berkas model, status build dan debug, serta port TCP aplikasi ini di Windows. Bukan pemindaian seluruh perangkat dan bukan jaminan keamanan."),
    ("d_strict_note", "Memblokir obrolan ARA Cloud sebelum koneksi dibuka. Unduhan model yang Anda mulai sendiri tetap berjalan."),
    ("d_backup_note", "Cadangan portabel terenkripsi frasa sandi untuk obrolan, tugas, jadwal, dan pengaturan. Model, log privasi, dan kunci Windows tidak disertakan. Minimal 12 karakter; frasa sandi tidak bisa dipulihkan. Pemulihan menggantikan obrolan dan pengaturan saat ini."),
    ("d_backup_path", "Jalur lengkap berkas cadangan (.arad)"),
    ("d_wipe_body", "Menghapus obrolan, tugas, jadwal, pengaturan, log privasi, dan dasar integritas aplikasi ini dari PC ini. Model dan cadangan yang diekspor tetap disimpan. Tidak bisa dibatalkan."),
    ("d_privacy_note", "Log peristiwa lokal terbatas: obrolan lokal dan cloud, blokir offline, pemeriksaan, dan cadangan. Tanpa teks pesan dan jalur berkas."),
    ("d_restore_confirm", "Saya mengonfirmasi mengganti obrolan dan pengaturan saya saat ini dengan cadangan ini"),
    ("d_delete_scope", "Hapus obrolan, tugas, dan pengaturan"),
    ("d_restore_done", "Obrolan dan pengaturan dipulihkan."),
    ("d_tasks_note", "Hanya tugas lokal. Pilih model lokal yang terpasang. Langkah dan jadwal hanya berjalan selama aplikasi terbuka; berlanjut saat dibuka lagi. Kolom angka: maks. langkah, maks. menit, tunda dalam menit (0 mulai sekarang). Saat ini hanya alat lokal murni, tanpa internet atau tindakan eksternal."),
    ("d_create_task", "Buat tugas"),
    ("d_pause", "Jeda"),
    ("d_resume", "Lanjutkan"),
    ("d_max_minutes", "Maks. menit"),
    ("d_delay_minutes", "Tunda dalam menit (0 = sekarang)"),
    ("d_scheduled_title", "Tugas terjadwal"),
    ("d_in_minutes", "dalam %1$d menit"),
    ("d_retry_nothing", "Tidak ada pertanyaan sebelumnya untuk dikirim ulang."),
    ("d_stopping", "Menghentikan..."),
    ("d_empty", "Mulai obrolan baru. Model lokal berjalan di PC ini dan tidak ada yang keluar."),
    ("d_online_banner", "Mode online: teks obrolan Anda meninggalkan PC ini ke server ARA lalu ke penyedia luar. Tidak privat."),
    ("d_consent_body", "Saat ARA Cloud aktif, pesan obrolan Anda meninggalkan komputer ini melalui internet. Pesan melewati proxy ARA yang Anda atur ke penyedia AI luar. Hanya teks obrolan yang dikirim. Email, nomor telepon, nomor kartu, dan nomor identitas disamarkan sejauh mungkin, tetapi nama, alamat, dan sisa teks tidak. Kebijakan penyedia berbeda dan bisa berubah, dan kami tidak mengendalikannya. Jangan kirim rahasia atau informasi sensitif. Ada batas harian kecil per pemasangan."),
    ("d_consent_body_local", "Saat ARA Cloud aktif, pesan obrolan Anda pergi ke server ARA yang berjalan di komputer ini (loopback). Server itu dapat meneruskannya melalui internet ke penyedia AI yang dikonfigurasi. Proxy lokal tidak membuat pemrosesan di penyedia menjadi lokal. Hanya teks obrolan yang dikirim. Email, nomor telepon, nomor kartu, dan nomor identitas disamarkan sejauh mungkin, tetapi nama, alamat, dan sisa teks tidak. Kebijakan penyedia berbeda dan bisa berubah, dan kami tidak mengendalikannya. Jangan kirim rahasia atau informasi sensitif."),
    ("d_online_banner_local", "Mode online: teks Anda melewati server ARA di PC ini dan bisa berlanjut ke penyedia luar. Privasi tidak dijamin."),
    ("d_encrypted", "Obrolan dienkripsi di disk."),
    ("d_chat_default", "Obrolan"),
    ("d_download_model", "Unduh model"),
    ("d_cloud_model", "ARA Cloud (online)"),
    ("d_cancelled", "Tidak ada yang dikirim: mode online perlu izin Anda dulu."),
    ("d_strict", "Mode offline ketat aktif."),
    ("d_error", "Terjadi kesalahan: "),
    ("d_not_installed", "Model belum diunduh"),
    ("d_dl_start", "Memulai unduhan..."),
    ("d_dl_progress", "Mengunduh... "),
    ("d_dl_done", "Terunduh dan integritas diperiksa (SHA-256)."),
    ("d_dl_fail", "Unduhan gagal: "),
    ("d_stopped", "dihentikan"),
    ("d_auto_note", "Bahasa yang ditandai telepon sebagai terjemahan otomatis belum ditinjau penutur asli. Teks yang hilang tampil dalam bahasa Inggris."),
];

const MS: Table = &[
    ("backup_passphrase_title", "Frasa laluan sandaran"),
    ("export_done", "Sandaran dieksport."),
    ("mission_goal_hint", "Apa yang perlu ARA lakukan?"),
    ("mission_max_steps", "Maks. langkah"),
    ("mission_schedule_repeat_daily", "Ulang setiap hari"),
    ("online_consent_accept", "Saya faham, hidupkan"),
    ("online_consent_cancel", "Batal"),
    ("online_consent_title", "Hidupkan ARA Cloud?"),
    ("privacy_log_empty", "Belum ada yang direkodkan."),
    ("privacy_log_title", "Log privasi"),
    ("security_checks_run", "Semakan dijalankan: %1$s"),
    ("security_no_findings", "Tiada penemuan."),
    ("security_score", "Skor: %1$d / 100"),
    ("skills_title", "Kemahiran dan kebenaran"),
    ("strict_offline_title", "Mod luar talian ketat"),
    ("wipe_done_restart", "Semua data dipadam. Mulakan semula aplikasi."),
    ("d_security_note", "Semakan terhad fail model, keadaan binaan dan penyahpepijat serta port TCP aplikasi ini di Windows. Bukan imbasan seluruh peranti dan bukan jaminan keselamatan."),
    ("d_strict_note", "Menyekat sembang ARA Cloud sebelum sambungan dibuka. Muat turun model yang anda mulakan sendiri masih berfungsi."),
    ("d_backup_note", "Sandaran mudah alih disulitkan frasa laluan bagi sembang, tugasan, jadual dan tetapan. Model, log privasi dan kunci Windows dikecualikan. Sekurang-kurangnya 12 aksara; frasa laluan tidak boleh dipulihkan. Pemulihan menggantikan sembang dan tetapan semasa."),
    ("d_backup_path", "Laluan penuh fail sandaran (.arad)"),
    ("d_wipe_body", "Memadam sembang, tugasan, jadual, tetapan, log privasi dan garis dasar integriti aplikasi ini daripada PC ini. Model dan sandaran yang dieksport dikekalkan. Ini tidak boleh dibatalkan."),
    ("d_privacy_note", "Log peristiwa tempatan terhad: sembang tempatan dan awan, sekatan luar talian, imbasan dan sandaran. Tiada teks mesej atau laluan fail."),
    ("d_restore_confirm", "Saya sahkan menggantikan sembang dan tetapan semasa saya dengan sandaran ini"),
    ("d_delete_scope", "Padam sembang, tugasan dan tetapan"),
    ("d_restore_done", "Sembang dan tetapan dipulihkan."),
    ("d_tasks_note", "Hanya tugasan tempatan. Pilih model tempatan yang dipasang. Langkah dan jadual hanya berjalan semasa aplikasi dibuka; ia bersambung semula apabila dibuka. Medan nombor: maks. langkah, maks. minit, kelewatan dalam minit (0 bermula sekarang). Buat masa ini hanya alat tempatan tulen, tanpa internet atau tindakan luar."),
    ("d_create_task", "Cipta tugasan"),
    ("d_pause", "Jeda"),
    ("d_resume", "Sambung"),
    ("d_max_minutes", "Maks. minit"),
    ("d_delay_minutes", "Kelewatan dalam minit (0 = sekarang)"),
    ("d_scheduled_title", "Tugasan berjadual"),
    ("d_in_minutes", "dalam %1$d min"),
    ("d_retry_nothing", "Tiada soalan terdahulu untuk dihantar semula."),
    ("d_stopping", "Menghentikan..."),
    ("d_empty", "Mulakan sembang baharu. Model tempatan berjalan pada PC ini dan tiada apa keluar."),
    ("d_online_banner", "Mod dalam talian: teks sembang anda meninggalkan PC ini ke pelayan ARA dan kemudian ke pembekal luar. Tidak peribadi."),
    ("d_consent_body", "Apabila ARA Cloud dihidupkan, mesej sembang anda meninggalkan komputer ini melalui internet. Ia melalui proksi ARA yang anda tetapkan kepada pembekal AI luar. Hanya teks sembang dihantar. E-mel, nombor telefon, nombor kad dan nombor pengenalan disamarkan setakat mungkin, tetapi nama, alamat dan seluruh teks tidak. Dasar pembekal berbeza dan boleh berubah, dan kami tidak mengawalnya. Jangan hantar rahsia atau maklumat sensitif. Terdapat had harian kecil bagi setiap pemasangan."),
    ("d_consent_body_local", "Apabila ARA Cloud dihidupkan, mesej sembang anda pergi ke pelayan ARA yang berjalan pada komputer ini (gelung setempat). Pelayan itu boleh memajukannya melalui internet kepada pembekal AI yang dikonfigurasikan. Proksi setempat tidak menjadikan pemprosesan di pembekal itu setempat. Hanya teks sembang dihantar. E-mel, nombor telefon, nombor kad dan nombor pengenalan disamarkan setakat mungkin, tetapi nama, alamat dan seluruh teks tidak. Dasar pembekal berbeza dan boleh berubah, dan kami tidak mengawalnya. Jangan hantar rahsia atau maklumat sensitif."),
    ("d_online_banner_local", "Mod dalam talian: teks anda melalui pelayan ARA pada PC ini dan kemudian mungkin ke pembekal luar. Privasi tidak dijamin."),
    ("d_encrypted", "Sembang disulitkan pada cakera."),
    ("d_chat_default", "Sembang"),
    ("d_download_model", "Muat turun model"),
    ("d_cloud_model", "ARA Cloud (dalam talian)"),
    ("d_cancelled", "Tiada apa dihantar: mod dalam talian memerlukan kebenaran anda dahulu."),
    ("d_strict", "Mod luar talian ketat dihidupkan."),
    ("d_error", "Ada sesuatu yang tidak kena: "),
    ("d_not_installed", "Model belum dimuat turun"),
    ("d_dl_start", "Memulakan muat turun..."),
    ("d_dl_progress", "Memuat turun... "),
    ("d_dl_done", "Dimuat turun dan integriti disemak (SHA-256)."),
    ("d_dl_fail", "Muat turun gagal: "),
    ("d_stopped", "berhenti"),
    ("d_auto_note", "Bahasa yang ditanda telefon sebagai terjemahan automatik belum disemak oleh penutur asli. Teks yang tiada dipaparkan dalam bahasa Inggeris."),
];

const VI: Table = &[
    ("backup_passphrase_title", "Cụm mật khẩu sao lưu"),
    ("export_done", "Đã xuất bản sao lưu."),
    ("mission_goal_hint", "ARA nên làm gì?"),
    ("mission_max_steps", "Số bước tối đa"),
    ("mission_schedule_repeat_daily", "Lặp lại hằng ngày"),
    ("online_consent_accept", "Tôi hiểu, bật lên"),
    ("online_consent_cancel", "Hủy"),
    ("online_consent_title", "Bật ARA Cloud?"),
    ("privacy_log_empty", "Chưa ghi gì."),
    ("privacy_log_title", "Nhật ký riêng tư"),
    ("security_checks_run", "Đã chạy kiểm tra: %1$s"),
    ("security_no_findings", "Không có phát hiện."),
    ("security_score", "Điểm: %1$d / 100"),
    ("skills_title", "Kỹ năng và quyền"),
    ("strict_offline_title", "Chế độ ngoại tuyến nghiêm ngặt"),
    ("wipe_done_restart", "Đã xóa toàn bộ dữ liệu. Khởi động lại ứng dụng."),
    ("d_security_note", "Kiểm tra giới hạn các tệp mô hình, trạng thái bản dựng và gỡ lỗi cùng cổng TCP của ứng dụng này trên Windows. Không phải quét toàn bộ thiết bị và không bảo đảm an toàn."),
    ("d_strict_note", "Chặn trò chuyện ARA Cloud trước khi mở kết nối. Các lượt tải mô hình do bạn tự khởi động vẫn chạy."),
    ("d_backup_note", "Bản sao lưu di động được mã hóa bằng cụm mật khẩu gồm trò chuyện, tác vụ, lịch và cài đặt. Mô hình, nhật ký riêng tư và khóa Windows không được gồm. Ít nhất 12 ký tự; không thể khôi phục cụm mật khẩu. Khôi phục sẽ thay thế trò chuyện và cài đặt hiện tại."),
    ("d_backup_path", "Đường dẫn đầy đủ tới tệp sao lưu (.arad)"),
    ("d_wipe_body", "Xóa khỏi PC này trò chuyện, tác vụ, lịch, cài đặt, nhật ký riêng tư và mốc toàn vẹn của ứng dụng này. Mô hình và bản sao lưu đã xuất được giữ lại. Không thể hoàn tác."),
    ("d_privacy_note", "Nhật ký sự kiện cục bộ giới hạn: trò chuyện cục bộ và đám mây, chặn ngoại tuyến, quét và sao lưu. Không có nội dung tin nhắn hay đường dẫn tệp."),
    ("d_restore_confirm", "Tôi xác nhận thay trò chuyện và cài đặt hiện tại bằng bản sao lưu này"),
    ("d_delete_scope", "Xóa trò chuyện, tác vụ và cài đặt"),
    ("d_restore_done", "Đã khôi phục trò chuyện và cài đặt."),
    ("d_tasks_note", "Chỉ tác vụ cục bộ. Chọn một mô hình cục bộ đã cài. Các bước và lịch chỉ chạy khi ứng dụng mở; chúng tiếp tục khi mở lại. Trường số: số bước tối đa, số phút tối đa, độ trễ tính bằng phút (0 là bắt đầu ngay). Hiện chỉ có công cụ thuần cục bộ, không internet và không hành động bên ngoài."),
    ("d_create_task", "Tạo tác vụ"),
    ("d_pause", "Tạm dừng"),
    ("d_resume", "Tiếp tục"),
    ("d_max_minutes", "Số phút tối đa"),
    ("d_delay_minutes", "Độ trễ phút (0 = ngay)"),
    ("d_scheduled_title", "Tác vụ đã lên lịch"),
    ("d_in_minutes", "sau %1$d phút"),
    ("d_retry_nothing", "Không có câu hỏi trước để gửi lại."),
    ("d_stopping", "Đang dừng..."),
    ("d_empty", "Bắt đầu cuộc trò chuyện mới. Mô hình cục bộ chạy trên PC này và không có gì rời khỏi đây."),
    ("d_online_banner", "Chế độ trực tuyến: văn bản trò chuyện rời PC này tới máy chủ ARA rồi tới nhà cung cấp bên ngoài. Không riêng tư."),
    ("d_consent_body", "Khi ARA Cloud bật, tin nhắn của bạn rời máy tính này qua internet. Chúng đi qua proxy ARA bạn đã cấu hình tới các nhà cung cấp AI bên ngoài. Chỉ văn bản trò chuyện được gửi. Email, số điện thoại, số thẻ và số giấy tờ được che tối đa có thể, nhưng tên, địa chỉ và phần còn lại của văn bản thì không. Chính sách của nhà cung cấp khác nhau và có thể thay đổi, và chúng tôi không kiểm soát được. Đừng gửi bí mật hay thông tin nhạy cảm. Có giới hạn nhỏ mỗi ngày cho mỗi bản cài."),
    ("d_consent_body_local", "Khi ARA Cloud bật, tin nhắn của bạn đi tới máy chủ ARA chạy trên chính máy tính này (loopback). Máy chủ đó có thể chuyển tiếp chúng qua internet tới các nhà cung cấp AI đã cấu hình. Proxy chạy cục bộ không làm cho xử lý ở nhà cung cấp thành cục bộ. Chỉ văn bản trò chuyện được gửi. Email, số điện thoại, số thẻ và số giấy tờ được che tối đa có thể, nhưng tên, địa chỉ và phần còn lại của văn bản thì không. Chính sách của nhà cung cấp khác nhau và có thể thay đổi, và chúng tôi không kiểm soát được. Đừng gửi bí mật hay thông tin nhạy cảm."),
    ("d_online_banner_local", "Chế độ trực tuyến: văn bản của bạn đi qua máy chủ ARA trên PC này và sau đó có thể tới nhà cung cấp bên ngoài. Không bảo đảm riêng tư."),
    ("d_encrypted", "Trò chuyện được mã hóa trên đĩa."),
    ("d_chat_default", "Trò chuyện"),
    ("d_download_model", "Tải mô hình"),
    ("d_cloud_model", "ARA Cloud (trực tuyến)"),
    ("d_cancelled", "Không gửi gì: chế độ trực tuyến cần bạn đồng ý trước."),
    ("d_strict", "Chế độ ngoại tuyến nghiêm ngặt đang bật."),
    ("d_error", "Đã có lỗi: "),
    ("d_not_installed", "Mô hình chưa được tải"),
    ("d_dl_start", "Bắt đầu tải..."),
    ("d_dl_progress", "Đang tải... "),
    ("d_dl_done", "Đã tải và kiểm tra toàn vẹn (SHA-256)."),
    ("d_dl_fail", "Tải thất bại: "),
    ("d_stopped", "đã dừng"),
    ("d_auto_note", "Các ngôn ngữ mà điện thoại đánh dấu là dịch tự động chưa được người bản ngữ xem lại. Văn bản thiếu hiển thị bằng tiếng Anh."),
];

const HI: Table = &[
    ("backup_passphrase_title", "बैकअप पासफ़्रेज़"),
    ("export_done", "बैकअप निर्यात हो गया।"),
    ("mission_goal_hint", "ARA को क्या करना चाहिए?"),
    ("mission_max_steps", "अधिकतम चरण"),
    ("mission_schedule_repeat_daily", "रोज़ दोहराएँ"),
    ("online_consent_accept", "मैं समझ गया, चालू करें"),
    ("online_consent_cancel", "रद्द करें"),
    ("online_consent_title", "ARA Cloud चालू करें?"),
    ("privacy_log_empty", "अभी कुछ दर्ज नहीं हुआ।"),
    ("privacy_log_title", "गोपनीयता लॉग"),
    ("security_checks_run", "चलाए गए जाँच: %1$s"),
    ("security_no_findings", "कोई बात नहीं मिली।"),
    ("security_score", "स्कोर: %1$d / 100"),
    ("skills_title", "कौशल और अनुमतियाँ"),
    ("strict_offline_title", "सख़्त ऑफ़लाइन मोड"),
    ("wipe_done_restart", "सारा डेटा मिट गया। ऐप फिर से शुरू करें।"),
    ("d_security_note", "Windows पर मॉडल फ़ाइलों, बिल्ड और डीबग स्थिति तथा इस ऐप के TCP पोर्ट की सीमित जाँच। पूरे डिवाइस का स्कैन या सुरक्षा की गारंटी नहीं।"),
    ("d_strict_note", "कनेक्शन खुलने से पहले ARA Cloud चैट रोकता है। आपकी शुरू की गई मॉडल डाउनलोड फिर भी चलती रहती हैं।"),
    ("d_backup_note", "चैट, कार्य, शेड्यूल और सेटिंग्स का पासफ़्रेज़ से एन्क्रिप्टेड पोर्टेबल बैकअप। मॉडल, गोपनीयता लॉग और Windows कुंजी शामिल नहीं। कम से कम 12 अक्षर; पासफ़्रेज़ वापस नहीं पाया जा सकता। पुनर्स्थापन मौजूदा चैट और सेटिंग्स बदल देता है।"),
    ("d_backup_path", "बैकअप फ़ाइल का पूरा पथ (.arad)"),
    ("d_wipe_body", "इस ऐप की चैट, कार्य, शेड्यूल, सेटिंग्स, गोपनीयता लॉग और इंटीग्रिटी बेसलाइन इस PC से मिटाता है। मॉडल और निर्यात किए गए बैकअप बने रहते हैं। इसे वापस नहीं किया जा सकता।"),
    ("d_privacy_note", "सीमित स्थानीय इवेंट लॉग: स्थानीय और क्लाउड चैट, ऑफ़लाइन ब्लॉक, स्कैन और बैकअप। कोई संदेश टेक्स्ट या फ़ाइल पथ नहीं।"),
    ("d_restore_confirm", "मैं पुष्टि करता हूँ कि यह बैकअप मेरी मौजूदा चैट और सेटिंग्स बदल दे"),
    ("d_delete_scope", "चैट, कार्य और सेटिंग्स मिटाएँ"),
    ("d_restore_done", "चैट और सेटिंग्स बहाल हो गईं।"),
    ("d_tasks_note", "केवल स्थानीय कार्य। इंस्टॉल किया गया स्थानीय मॉडल चुनें। चरण और शेड्यूल केवल तब चलते हैं जब ऐप खुला हो; दोबारा खोलने पर जारी रहते हैं। संख्या फ़ील्ड: अधिकतम चरण, अधिकतम मिनट, मिनट में देरी (0 = अभी)। फ़िलहाल केवल शुद्ध स्थानीय टूल, इंटरनेट या बाहरी क्रियाएँ नहीं।"),
    ("d_create_task", "कार्य बनाएँ"),
    ("d_pause", "रोकें"),
    ("d_resume", "जारी रखें"),
    ("d_max_minutes", "अधिकतम मिनट"),
    ("d_delay_minutes", "देरी मिनट में (0 = अभी)"),
    ("d_scheduled_title", "शेड्यूल किए गए कार्य"),
    ("d_in_minutes", "%1$d मिनट में"),
    ("d_retry_nothing", "दोबारा भेजने के लिए कोई पिछला सवाल नहीं है।"),
    ("d_stopping", "रोका जा रहा है..."),
    ("d_empty", "नई चैट शुरू करें। स्थानीय मॉडल इसी PC पर चलते हैं और कुछ बाहर नहीं जाता।"),
    ("d_online_banner", "ऑनलाइन मोड: आपकी चैट का टेक्स्ट इस PC से ARA सर्वर और फिर बाहरी प्रदाता के पास जाता है। निजी नहीं।"),
    ("d_consent_body", "जब ARA Cloud चालू हो, आपके संदेश इंटरनेट से इस कंप्यूटर से बाहर जाते हैं। वे आपके सेट किए गए ARA प्रॉक्सी से बाहरी AI प्रदाताओं के पास जाते हैं। केवल चैट टेक्स्ट भेजा जाता है। ईमेल, फ़ोन नंबर, कार्ड नंबर और पहचान नंबर जहाँ तक संभव हो छिपाए जाते हैं, पर नाम, पते और बाकी टेक्स्ट नहीं। प्रदाताओं की नीतियाँ अलग हैं और बदल सकती हैं, और हम उन्हें नियंत्रित नहीं करते। रहस्य या संवेदनशील जानकारी न भेजें। प्रति इंस्टॉल एक छोटी दैनिक सीमा है।"),
    ("d_consent_body_local", "जब ARA Cloud चालू हो, आपके संदेश इसी कंप्यूटर पर चल रहे ARA सर्वर (लूपबैक) को जाते हैं। वह सर्वर उन्हें इंटरनेट से अपने सेट किए गए AI प्रदाताओं को भेज सकता है। प्रॉक्सी का स्थानीय होना प्रदाता की प्रोसेसिंग को स्थानीय नहीं बनाता। केवल चैट टेक्स्ट भेजा जाता है। ईमेल, फ़ोन नंबर, कार्ड नंबर और पहचान नंबर जहाँ तक संभव हो छिपाए जाते हैं, पर नाम, पते और बाकी टेक्स्ट नहीं। प्रदाताओं की नीतियाँ अलग हैं और बदल सकती हैं, और हम उन्हें नियंत्रित नहीं करते। रहस्य या संवेदनशील जानकारी न भेजें।"),
    ("d_online_banner_local", "ऑनलाइन मोड: आपका टेक्स्ट इस PC के ARA सर्वर से गुज़रता है और फिर बाहरी प्रदाता के पास जा सकता है। गोपनीयता की गारंटी नहीं।"),
    ("d_encrypted", "चैट डिस्क पर एन्क्रिप्टेड हैं।"),
    ("d_chat_default", "चैट"),
    ("d_download_model", "मॉडल डाउनलोड करें"),
    ("d_cloud_model", "ARA Cloud (ऑनलाइन)"),
    ("d_cancelled", "कुछ नहीं भेजा गया: ऑनलाइन मोड के लिए पहले आपकी अनुमति चाहिए।"),
    ("d_strict", "सख़्त ऑफ़लाइन मोड चालू है।"),
    ("d_error", "कुछ गड़बड़ हो गई: "),
    ("d_not_installed", "मॉडल डाउनलोड नहीं है"),
    ("d_dl_start", "डाउनलोड शुरू हो रहा है..."),
    ("d_dl_progress", "डाउनलोड हो रहा है... "),
    ("d_dl_done", "डाउनलोड हुआ और इंटीग्रिटी जाँची गई (SHA-256)।"),
    ("d_dl_fail", "डाउनलोड विफल: "),
    ("d_stopped", "रुका"),
    ("d_auto_note", "जिन भाषाओं को फ़ोन स्वतः अनूदित बताता है, उन्हें मातृभाषी ने नहीं देखा। गुम टेक्स्ट अंग्रेज़ी में दिखता है।"),
];

const ZH: Table = &[
    ("backup_passphrase_title", "备份口令"),
    ("export_done", "备份已导出。"),
    ("mission_goal_hint", "ARA 应该做什么？"),
    ("mission_max_steps", "最多步骤"),
    ("mission_schedule_repeat_daily", "每天重复"),
    ("online_consent_accept", "我已了解，开启"),
    ("online_consent_cancel", "取消"),
    ("online_consent_title", "开启 ARA Cloud？"),
    ("privacy_log_empty", "尚未记录任何内容。"),
    ("privacy_log_title", "隐私日志"),
    ("security_checks_run", "已运行检查：%1$s"),
    ("security_no_findings", "没有发现问题。"),
    ("security_score", "评分：%1$d / 100"),
    ("skills_title", "技能与权限"),
    ("strict_offline_title", "严格离线模式"),
    ("wipe_done_restart", "所有数据已删除。请重启应用。"),
    ("d_security_note", "在 Windows 上对模型文件、构建和调试状态以及本应用的 TCP 端口做有限检查。不是整机扫描，也不构成安全保证。"),
    ("d_strict_note", "在建立连接之前拦截 ARA Cloud 对话。你自行启动的模型下载仍然可用。"),
    ("d_backup_note", "用口令加密的可移植备份，包含对话、任务、日程和设置。不包含模型、隐私日志和 Windows 密钥。至少 12 个字符；口令无法找回。恢复会替换当前的对话和设置。"),
    ("d_backup_path", "备份文件的完整路径（.arad）"),
    ("d_wipe_body", "从这台电脑删除本应用的对话、任务、日程、设置、隐私日志和完整性基线。模型和已导出的备份会保留。此操作无法撤销。"),
    ("d_privacy_note", "有限的本地事件日志：本地和云端对话、离线拦截、检查和备份。不含消息文本和文件路径。"),
    ("d_restore_confirm", "我确认用此备份替换当前的对话和设置"),
    ("d_delete_scope", "删除对话、任务和设置"),
    ("d_restore_done", "对话和设置已恢复。"),
    ("d_tasks_note", "仅限本地任务。请选择已安装的本地模型。步骤和日程只在应用打开时运行，重新打开后会继续。数字字段：最多步骤、最多分钟、延迟分钟（0 表示立即开始）。目前只有纯本地工具，不联网也不执行外部操作。"),
    ("d_create_task", "创建任务"),
    ("d_pause", "暂停"),
    ("d_resume", "继续"),
    ("d_max_minutes", "最多分钟"),
    ("d_delay_minutes", "延迟分钟（0 = 立即）"),
    ("d_scheduled_title", "已排程任务"),
    ("d_in_minutes", "%1$d 分钟后"),
    ("d_retry_nothing", "没有更早的问题可以重新发送。"),
    ("d_stopping", "正在停止..."),
    ("d_empty", "开始新对话。本地模型在这台电脑上运行，不会有内容离开。"),
    ("d_online_banner", "在线模式：你的对话文本会离开这台电脑前往 ARA 服务器，再前往外部提供商。并非私密。"),
    ("d_consent_body", "开启 ARA Cloud 后，你的消息会通过互联网离开这台电脑，经你配置的 ARA 代理前往外部 AI 提供商。只发送对话文本。邮箱、电话号码、卡号和证件号会尽可能遮蔽，但姓名、地址和其余文本不会。提供商的策略各不相同且可能变化，我们无法控制。请勿发送机密或敏感信息。每次安装有较小的每日限额。"),
    ("d_consent_body_local", "开启 ARA Cloud 后，你的消息会前往运行在这台电脑上的 ARA 服务器（回环）。该服务器可能通过互联网把它们转发给已配置的 AI 提供商。代理在本地运行并不会让提供商的处理变成本地。只发送对话文本。邮箱、电话号码、卡号和证件号会尽可能遮蔽，但姓名、地址和其余文本不会。提供商的策略各不相同且可能变化，我们无法控制。请勿发送机密或敏感信息。"),
    ("d_online_banner_local", "在线模式：你的文本会经过这台电脑上的 ARA 服务器，随后可能前往外部提供商。不保证私密。"),
    ("d_encrypted", "对话在磁盘上加密。"),
    ("d_chat_default", "对话"),
    ("d_download_model", "下载模型"),
    ("d_cloud_model", "ARA Cloud（在线）"),
    ("d_cancelled", "没有发送任何内容：在线模式需要你先同意。"),
    ("d_strict", "严格离线模式已开启。"),
    ("d_error", "出错了： "),
    ("d_not_installed", "模型尚未下载"),
    ("d_dl_start", "正在开始下载..."),
    ("d_dl_progress", "正在下载... "),
    ("d_dl_done", "已下载并通过完整性校验（SHA-256）。"),
    ("d_dl_fail", "下载失败： "),
    ("d_stopped", "已停止"),
    ("d_auto_note", "手机标记为自动翻译的语言未经母语者审阅。缺失的文本以英文显示。"),
];

const JA: Table = &[
    ("backup_passphrase_title", "バックアップのパスフレーズ"),
    ("export_done", "バックアップを書き出しました。"),
    ("mission_goal_hint", "ARA に何をさせますか？"),
    ("mission_max_steps", "最大ステップ数"),
    ("mission_schedule_repeat_daily", "毎日繰り返す"),
    ("online_consent_accept", "理解しました、オンにする"),
    ("online_consent_cancel", "キャンセル"),
    ("online_consent_title", "ARA Cloud をオンにしますか？"),
    ("privacy_log_empty", "まだ記録はありません。"),
    ("privacy_log_title", "プライバシーログ"),
    ("security_checks_run", "実行した検査: %1$s"),
    ("security_no_findings", "問題は見つかりませんでした。"),
    ("security_score", "スコア: %1$d / 100"),
    ("skills_title", "スキルと権限"),
    ("strict_offline_title", "厳格なオフラインモード"),
    ("wipe_done_restart", "すべてのデータを削除しました。アプリを再起動してください。"),
    ("d_security_note", "Windows でのモデルファイル、ビルドとデバッグの状態、このアプリの TCP ポートの限定的な検査です。端末全体のスキャンでも安全の保証でもありません。"),
    ("d_strict_note", "接続を開く前に ARA Cloud のチャットを遮断します。ご自身で開始したモデルのダウンロードは引き続き動作します。"),
    ("d_backup_note", "チャット、タスク、スケジュール、設定をパスフレーズで暗号化した持ち運べるバックアップです。モデル、プライバシーログ、Windows の鍵は含みません。12 文字以上が必要で、パスフレーズは復元できません。復元すると現在のチャットと設定が置き換わります。"),
    ("d_backup_path", "バックアップファイルの完全なパス（.arad）"),
    ("d_wipe_body", "このアプリのチャット、タスク、スケジュール、設定、プライバシーログ、整合性の基準をこの PC から削除します。モデルと書き出したバックアップは残ります。元に戻せません。"),
    ("d_privacy_note", "限定的なローカルイベントログ: ローカルとクラウドのチャット、オフラインの遮断、検査、バックアップ。メッセージ本文やファイルパスは含みません。"),
    ("d_restore_confirm", "このバックアップで現在のチャットと設定を置き換えることを確認します"),
    ("d_delete_scope", "チャット、タスク、設定を削除"),
    ("d_restore_done", "チャットと設定を復元しました。"),
    ("d_tasks_note", "ローカルタスクのみです。インストール済みのローカルモデルを選んでください。ステップとスケジュールはアプリを開いている間だけ実行され、開き直すと再開します。数値項目: 最大ステップ数、最大分数、遅延（分、0 で即時）。現時点では完全にローカルなツールのみで、インターネットや外部操作はありません。"),
    ("d_create_task", "タスクを作成"),
    ("d_pause", "一時停止"),
    ("d_resume", "再開"),
    ("d_max_minutes", "最大分数"),
    ("d_delay_minutes", "遅延（分、0 = すぐ）"),
    ("d_scheduled_title", "スケジュール済みタスク"),
    ("d_in_minutes", "%1$d 分後"),
    ("d_retry_nothing", "再送信できる以前の質問がありません。"),
    ("d_stopping", "停止しています..."),
    ("d_empty", "新しいチャットを始めましょう。ローカルモデルはこの PC で動き、何も外に出ません。"),
    ("d_online_banner", "オンラインモード: チャット本文はこの PC を離れて ARA サーバー、さらに外部プロバイダーへ送られます。プライベートではありません。"),
    ("d_consent_body", "ARA Cloud がオンのとき、メッセージはインターネット経由でこのコンピューターを離れます。設定した ARA プロキシを通って外部の AI プロバイダーへ送られます。送られるのはチャット本文だけです。メールアドレス、電話番号、カード番号、身分証番号は可能な範囲で伏せられますが、氏名、住所、その他の本文は伏せられません。プロバイダーの方針はそれぞれ異なり変更されることがあり、当方は管理していません。秘密や機微な情報を送らないでください。インストールごとに小さな 1 日の上限があります。"),
    ("d_consent_body_local", "ARA Cloud がオンのとき、メッセージはこの同じコンピューターで動く ARA サーバー（ループバック）へ送られます。そのサーバーはインターネット経由で設定済みの AI プロバイダーへ転送することがあります。プロキシがローカルでも、プロバイダー側の処理がローカルになるわけではありません。送られるのはチャット本文だけです。メールアドレス、電話番号、カード番号、身分証番号は可能な範囲で伏せられますが、氏名、住所、その他の本文は伏せられません。プロバイダーの方針はそれぞれ異なり変更されることがあり、当方は管理していません。秘密や機微な情報を送らないでください。"),
    ("d_online_banner_local", "オンラインモード: 本文はこの PC の ARA サーバーを通り、その後外部プロバイダーへ送られることがあります。プライバシーは保証されません。"),
    ("d_encrypted", "チャットはディスク上で暗号化されています。"),
    ("d_chat_default", "チャット"),
    ("d_download_model", "モデルをダウンロード"),
    ("d_cloud_model", "ARA Cloud（オンライン）"),
    ("d_cancelled", "何も送信していません: オンラインモードには先に同意が必要です。"),
    ("d_strict", "厳格なオフラインモードがオンです。"),
    ("d_error", "問題が発生しました: "),
    ("d_not_installed", "モデルがダウンロードされていません"),
    ("d_dl_start", "ダウンロードを開始しています..."),
    ("d_dl_progress", "ダウンロード中... "),
    ("d_dl_done", "ダウンロードし、整合性を確認しました（SHA-256）。"),
    ("d_dl_fail", "ダウンロードに失敗しました: "),
    ("d_stopped", "停止しました"),
    ("d_auto_note", "スマートフォンが自動翻訳と表示する言語は母語話者の確認を受けていません。欠けている文言は英語で表示されます。"),
];

const KO: Table = &[
    ("backup_passphrase_title", "백업 암호 문구"),
    ("export_done", "백업을 내보냈습니다."),
    ("mission_goal_hint", "ARA가 무엇을 해야 하나요?"),
    ("mission_max_steps", "최대 단계"),
    ("mission_schedule_repeat_daily", "매일 반복"),
    ("online_consent_accept", "이해했습니다, 켜기"),
    ("online_consent_cancel", "취소"),
    ("online_consent_title", "ARA Cloud를 켤까요?"),
    ("privacy_log_empty", "아직 기록된 내용이 없습니다."),
    ("privacy_log_title", "개인정보 로그"),
    ("security_checks_run", "실행한 검사: %1$s"),
    ("security_no_findings", "발견된 문제가 없습니다."),
    ("security_score", "점수: %1$d / 100"),
    ("skills_title", "기능과 권한"),
    ("strict_offline_title", "엄격한 오프라인 모드"),
    ("wipe_done_restart", "모든 데이터를 삭제했습니다. 앱을 다시 시작하세요."),
    ("d_security_note", "Windows에서 모델 파일, 빌드 및 디버거 상태, 이 앱의 TCP 포트를 제한적으로 검사합니다. 기기 전체 검사도, 보안 보장도 아닙니다."),
    ("d_strict_note", "연결을 열기 전에 ARA Cloud 채팅을 차단합니다. 직접 시작한 모델 다운로드는 계속 작동합니다."),
    ("d_backup_note", "채팅, 작업, 일정, 설정을 암호 문구로 암호화한 휴대용 백업입니다. 모델, 개인정보 로그, Windows 키는 포함되지 않습니다. 12자 이상이 필요하며 암호 문구는 복구할 수 없습니다. 복원하면 현재 채팅과 설정이 바뀝니다."),
    ("d_backup_path", "백업 파일의 전체 경로(.arad)"),
    ("d_wipe_body", "이 앱의 채팅, 작업, 일정, 설정, 개인정보 로그, 무결성 기준선을 이 PC에서 삭제합니다. 모델과 내보낸 백업은 유지됩니다. 되돌릴 수 없습니다."),
    ("d_privacy_note", "제한적인 로컬 이벤트 로그: 로컬 및 클라우드 채팅, 오프라인 차단, 검사, 백업. 메시지 본문과 파일 경로는 없습니다."),
    ("d_restore_confirm", "이 백업으로 현재 채팅과 설정을 바꾸는 것을 확인합니다"),
    ("d_delete_scope", "채팅, 작업, 설정 삭제"),
    ("d_restore_done", "채팅과 설정을 복원했습니다."),
    ("d_tasks_note", "로컬 작업만 가능합니다. 설치된 로컬 모델을 선택하세요. 단계와 일정은 앱이 열려 있는 동안에만 실행되며 다시 열면 이어집니다. 숫자 항목: 최대 단계, 최대 분, 지연 분(0이면 바로 시작). 현재는 순수 로컬 도구만 있으며 인터넷이나 외부 작업은 없습니다."),
    ("d_create_task", "작업 만들기"),
    ("d_pause", "일시정지"),
    ("d_resume", "계속"),
    ("d_max_minutes", "최대 분"),
    ("d_delay_minutes", "지연 분(0 = 지금)"),
    ("d_scheduled_title", "예약된 작업"),
    ("d_in_minutes", "%1$d분 후"),
    ("d_retry_nothing", "다시 보낼 이전 질문이 없습니다."),
    ("d_stopping", "중지하는 중..."),
    ("d_empty", "새 채팅을 시작하세요. 로컬 모델은 이 PC에서 실행되고 아무것도 나가지 않습니다."),
    ("d_online_banner", "온라인 모드: 채팅 텍스트가 이 PC를 떠나 ARA 서버와 외부 제공자로 전송됩니다. 비공개가 아닙니다."),
    ("d_consent_body", "ARA Cloud가 켜져 있으면 메시지가 인터넷을 통해 이 컴퓨터를 떠납니다. 설정한 ARA 프록시를 거쳐 외부 AI 제공자로 전송됩니다. 채팅 텍스트만 전송됩니다. 이메일, 전화번호, 카드 번호, 신분증 번호는 가능한 범위에서 가려지지만 이름, 주소, 나머지 텍스트는 가려지지 않습니다. 제공자 정책은 서로 다르고 바뀔 수 있으며 당사가 통제하지 않습니다. 비밀이나 민감한 정보를 보내지 마세요. 설치당 작은 일일 한도가 있습니다."),
    ("d_consent_body_local", "ARA Cloud가 켜져 있으면 메시지가 이 컴퓨터에서 실행되는 ARA 서버(루프백)로 갑니다. 그 서버는 인터넷을 통해 설정된 AI 제공자에게 전달할 수 있습니다. 프록시가 로컬이어도 제공자 측 처리가 로컬이 되지는 않습니다. 채팅 텍스트만 전송됩니다. 이메일, 전화번호, 카드 번호, 신분증 번호는 가능한 범위에서 가려지지만 이름, 주소, 나머지 텍스트는 가려지지 않습니다. 제공자 정책은 서로 다르고 바뀔 수 있으며 당사가 통제하지 않습니다. 비밀이나 민감한 정보를 보내지 마세요."),
    ("d_online_banner_local", "온라인 모드: 텍스트가 이 PC의 ARA 서버를 거쳐 외부 제공자로 갈 수 있습니다. 비공개가 보장되지 않습니다."),
    ("d_encrypted", "채팅은 디스크에서 암호화됩니다."),
    ("d_chat_default", "채팅"),
    ("d_download_model", "모델 다운로드"),
    ("d_cloud_model", "ARA Cloud(온라인)"),
    ("d_cancelled", "아무것도 전송되지 않았습니다: 온라인 모드는 먼저 동의가 필요합니다."),
    ("d_strict", "엄격한 오프라인 모드가 켜져 있습니다."),
    ("d_error", "문제가 발생했습니다: "),
    ("d_not_installed", "모델이 다운로드되지 않았습니다"),
    ("d_dl_start", "다운로드를 시작하는 중..."),
    ("d_dl_progress", "다운로드 중... "),
    ("d_dl_done", "다운로드하고 무결성을 확인했습니다(SHA-256)."),
    ("d_dl_fail", "다운로드 실패: "),
    ("d_stopped", "중지됨"),
    ("d_auto_note", "휴대폰이 자동 번역으로 표시한 언어는 원어민 검토를 거치지 않았습니다. 빠진 문구는 영어로 표시됩니다."),
];

const SW: Table = &[
    ("backup_passphrase_title", "Neno la siri la nakala rudufu"),
    ("export_done", "Nakala rudufu imehamishwa."),
    ("mission_goal_hint", "ARA ifanye nini?"),
    ("mission_max_steps", "Hatua za juu"),
    ("mission_schedule_repeat_daily", "Rudia kila siku"),
    ("online_consent_accept", "Nimeelewa, washa"),
    ("online_consent_cancel", "Ghairi"),
    ("online_consent_title", "Washa ARA Cloud?"),
    ("privacy_log_empty", "Hakuna kilichorekodiwa bado."),
    ("privacy_log_title", "Kumbukumbu ya faragha"),
    ("security_checks_run", "Ukaguzi uliofanyika: %1$s"),
    ("security_no_findings", "Hakuna kilichogunduliwa."),
    ("security_score", "Alama: %1$d / 100"),
    ("skills_title", "Ujuzi na ruhusa"),
    ("strict_offline_title", "Hali kali ya nje ya mtandao"),
    ("wipe_done_restart", "Data yote imefutwa. Anzisha programu upya."),
    ("d_security_note", "Ukaguzi mdogo wa faili za modeli, hali ya ujenzi na utatuzi, na bandari za TCP za programu hii kwenye Windows. Si uchunguzi wa kifaa chote wala uhakika wa usalama."),
    ("d_strict_note", "Huzuia gumzo za ARA Cloud kabla ya kufungua muunganisho. Upakuaji wa modeli unaoanzisha mwenyewe bado unafanya kazi."),
    ("d_backup_note", "Nakala rudufu inayobebeka iliyosimbwa kwa neno la siri ya gumzo, kazi, ratiba na mipangilio. Modeli, kumbukumbu ya faragha na ufunguo wa Windows hazijumuishwi. Angalau herufi 12; neno la siri haliwezi kurejeshwa. Kurejesha hubadilisha gumzo na mipangilio ya sasa."),
    ("d_backup_path", "Njia kamili ya faili ya nakala rudufu (.arad)"),
    ("d_wipe_body", "Hufuta kutoka kompyuta hii gumzo, kazi, ratiba, mipangilio, kumbukumbu ya faragha na msingi wa uadilifu wa programu hii. Modeli na nakala rudufu zilizohamishwa hubaki. Haliwezi kutenduliwa."),
    ("d_privacy_note", "Kumbukumbu ndogo ya matukio ya ndani: gumzo la ndani na la wingu, vizuizi vya nje ya mtandao, ukaguzi na nakala rudufu. Hakuna maandishi ya ujumbe wala njia za faili."),
    ("d_restore_confirm", "Nathibitisha kubadilisha gumzo na mipangilio yangu ya sasa na nakala hii"),
    ("d_delete_scope", "Futa gumzo, kazi na mipangilio"),
    ("d_restore_done", "Gumzo na mipangilio vimerejeshwa."),
    ("d_tasks_note", "Kazi za ndani pekee. Chagua modeli ya ndani iliyosakinishwa. Hatua na ratiba hufanya kazi tu wakati programu imefunguliwa; huendelea unapofungua tena. Sehemu za namba: hatua za juu, dakika za juu, ucheleweshaji kwa dakika (0 huanza sasa). Kwa sasa zana za ndani pekee, hakuna intaneti wala vitendo vya nje."),
    ("d_create_task", "Unda kazi"),
    ("d_pause", "Simamisha kwa muda"),
    ("d_resume", "Endelea"),
    ("d_max_minutes", "Dakika za juu"),
    ("d_delay_minutes", "Ucheleweshaji kwa dakika (0 = sasa)"),
    ("d_scheduled_title", "Kazi zilizoratibiwa"),
    ("d_in_minutes", "baada ya dakika %1$d"),
    ("d_retry_nothing", "Hakuna swali la awali la kutumwa tena."),
    ("d_stopping", "Inasimamisha..."),
    ("d_empty", "Anzisha gumzo jipya. Modeli za ndani hufanya kazi kwenye kompyuta hii na hakuna kinachotoka."),
    ("d_online_banner", "Hali ya mtandaoni: maandishi ya gumzo yako yanaondoka kwenye kompyuta hii kwenda kwa seva ya ARA kisha kwa mtoa huduma wa nje. Si ya faragha."),
    ("d_consent_body", "ARA Cloud ikiwa imewashwa, ujumbe wako unaondoka kwenye kompyuta hii kwa njia ya intaneti. Unapita kwenye proksi ya ARA uliyoweka kwenda kwa watoa huduma wa AI wa nje. Maandishi ya gumzo pekee hutumwa. Barua pepe, namba za simu, namba za kadi na namba za utambulisho hufichwa kadri inavyowezekana, lakini majina, anwani na maandishi mengine hayafichwi. Sera za watoa huduma zinatofautiana na zinaweza kubadilika, na hatuzidhibiti. Usitume siri au taarifa nyeti. Kuna kikomo kidogo cha kila siku kwa kila usakinishaji."),
    ("d_consent_body_local", "ARA Cloud ikiwa imewashwa, ujumbe wako unaenda kwa seva ya ARA inayofanya kazi kwenye kompyuta hii hii (loopback). Seva hiyo inaweza kupeleka ujumbe kwa njia ya intaneti kwa watoa huduma wa AI waliosanidiwa. Proksi ya ndani haifanyi uchakataji wa mtoa huduma kuwa wa ndani. Maandishi ya gumzo pekee hutumwa. Barua pepe, namba za simu, namba za kadi na namba za utambulisho hufichwa kadri inavyowezekana, lakini majina, anwani na maandishi mengine hayafichwi. Sera za watoa huduma zinatofautiana na zinaweza kubadilika, na hatuzidhibiti. Usitume siri au taarifa nyeti."),
    ("d_online_banner_local", "Hali ya mtandaoni: maandishi yako hupita kwenye seva ya ARA kwenye kompyuta hii kisha yanaweza kwenda kwa mtoa huduma wa nje. Faragha haihakikishwi."),
    ("d_encrypted", "Gumzo husimbwa kwenye diski."),
    ("d_chat_default", "Gumzo"),
    ("d_download_model", "Pakua modeli"),
    ("d_cloud_model", "ARA Cloud (mtandaoni)"),
    ("d_cancelled", "Hakuna kilichotumwa: hali ya mtandaoni inahitaji idhini yako kwanza."),
    ("d_strict", "Hali kali ya nje ya mtandao imewashwa."),
    ("d_error", "Kuna kitu kilienda vibaya: "),
    ("d_not_installed", "Modeli haijapakuliwa"),
    ("d_dl_start", "Inaanza kupakua..."),
    ("d_dl_progress", "Inapakua... "),
    ("d_dl_done", "Imepakuliwa na uadilifu umethibitishwa (SHA-256)."),
    ("d_dl_fail", "Upakuaji umeshindikana: "),
    ("d_stopped", "imesimama"),
    ("d_auto_note", "Lugha ambazo simu inaweka alama kuwa zilitafsiriwa kiotomatiki hazijakaguliwa na mzawa. Maandishi yanayokosekana yanaonekana kwa Kiingereza."),
];

const EL: Table = &[
    ("backup_passphrase_title", "Φράση πρόσβασης αντιγράφου"),
    ("export_done", "Το αντίγραφο εξήχθη."),
    ("mission_goal_hint", "Τι να κάνει το ARA;"),
    ("mission_max_steps", "Μέγ. βήματα"),
    ("mission_schedule_repeat_daily", "Επανάληψη καθημερινά"),
    ("online_consent_accept", "Καταλαβαίνω, ενεργοποίηση"),
    ("online_consent_cancel", "Άκυρο"),
    ("online_consent_title", "Ενεργοποίηση ARA Cloud;"),
    ("privacy_log_empty", "Δεν έχει καταγραφεί τίποτα ακόμη."),
    ("privacy_log_title", "Αρχείο απορρήτου"),
    ("security_checks_run", "Έλεγχοι που εκτελέστηκαν: %1$s"),
    ("security_no_findings", "Κανένα εύρημα."),
    ("security_score", "Βαθμολογία: %1$d / 100"),
    ("skills_title", "Δεξιότητες και άδειες"),
    ("strict_offline_title", "Αυστηρή λειτουργία εκτός σύνδεσης"),
    ("wipe_done_restart", "Όλα τα δεδομένα διαγράφηκαν. Επανεκκινήστε την εφαρμογή."),
    ("d_security_note", "Περιορισμένοι έλεγχοι αρχείων μοντέλων, κατάστασης build και debugger και θυρών TCP αυτής της εφαρμογής στα Windows. Δεν είναι σάρωση όλης της συσκευής ούτε εγγύηση ασφάλειας."),
    ("d_strict_note", "Μπλοκάρει τις συνομιλίες ARA Cloud πριν ανοίξει σύνδεση. Οι λήψεις μοντέλων που ξεκινάτε εσείς λειτουργούν ακόμη."),
    ("d_backup_note", "Φορητό αντίγραφο κρυπτογραφημένο με φράση πρόσβασης για συνομιλίες, εργασίες, χρονοδιαγράμματα και ρυθμίσεις. Μοντέλα, αρχείο απορρήτου και κλειδί Windows εξαιρούνται. Τουλάχιστον 12 χαρακτήρες· η φράση δεν ανακτάται. Η επαναφορά αντικαθιστά τις τρέχουσες συνομιλίες και ρυθμίσεις."),
    ("d_backup_path", "Πλήρης διαδρομή του αρχείου αντιγράφου (.arad)"),
    ("d_wipe_body", "Διαγράφει από αυτόν τον υπολογιστή τις συνομιλίες, εργασίες, χρονοδιαγράμματα, ρυθμίσεις, το αρχείο απορρήτου και τη βάση ακεραιότητας αυτής της εφαρμογής. Τα μοντέλα και τα εξαγόμενα αντίγραφα διατηρούνται. Δεν αναιρείται."),
    ("d_privacy_note", "Περιορισμένο τοπικό αρχείο συμβάντων: τοπική και cloud συνομιλία, αποκλεισμοί εκτός σύνδεσης, έλεγχοι και αντίγραφα. Χωρίς κείμενο μηνυμάτων ή διαδρομές αρχείων."),
    ("d_restore_confirm", "Επιβεβαιώνω ότι αυτό το αντίγραφο αντικαθιστά τις τρέχουσες συνομιλίες και ρυθμίσεις μου"),
    ("d_delete_scope", "Διαγραφή συνομιλιών, εργασιών και ρυθμίσεων"),
    ("d_restore_done", "Οι συνομιλίες και οι ρυθμίσεις επαναφέρθηκαν."),
    ("d_tasks_note", "Μόνο τοπικές εργασίες. Επιλέξτε ένα εγκατεστημένο τοπικό μοντέλο. Τα βήματα και τα χρονοδιαγράμματα εκτελούνται μόνο όσο η εφαρμογή είναι ανοιχτή· συνεχίζουν όταν την ανοίξετε ξανά. Αριθμητικά πεδία: μέγ. βήματα, μέγ. λεπτά, καθυστέρηση σε λεπτά (0 = τώρα). Προς το παρόν μόνο καθαρά τοπικά εργαλεία, χωρίς internet ή εξωτερικές ενέργειες."),
    ("d_create_task", "Δημιουργία εργασίας"),
    ("d_pause", "Παύση"),
    ("d_resume", "Συνέχεια"),
    ("d_max_minutes", "Μέγ. λεπτά"),
    ("d_delay_minutes", "Καθυστέρηση σε λεπτά (0 = τώρα)"),
    ("d_scheduled_title", "Προγραμματισμένες εργασίες"),
    ("d_in_minutes", "σε %1$d λεπτά"),
    ("d_retry_nothing", "Δεν υπάρχει προηγούμενη ερώτηση για αποστολή ξανά."),
    ("d_stopping", "Διακοπή..."),
    ("d_empty", "Ξεκινήστε νέα συνομιλία. Τα τοπικά μοντέλα εκτελούνται σε αυτόν τον υπολογιστή και τίποτα δεν φεύγει."),
    ("d_online_banner", "Λειτουργία σε σύνδεση: το κείμενο της συνομιλίας φεύγει από αυτόν τον υπολογιστή προς τον διακομιστή ARA και μετά σε εξωτερικό πάροχο. Δεν είναι ιδιωτικό."),
    ("d_consent_body", "Όταν το ARA Cloud είναι ενεργό, τα μηνύματά σας φεύγουν από αυτόν τον υπολογιστή μέσω internet. Περνούν από τον διαμορφωμένο διακομιστή μεσολάβησης ARA προς εξωτερικούς παρόχους AI. Αποστέλλεται μόνο το κείμενο της συνομιλίας. Email, τηλέφωνα, αριθμοί καρτών και ταυτότητας αποκρύπτονται όσο είναι δυνατόν, αλλά ονόματα, διευθύνσεις και το υπόλοιπο κείμενο όχι. Οι πολιτικές των παρόχων διαφέρουν και μπορούν να αλλάξουν, και δεν τις ελέγχουμε. Μην στέλνετε μυστικά ή ευαίσθητες πληροφορίες. Υπάρχει μικρό ημερήσιο όριο ανά εγκατάσταση."),
    ("d_consent_body_local", "Όταν το ARA Cloud είναι ενεργό, τα μηνύματά σας πηγαίνουν στον διακομιστή ARA που εκτελείται σε αυτόν τον ίδιο υπολογιστή (loopback). Ο διακομιστής μπορεί να τα προωθήσει μέσω internet στους διαμορφωμένους παρόχους AI. Ο τοπικός διακομιστής μεσολάβησης δεν κάνει τοπική την επεξεργασία του παρόχου. Αποστέλλεται μόνο το κείμενο της συνομιλίας. Email, τηλέφωνα, αριθμοί καρτών και ταυτότητας αποκρύπτονται όσο είναι δυνατόν, αλλά ονόματα, διευθύνσεις και το υπόλοιπο κείμενο όχι. Οι πολιτικές των παρόχων διαφέρουν και μπορούν να αλλάξουν, και δεν τις ελέγχουμε. Μην στέλνετε μυστικά ή ευαίσθητες πληροφορίες."),
    ("d_online_banner_local", "Λειτουργία σε σύνδεση: το κείμενό σας περνά από τον διακομιστή ARA σε αυτόν τον υπολογιστή και μετά μπορεί να πάει σε εξωτερικό πάροχο. Το απόρρητο δεν είναι εγγυημένο."),
    ("d_encrypted", "Οι συνομιλίες κρυπτογραφούνται στον δίσκο."),
    ("d_chat_default", "Συνομιλία"),
    ("d_download_model", "Λήψη μοντέλου"),
    ("d_cloud_model", "ARA Cloud (σε σύνδεση)"),
    ("d_cancelled", "Δεν στάλθηκε τίποτα: η λειτουργία σε σύνδεση χρειάζεται πρώτα την άδειά σας."),
    ("d_strict", "Η αυστηρή λειτουργία εκτός σύνδεσης είναι ενεργή."),
    ("d_error", "Κάτι πήγε στραβά: "),
    ("d_not_installed", "Το μοντέλο δεν έχει ληφθεί"),
    ("d_dl_start", "Έναρξη λήψης..."),
    ("d_dl_progress", "Λήψη... "),
    ("d_dl_done", "Λήφθηκε και ελέγχθηκε η ακεραιότητα (SHA-256)."),
    ("d_dl_fail", "Η λήψη απέτυχε: "),
    ("d_stopped", "σταμάτησε"),
    ("d_auto_note", "Οι γλώσσες που το τηλέφωνο σημειώνει ως αυτόματης μετάφρασης δεν έχουν ελεγχθεί από φυσικό ομιλητή. Το κείμενο που λείπει εμφανίζεται στα αγγλικά."),
];

const BN: Table = &[
    ("backup_passphrase_title", "ব্যাকআপ পাসফ্রেজ"),
    ("export_done", "ব্যাকআপ এক্সপোর্ট হয়েছে।"),
    ("mission_goal_hint", "ARA কী করবে?"),
    ("mission_max_steps", "সর্বোচ্চ ধাপ"),
    ("mission_schedule_repeat_daily", "প্রতিদিন পুনরাবৃত্তি"),
    ("online_consent_accept", "বুঝেছি, চালু করুন"),
    ("online_consent_cancel", "বাতিল"),
    ("online_consent_title", "ARA Cloud চালু করবেন?"),
    ("privacy_log_empty", "এখনো কিছু রেকর্ড হয়নি।"),
    ("privacy_log_title", "গোপনীয়তা লগ"),
    ("security_checks_run", "যে যাচাই চালানো হয়েছে: %1$s"),
    ("security_no_findings", "কিছু পাওয়া যায়নি।"),
    ("security_score", "স্কোর: %1$d / 100"),
    ("skills_title", "দক্ষতা ও অনুমতি"),
    ("strict_offline_title", "কঠোর অফলাইন মোড"),
    ("wipe_done_restart", "সব ডেটা মুছে ফেলা হয়েছে। অ্যাপ আবার চালু করুন।"),
    ("d_security_note", "Windows-এ মডেল ফাইল, বিল্ড ও ডিবাগার অবস্থা এবং এই অ্যাপের TCP পোর্টের সীমিত যাচাই। পুরো ডিভাইস স্ক্যান বা নিরাপত্তার নিশ্চয়তা নয়।"),
    ("d_strict_note", "সংযোগ খোলার আগেই ARA Cloud চ্যাট ব্লক করে। আপনি নিজে শুরু করা মডেল ডাউনলোড চলতে থাকে।"),
    ("d_backup_note", "চ্যাট, কাজ, সময়সূচি ও সেটিংসের পাসফ্রেজ-এনক্রিপ্টেড বহনযোগ্য ব্যাকআপ। মডেল, গোপনীয়তা লগ ও Windows কী বাদ। অন্তত ১২ অক্ষর; পাসফ্রেজ ফেরানো যায় না। রিস্টোর বর্তমান চ্যাট ও সেটিংস বদলে দেয়।"),
    ("d_backup_path", "ব্যাকআপ ফাইলের সম্পূর্ণ পথ (.arad)"),
    ("d_wipe_body", "এই অ্যাপের চ্যাট, কাজ, সময়সূচি, সেটিংস, গোপনীয়তা লগ ও ইন্টিগ্রিটি বেসলাইন এই পিসি থেকে মুছে দেয়। মডেল ও এক্সপোর্ট করা ব্যাকআপ থাকে। এটি ফেরানো যায় না।"),
    ("d_privacy_note", "সীমিত স্থানীয় ইভেন্ট লগ: স্থানীয় ও ক্লাউড চ্যাট, অফলাইন ব্লক, স্ক্যান ও ব্যাকআপ। কোনো বার্তার লেখা বা ফাইল পথ নেই।"),
    ("d_restore_confirm", "আমি নিশ্চিত করছি এই ব্যাকআপ আমার বর্তমান চ্যাট ও সেটিংস বদলে দেবে"),
    ("d_delete_scope", "চ্যাট, কাজ ও সেটিংস মুছুন"),
    ("d_restore_done", "চ্যাট ও সেটিংস পুনরুদ্ধার হয়েছে।"),
    ("d_tasks_note", "শুধু স্থানীয় কাজ। ইনস্টল করা স্থানীয় মডেল বাছুন। ধাপ ও সময়সূচি কেবল অ্যাপ খোলা থাকলে চলে; আবার খুললে চলতে থাকে। সংখ্যা ঘর: সর্বোচ্চ ধাপ, সর্বোচ্চ মিনিট, মিনিটে বিলম্ব (০ = এখনই)। এখন কেবল সম্পূর্ণ স্থানীয় টুল, ইন্টারনেট বা বাইরের কাজ নেই।"),
    ("d_create_task", "কাজ তৈরি করুন"),
    ("d_pause", "বিরতি"),
    ("d_resume", "চালু করুন"),
    ("d_max_minutes", "সর্বোচ্চ মিনিট"),
    ("d_delay_minutes", "বিলম্ব মিনিটে (০ = এখন)"),
    ("d_scheduled_title", "নির্ধারিত কাজ"),
    ("d_in_minutes", "%1$d মিনিটে"),
    ("d_retry_nothing", "আবার পাঠানোর মতো আগের কোনো প্রশ্ন নেই।"),
    ("d_stopping", "থামানো হচ্ছে..."),
    ("d_empty", "নতুন চ্যাট শুরু করুন। স্থানীয় মডেল এই পিসিতেই চলে, কিছুই বাইরে যায় না।"),
    ("d_online_banner", "অনলাইন মোড: আপনার চ্যাটের লেখা এই পিসি ছেড়ে ARA সার্ভারে, তারপর বাইরের প্রোভাইডারে যায়। ব্যক্তিগত নয়।"),
    ("d_consent_body", "ARA Cloud চালু থাকলে আপনার বার্তা ইন্টারনেটে এই কম্পিউটার ছেড়ে যায়। সেগুলো আপনার সেট করা ARA প্রক্সি হয়ে বাইরের AI প্রোভাইডারে যায়। কেবল চ্যাটের লেখা পাঠানো হয়। ইমেইল, ফোন নম্বর, কার্ড নম্বর ও পরিচয় নম্বর যথাসম্ভব ঢাকা হয়, কিন্তু নাম, ঠিকানা ও বাকি লেখা ঢাকা হয় না। প্রোভাইডারদের নীতি আলাদা ও বদলাতে পারে, এবং আমরা তা নিয়ন্ত্রণ করি না। গোপন বা সংবেদনশীল তথ্য পাঠাবেন না। প্রতি ইনস্টলে ছোট দৈনিক সীমা আছে।"),
    ("d_consent_body_local", "ARA Cloud চালু থাকলে আপনার বার্তা এই কম্পিউটারেই চলা ARA সার্ভারে (লুপব্যাক) যায়। সেই সার্ভার ইন্টারনেটে সেগুলো সেট করা AI প্রোভাইডারদের কাছে পাঠাতে পারে। প্রক্সি স্থানীয় হলেও প্রোভাইডারের প্রসেসিং স্থানীয় হয় না। কেবল চ্যাটের লেখা পাঠানো হয়। ইমেইল, ফোন নম্বর, কার্ড নম্বর ও পরিচয় নম্বর যথাসম্ভব ঢাকা হয়, কিন্তু নাম, ঠিকানা ও বাকি লেখা ঢাকা হয় না। প্রোভাইডারদের নীতি আলাদা ও বদলাতে পারে, এবং আমরা তা নিয়ন্ত্রণ করি না। গোপন বা সংবেদনশীল তথ্য পাঠাবেন না।"),
    ("d_online_banner_local", "অনলাইন মোড: আপনার লেখা এই পিসির ARA সার্ভার হয়ে যেতে পারে, তারপর বাইরের প্রোভাইডারে যেতে পারে। গোপনীয়তার নিশ্চয়তা নেই।"),
    ("d_encrypted", "চ্যাট ডিস্কে এনক্রিপ্টেড।"),
    ("d_chat_default", "চ্যাট"),
    ("d_download_model", "মডেল ডাউনলোড করুন"),
    ("d_cloud_model", "ARA Cloud (অনলাইন)"),
    ("d_cancelled", "কিছু পাঠানো হয়নি: অনলাইন মোডে আগে আপনার সম্মতি দরকার।"),
    ("d_strict", "কঠোর অফলাইন মোড চালু আছে।"),
    ("d_error", "কিছু ভুল হয়েছে: "),
    ("d_not_installed", "মডেল ডাউনলোড হয়নি"),
    ("d_dl_start", "ডাউনলোড শুরু হচ্ছে..."),
    ("d_dl_progress", "ডাউনলোড হচ্ছে... "),
    ("d_dl_done", "ডাউনলোড হয়েছে ও ইন্টিগ্রিটি যাচাই হয়েছে (SHA-256)।"),
    ("d_dl_fail", "ডাউনলোড ব্যর্থ: "),
    ("d_stopped", "থেমে গেছে"),
    ("d_auto_note", "ফোন যে ভাষাগুলোকে স্বয়ংক্রিয় অনূদিত বলে চিহ্নিত করে সেগুলো মাতৃভাষী দ্বারা যাচাই হয়নি। অনুপস্থিত লেখা ইংরেজিতে দেখায়।"),
];

const TABLES: &[(&str, Table)] = &[
    ("bn", BN),
    ("de", DE),
    ("es", ES),
    ("fa", FA),
    ("fr", FR),
    ("hi", HI),
    ("id", ID),
    ("it", IT),
    ("ja", JA),
    ("ko", KO),
    ("ms", MS),
    ("nl", NL),
    ("pl", PL),
    ("pt", PT),
    ("ru", RU),
    ("sw", SW),
    ("tr", TR),
    ("uk", UK),
    ("ur", UR),
    ("el", EL),
    ("vi", VI),
    ("zh", ZH),
];

const HUB_DE: Table = &[
    ("d_hub_title", "Cloud-Modelle (API Hub)"),
    ("d_hub_note", "Große Modelle mit deinem eigenen API-Schlüssel nutzen. Standardmäßig aus: Erst wenn du einen Anbieter erlaubst, wird etwas gesendet. Der Schlüssel wird vom Betriebssystem geschützt gespeichert."),
    ("d_hub_name", "Name (optional)"),
    ("d_hub_url", "Basis-URL (https://…)"),
    ("d_hub_model", "Modell-ID"),
    ("d_hub_key", "API-Schlüssel"),
    ("d_hub_add", "Anbieter hinzufügen"),
    ("d_hub_allow", "An diesen Anbieter senden erlauben"),
    ("d_hub_remove", "Entfernen"),
    ("d_hub_saved", "Gespeichert."),
];

const HUB_FR: Table = &[
    ("d_hub_title", "Modèles cloud (API Hub)"),
    ("d_hub_note", "Utilisez de grands modèles avec votre propre clé API. Désactivé par défaut : rien n'est envoyé tant que vous n'autorisez pas un fournisseur. La clé est protégée par le système."),
    ("d_hub_name", "Nom (facultatif)"),
    ("d_hub_url", "URL de base (https://…)"),
    ("d_hub_model", "Identifiant du modèle"),
    ("d_hub_key", "Clé API"),
    ("d_hub_add", "Ajouter un fournisseur"),
    ("d_hub_allow", "Autoriser l'envoi à ce fournisseur"),
    ("d_hub_remove", "Supprimer"),
    ("d_hub_saved", "Enregistré."),
];

const HUB_IT: Table = &[
    ("d_hub_title", "Modelli cloud (API Hub)"),
    ("d_hub_note", "Usa modelli grandi con la tua chiave API. Disattivato per impostazione predefinita: nulla viene inviato finché non autorizzi un fornitore. La chiave è protetta dal sistema."),
    ("d_hub_name", "Nome (facoltativo)"),
    ("d_hub_url", "URL di base (https://…)"),
    ("d_hub_model", "ID del modello"),
    ("d_hub_key", "Chiave API"),
    ("d_hub_add", "Aggiungi fornitore"),
    ("d_hub_allow", "Consenti invio a questo fornitore"),
    ("d_hub_remove", "Rimuovi"),
    ("d_hub_saved", "Salvato."),
];

const HUB_NL: Table = &[
    ("d_hub_title", "Cloudmodellen (API Hub)"),
    ("d_hub_note", "Gebruik grote modellen met je eigen API-sleutel. Standaard uit: er wordt niets verzonden tot je een aanbieder toestaat. De sleutel wordt door het systeem beschermd."),
    ("d_hub_name", "Naam (optioneel)"),
    ("d_hub_url", "Basis-URL (https://…)"),
    ("d_hub_model", "Model-ID"),
    ("d_hub_key", "API-sleutel"),
    ("d_hub_add", "Aanbieder toevoegen"),
    ("d_hub_allow", "Verzenden naar deze aanbieder toestaan"),
    ("d_hub_remove", "Verwijderen"),
    ("d_hub_saved", "Opgeslagen."),
];

const HUB_ES: Table = &[
    ("d_hub_title", "Modelos en la nube (API Hub)"),
    ("d_hub_note", "Usa modelos grandes con tu propia clave de API. Desactivado por defecto: no se envía nada hasta que autorices un proveedor. El sistema protege la clave."),
    ("d_hub_name", "Nombre (opcional)"),
    ("d_hub_url", "URL base (https://…)"),
    ("d_hub_model", "ID del modelo"),
    ("d_hub_key", "Clave de API"),
    ("d_hub_add", "Añadir proveedor"),
    ("d_hub_allow", "Permitir enviar a este proveedor"),
    ("d_hub_remove", "Quitar"),
    ("d_hub_saved", "Guardado."),
];

const HUB_TR: Table = &[
    ("d_hub_title", "Bulut modelleri (API Hub)"),
    ("d_hub_note", "Büyük modelleri kendi API anahtarınla kullan. Varsayılan olarak kapalı: bir sağlayıcıya izin verene kadar hiçbir şey gönderilmez. Anahtar sistem tarafından korunur."),
    ("d_hub_name", "Ad (isteğe bağlı)"),
    ("d_hub_url", "Temel URL (https://…)"),
    ("d_hub_model", "Model kimliği"),
    ("d_hub_key", "API anahtarı"),
    ("d_hub_add", "Sağlayıcı ekle"),
    ("d_hub_allow", "Bu sağlayıcıya gönderime izin ver"),
    ("d_hub_remove", "Kaldır"),
    ("d_hub_saved", "Kaydedildi."),
];

const HUB_RU: Table = &[
    ("d_hub_title", "Облачные модели (API Hub)"),
    ("d_hub_note", "Используйте большие модели со своим ключом API. По умолчанию выключено: ничего не отправляется, пока вы не разрешите провайдера. Ключ защищён системой."),
    ("d_hub_name", "Название (необязательно)"),
    ("d_hub_url", "Базовый URL (https://…)"),
    ("d_hub_model", "Идентификатор модели"),
    ("d_hub_key", "Ключ API"),
    ("d_hub_add", "Добавить провайдера"),
    ("d_hub_allow", "Разрешить отправку этому провайдеру"),
    ("d_hub_remove", "Удалить"),
    ("d_hub_saved", "Сохранено."),
];

const HUB_PT: Table = &[
    ("d_hub_title", "Modelos na nuvem (API Hub)"),
    ("d_hub_note", "Use modelos grandes com a sua própria chave de API. Desativado por predefinição: nada é enviado até autorizar um fornecedor. A chave é protegida pelo sistema."),
    ("d_hub_name", "Nome (opcional)"),
    ("d_hub_url", "URL base (https://…)"),
    ("d_hub_model", "ID do modelo"),
    ("d_hub_key", "Chave de API"),
    ("d_hub_add", "Adicionar fornecedor"),
    ("d_hub_allow", "Permitir envio para este fornecedor"),
    ("d_hub_remove", "Remover"),
    ("d_hub_saved", "Guardado."),
];

const HUB_PL: Table = &[
    ("d_hub_title", "Modele w chmurze (API Hub)"),
    ("d_hub_note", "Używaj dużych modeli z własnym kluczem API. Domyślnie wyłączone: nic nie jest wysyłane, dopóki nie zezwolisz dostawcy. Klucz jest chroniony przez system."),
    ("d_hub_name", "Nazwa (opcjonalnie)"),
    ("d_hub_url", "Bazowy URL (https://…)"),
    ("d_hub_model", "Identyfikator modelu"),
    ("d_hub_key", "Klucz API"),
    ("d_hub_add", "Dodaj dostawcę"),
    ("d_hub_allow", "Zezwól na wysyłanie do tego dostawcy"),
    ("d_hub_remove", "Usuń"),
    ("d_hub_saved", "Zapisano."),
];

const HUB_UK: Table = &[
    ("d_hub_title", "Хмарні моделі (API Hub)"),
    ("d_hub_note", "Використовуйте великі моделі зі своїм ключем API. Типово вимкнено: нічого не надсилається, доки ви не дозволите постачальника. Ключ захищений системою."),
    ("d_hub_name", "Назва (необов'язково)"),
    ("d_hub_url", "Базовий URL (https://…)"),
    ("d_hub_model", "Ідентифікатор моделі"),
    ("d_hub_key", "Ключ API"),
    ("d_hub_add", "Додати постачальника"),
    ("d_hub_allow", "Дозволити надсилання цьому постачальнику"),
    ("d_hub_remove", "Видалити"),
    ("d_hub_saved", "Збережено."),
];

const HUB_FA: Table = &[
    ("d_hub_title", "مدل‌های ابری (API Hub)"),
    ("d_hub_note", "از مدل‌های بزرگ با کلید API خودتان استفاده کنید. به‌صورت پیش‌فرض خاموش است: تا اجازه ندهید چیزی فرستاده نمی‌شود. کلید توسط سیستم محافظت می‌شود."),
    ("d_hub_name", "نام (اختیاری)"),
    ("d_hub_url", "نشانی پایه (https://…)"),
    ("d_hub_model", "شناسه مدل"),
    ("d_hub_key", "کلید API"),
    ("d_hub_add", "افزودن ارائه‌دهنده"),
    ("d_hub_allow", "اجازه ارسال به این ارائه‌دهنده"),
    ("d_hub_remove", "حذف"),
    ("d_hub_saved", "ذخیره شد."),
];

const HUB_UR: Table = &[
    ("d_hub_title", "کلاؤڈ ماڈلز (API Hub)"),
    ("d_hub_note", "بڑے ماڈلز اپنی API کلید کے ساتھ استعمال کریں۔ بطور طے شدہ بند: جب تک آپ کسی فراہم کنندہ کی اجازت نہ دیں کچھ نہیں بھیجا جاتا۔ کلید سسٹم محفوظ رکھتا ہے۔"),
    ("d_hub_name", "نام (اختیاری)"),
    ("d_hub_url", "بنیادی URL (https://…)"),
    ("d_hub_model", "ماڈل شناخت"),
    ("d_hub_key", "API کلید"),
    ("d_hub_add", "فراہم کنندہ شامل کریں"),
    ("d_hub_allow", "اس فراہم کنندہ کو بھیجنے کی اجازت دیں"),
    ("d_hub_remove", "ہٹائیں"),
    ("d_hub_saved", "محفوظ ہو گیا۔"),
];

const HUB_ID: Table = &[
    ("d_hub_title", "Model cloud (API Hub)"),
    ("d_hub_note", "Pakai model besar dengan kunci API Anda sendiri. Nonaktif secara bawaan: tidak ada yang dikirim sampai Anda mengizinkan penyedia. Kunci dilindungi sistem."),
    ("d_hub_name", "Nama (opsional)"),
    ("d_hub_url", "URL dasar (https://…)"),
    ("d_hub_model", "ID model"),
    ("d_hub_key", "Kunci API"),
    ("d_hub_add", "Tambah penyedia"),
    ("d_hub_allow", "Izinkan kirim ke penyedia ini"),
    ("d_hub_remove", "Hapus"),
    ("d_hub_saved", "Tersimpan."),
];

const HUB_MS: Table = &[
    ("d_hub_title", "Model awan (API Hub)"),
    ("d_hub_note", "Guna model besar dengan kunci API anda sendiri. Dimatikan secara lalai: tiada apa dihantar sehingga anda membenarkan pembekal. Kunci dilindungi sistem."),
    ("d_hub_name", "Nama (pilihan)"),
    ("d_hub_url", "URL asas (https://…)"),
    ("d_hub_model", "ID model"),
    ("d_hub_key", "Kunci API"),
    ("d_hub_add", "Tambah pembekal"),
    ("d_hub_allow", "Benarkan hantar kepada pembekal ini"),
    ("d_hub_remove", "Buang"),
    ("d_hub_saved", "Disimpan."),
];

const HUB_VI: Table = &[
    ("d_hub_title", "Mô hình đám mây (API Hub)"),
    ("d_hub_note", "Dùng mô hình lớn với khóa API của riêng bạn. Mặc định tắt: không gửi gì cho đến khi bạn cho phép một nhà cung cấp. Khóa được hệ thống bảo vệ."),
    ("d_hub_name", "Tên (không bắt buộc)"),
    ("d_hub_url", "URL cơ sở (https://…)"),
    ("d_hub_model", "ID mô hình"),
    ("d_hub_key", "Khóa API"),
    ("d_hub_add", "Thêm nhà cung cấp"),
    ("d_hub_allow", "Cho phép gửi tới nhà cung cấp này"),
    ("d_hub_remove", "Xóa"),
    ("d_hub_saved", "Đã lưu."),
];

const HUB_HI: Table = &[
    ("d_hub_title", "क्लाउड मॉडल (API Hub)"),
    ("d_hub_note", "अपनी API कुंजी से बड़े मॉडल चलाएँ। डिफ़ॉल्ट रूप से बंद: जब तक आप किसी प्रदाता को अनुमति नहीं देते, कुछ नहीं भेजा जाता। कुंजी सिस्टम द्वारा सुरक्षित रहती है।"),
    ("d_hub_name", "नाम (वैकल्पिक)"),
    ("d_hub_url", "बेस URL (https://…)"),
    ("d_hub_model", "मॉडल आईडी"),
    ("d_hub_key", "API कुंजी"),
    ("d_hub_add", "प्रदाता जोड़ें"),
    ("d_hub_allow", "इस प्रदाता को भेजने की अनुमति दें"),
    ("d_hub_remove", "हटाएँ"),
    ("d_hub_saved", "सहेजा गया।"),
];

const HUB_BN: Table = &[
    ("d_hub_title", "ক্লাউড মডেল (API Hub)"),
    ("d_hub_note", "নিজের API কী দিয়ে বড় মডেল ব্যবহার করুন। ডিফল্টে বন্ধ: আপনি কোনো প্রোভাইডার অনুমোদন না করলে কিছু পাঠানো হয় না। কী সিস্টেম দ্বারা সুরক্ষিত থাকে।"),
    ("d_hub_name", "নাম (ঐচ্ছিক)"),
    ("d_hub_url", "বেস URL (https://…)"),
    ("d_hub_model", "মডেল আইডি"),
    ("d_hub_key", "API কী"),
    ("d_hub_add", "প্রোভাইডার যোগ করুন"),
    ("d_hub_allow", "এই প্রোভাইডারে পাঠানোর অনুমতি দিন"),
    ("d_hub_remove", "সরান"),
    ("d_hub_saved", "সংরক্ষিত।"),
];

const HUB_ZH: Table = &[
    ("d_hub_title", "云端模型（API Hub）"),
    ("d_hub_note", "用自己的 API 密钥使用大型模型。默认关闭：在你允许某个提供商之前不会发送任何内容。密钥由系统保护。"),
    ("d_hub_name", "名称（可选）"),
    ("d_hub_url", "基础 URL（https://…）"),
    ("d_hub_model", "模型 ID"),
    ("d_hub_key", "API 密钥"),
    ("d_hub_add", "添加提供商"),
    ("d_hub_allow", "允许向此提供商发送"),
    ("d_hub_remove", "移除"),
    ("d_hub_saved", "已保存。"),
];

const HUB_JA: Table = &[
    ("d_hub_title", "クラウドモデル（API Hub）"),
    ("d_hub_note", "自分の API キーで大規模モデルを使います。既定ではオフ：プロバイダーを許可するまで何も送信されません。キーはシステムが保護します。"),
    ("d_hub_name", "名前（任意）"),
    ("d_hub_url", "ベース URL（https://…）"),
    ("d_hub_model", "モデル ID"),
    ("d_hub_key", "API キー"),
    ("d_hub_add", "プロバイダーを追加"),
    ("d_hub_allow", "このプロバイダーへの送信を許可"),
    ("d_hub_remove", "削除"),
    ("d_hub_saved", "保存しました。"),
];

const HUB_KO: Table = &[
    ("d_hub_title", "클라우드 모델(API Hub)"),
    ("d_hub_note", "자신의 API 키로 큰 모델을 사용합니다. 기본은 꺼짐: 제공자를 허용하기 전에는 아무것도 전송되지 않습니다. 키는 시스템이 보호합니다."),
    ("d_hub_name", "이름(선택)"),
    ("d_hub_url", "기본 URL(https://…)"),
    ("d_hub_model", "모델 ID"),
    ("d_hub_key", "API 키"),
    ("d_hub_add", "제공자 추가"),
    ("d_hub_allow", "이 제공자에게 전송 허용"),
    ("d_hub_remove", "삭제"),
    ("d_hub_saved", "저장되었습니다."),
];

const HUB_SW: Table = &[
    ("d_hub_title", "Modeli za wingu (API Hub)"),
    ("d_hub_note", "Tumia modeli kubwa kwa ufunguo wako wa API. Imezimwa kwa chaguo-msingi: hakuna kinachotumwa hadi uidhinishe mtoa huduma. Ufunguo hulindwa na mfumo."),
    ("d_hub_name", "Jina (hiari)"),
    ("d_hub_url", "URL ya msingi (https://…)"),
    ("d_hub_model", "Kitambulisho cha modeli"),
    ("d_hub_key", "Ufunguo wa API"),
    ("d_hub_add", "Ongeza mtoa huduma"),
    ("d_hub_allow", "Ruhusu kutuma kwa mtoa huduma huyu"),
    ("d_hub_remove", "Ondoa"),
    ("d_hub_saved", "Imehifadhiwa."),
];

const HUB_EL: Table = &[
    ("d_hub_title", "Μοντέλα cloud (API Hub)"),
    ("d_hub_note", "Χρησιμοποίησε μεγάλα μοντέλα με το δικό σου κλειδί API. Απενεργοποιημένο από προεπιλογή: τίποτα δεν αποστέλλεται μέχρι να επιτρέψεις έναν πάροχο. Το κλειδί προστατεύεται από το σύστημα."),
    ("d_hub_name", "Όνομα (προαιρετικό)"),
    ("d_hub_url", "Βασικό URL (https://…)"),
    ("d_hub_model", "ID μοντέλου"),
    ("d_hub_key", "Κλειδί API"),
    ("d_hub_add", "Προσθήκη παρόχου"),
    ("d_hub_allow", "Να επιτρέπεται αποστολή σε αυτόν τον πάροχο"),
    ("d_hub_remove", "Αφαίρεση"),
    ("d_hub_saved", "Αποθηκεύτηκε."),
];

const HUB_AR: Table = &[
    ("d_hub_title", "نماذج السحابة (API Hub)"),
    ("d_hub_note", "استخدم نماذج كبيرة بمفتاح API الخاص بك. مغلق افتراضيًا: لا يُرسل شيء حتى تسمح بمزوّد. يحمي النظام المفتاح."),
    ("d_hub_name", "الاسم (اختياري)"),
    ("d_hub_url", "العنوان الأساسي (https://…)"),
    ("d_hub_model", "معرّف النموذج"),
    ("d_hub_key", "مفتاح API"),
    ("d_hub_add", "إضافة مزوّد"),
    ("d_hub_allow", "السماح بالإرسال إلى هذا المزوّد"),
    ("d_hub_remove", "إزالة"),
    ("d_hub_saved", "تم الحفظ."),
];

const HUB_EN: Table = &[
    ("d_hub_title", "Cloud models (API Hub)"),
    ("d_hub_note", "Use large models with your own API key. Off by default: nothing is sent until you allow a provider. The key is protected by the system."),
    ("d_hub_name", "Name (optional)"),
    ("d_hub_url", "Base URL (https://…)"),
    ("d_hub_model", "Model id"),
    ("d_hub_key", "API key"),
    ("d_hub_add", "Add provider"),
    ("d_hub_allow", "Allow sending to this provider"),
    ("d_hub_remove", "Remove"),
    ("d_hub_saved", "Saved."),
];

const STORE_EN: Table = &[
    ("d_store_soon", "coming soon"),
    ("d_store_title", "Store"),
    ("d_store_note", "Add-ons from the ARA catalog. A licence code is issued for this device after a purchase made outside the app; nothing here charges you."),
    ("d_store_refresh", "Refresh catalog"),
    ("d_store_activate", "Activate"),
    ("d_store_code", "Licence code"),
    ("d_store_addon", "Add-on"),
    ("d_store_owned", "Owned"),
    ("d_store_empty", "No catalog yet. Refresh to load it."),
    ("d_store_activated", "Licence activated."),
];

const STORE_AR: Table = &[
    ("d_store_soon", "قريبًا"),
    ("d_store_title", "المتجر"),
    ("d_store_note", "إضافات من كتالوج ARA. يُصدر رمز الترخيص لهذا الجهاز بعد الشراء خارج التطبيق؛ لا شيء هنا يحاسبك."),
    ("d_store_refresh", "تحديث الكتالوج"),
    ("d_store_activate", "تفعيل"),
    ("d_store_code", "رمز الترخيص"),
    ("d_store_addon", "الإضافة"),
    ("d_store_owned", "مملوك"),
    ("d_store_empty", "لا يوجد كتالوج بعد. حدّث لتحميله."),
    ("d_store_activated", "تم تفعيل الترخيص."),
];

const STORE_DE: Table = &[
    ("d_store_soon", "demnächst"),
    ("d_store_title", "Store"),
    ("d_store_note", "Erweiterungen aus dem ARA-Katalog. Ein Lizenzcode wird nach einem Kauf außerhalb der App für dieses Gerät ausgestellt; hier wird nichts berechnet."),
    ("d_store_refresh", "Katalog aktualisieren"),
    ("d_store_activate", "Aktivieren"),
    ("d_store_code", "Lizenzcode"),
    ("d_store_addon", "Erweiterung"),
    ("d_store_owned", "Eigentum"),
    ("d_store_empty", "Noch kein Katalog. Zum Laden aktualisieren."),
    ("d_store_activated", "Lizenz aktiviert."),
];

const STORE_FR: Table = &[
    ("d_store_soon", "bientôt"),
    ("d_store_title", "Boutique"),
    ("d_store_note", "Extensions du catalogue ARA. Un code de licence est émis pour cet appareil après un achat effectué hors de l'application ; rien ici ne vous facture."),
    ("d_store_refresh", "Actualiser le catalogue"),
    ("d_store_activate", "Activer"),
    ("d_store_code", "Code de licence"),
    ("d_store_addon", "Extension"),
    ("d_store_owned", "Possédé"),
    ("d_store_empty", "Pas encore de catalogue. Actualisez pour le charger."),
    ("d_store_activated", "Licence activée."),
];

const STORE_IT: Table = &[
    ("d_store_soon", "in arrivo"),
    ("d_store_title", "Negozio"),
    ("d_store_note", "Componenti aggiuntivi dal catalogo ARA. Un codice di licenza viene emesso per questo dispositivo dopo un acquisto fatto fuori dall'app; qui non ti viene addebitato nulla."),
    ("d_store_refresh", "Aggiorna catalogo"),
    ("d_store_activate", "Attiva"),
    ("d_store_code", "Codice di licenza"),
    ("d_store_addon", "Componente"),
    ("d_store_owned", "Posseduto"),
    ("d_store_empty", "Nessun catalogo. Aggiorna per caricarlo."),
    ("d_store_activated", "Licenza attivata."),
];

const STORE_NL: Table = &[
    ("d_store_soon", "binnenkort"),
    ("d_store_title", "Winkel"),
    ("d_store_note", "Uitbreidingen uit de ARA-catalogus. Een licentiesleutel wordt voor dit apparaat uitgegeven na een aankoop buiten de app; hier wordt niets in rekening gebracht."),
    ("d_store_refresh", "Catalogus vernieuwen"),
    ("d_store_activate", "Activeren"),
    ("d_store_code", "Licentiesleutel"),
    ("d_store_addon", "Uitbreiding"),
    ("d_store_owned", "In bezit"),
    ("d_store_empty", "Nog geen catalogus. Vernieuw om te laden."),
    ("d_store_activated", "Licentie geactiveerd."),
];

const STORE_ES: Table = &[
    ("d_store_soon", "próximamente"),
    ("d_store_title", "Tienda"),
    ("d_store_note", "Complementos del catálogo de ARA. El código de licencia se emite para este dispositivo tras una compra fuera de la app; aquí no se te cobra nada."),
    ("d_store_refresh", "Actualizar catálogo"),
    ("d_store_activate", "Activar"),
    ("d_store_code", "Código de licencia"),
    ("d_store_addon", "Complemento"),
    ("d_store_owned", "En propiedad"),
    ("d_store_empty", "Aún no hay catálogo. Actualiza para cargarlo."),
    ("d_store_activated", "Licencia activada."),
];

const STORE_TR: Table = &[
    ("d_store_soon", "yakında"),
    ("d_store_title", "Mağaza"),
    ("d_store_note", "ARA kataloğundaki eklentiler. Lisans kodu, uygulama dışında yapılan bir satın alma sonrası bu cihaz için verilir; burada sizden ücret alınmaz."),
    ("d_store_refresh", "Kataloğu yenile"),
    ("d_store_activate", "Etkinleştir"),
    ("d_store_code", "Lisans kodu"),
    ("d_store_addon", "Eklenti"),
    ("d_store_owned", "Sahip olunan"),
    ("d_store_empty", "Henüz katalog yok. Yüklemek için yenile."),
    ("d_store_activated", "Lisans etkinleştirildi."),
];

const STORE_RU: Table = &[
    ("d_store_soon", "скоро"),
    ("d_store_title", "Магазин"),
    ("d_store_note", "Дополнения из каталога ARA. Код лицензии выдаётся для этого устройства после покупки вне приложения; здесь с вас ничего не списывают."),
    ("d_store_refresh", "Обновить каталог"),
    ("d_store_activate", "Активировать"),
    ("d_store_code", "Код лицензии"),
    ("d_store_addon", "Дополнение"),
    ("d_store_owned", "Куплено"),
    ("d_store_empty", "Каталога пока нет. Обновите, чтобы загрузить."),
    ("d_store_activated", "Лицензия активирована."),
];

const STORE_PT: Table = &[
    ("d_store_soon", "em breve"),
    ("d_store_title", "Loja"),
    ("d_store_note", "Extras do catálogo ARA. O código de licença é emitido para este dispositivo após uma compra feita fora da aplicação; aqui nada lhe é cobrado."),
    ("d_store_refresh", "Atualizar catálogo"),
    ("d_store_activate", "Ativar"),
    ("d_store_code", "Código de licença"),
    ("d_store_addon", "Extra"),
    ("d_store_owned", "Possuído"),
    ("d_store_empty", "Ainda sem catálogo. Atualize para carregar."),
    ("d_store_activated", "Licença ativada."),
];

const STORE_PL: Table = &[
    ("d_store_soon", "wkrótce"),
    ("d_store_title", "Sklep"),
    ("d_store_note", "Dodatki z katalogu ARA. Kod licencji jest wydawany dla tego urządzenia po zakupie poza aplikacją; tutaj nic nie jest pobierane."),
    ("d_store_refresh", "Odśwież katalog"),
    ("d_store_activate", "Aktywuj"),
    ("d_store_code", "Kod licencji"),
    ("d_store_addon", "Dodatek"),
    ("d_store_owned", "Posiadane"),
    ("d_store_empty", "Brak katalogu. Odśwież, aby go wczytać."),
    ("d_store_activated", "Licencja aktywowana."),
];

const STORE_UK: Table = &[
    ("d_store_soon", "незабаром"),
    ("d_store_title", "Магазин"),
    ("d_store_note", "Додатки з каталогу ARA. Код ліцензії видається для цього пристрою після покупки поза застосунком; тут з вас нічого не списують."),
    ("d_store_refresh", "Оновити каталог"),
    ("d_store_activate", "Активувати"),
    ("d_store_code", "Код ліцензії"),
    ("d_store_addon", "Додаток"),
    ("d_store_owned", "Придбано"),
    ("d_store_empty", "Каталогу ще немає. Оновіть, щоб завантажити."),
    ("d_store_activated", "Ліцензію активовано."),
];

const STORE_FA: Table = &[
    ("d_store_soon", "به‌زودی"),
    ("d_store_title", "فروشگاه"),
    ("d_store_note", "افزونه‌ها از کاتالوگ ARA. کد مجوز پس از خرید بیرون از برنامه برای این دستگاه صادر می‌شود؛ اینجا چیزی از شما گرفته نمی‌شود."),
    ("d_store_refresh", "به‌روزرسانی کاتالوگ"),
    ("d_store_activate", "فعال‌سازی"),
    ("d_store_code", "کد مجوز"),
    ("d_store_addon", "افزونه"),
    ("d_store_owned", "خریداری‌شده"),
    ("d_store_empty", "هنوز کاتالوگی نیست. برای بارگذاری به‌روزرسانی کنید."),
    ("d_store_activated", "مجوز فعال شد."),
];

const STORE_UR: Table = &[
    ("d_store_soon", "جلد آ رہا ہے"),
    ("d_store_title", "اسٹور"),
    ("d_store_note", "ARA کیٹلاگ سے ایڈ آنز۔ لائسنس کوڈ ایپ کے باہر خریداری کے بعد اس ڈیوائس کے لیے جاری ہوتا ہے؛ یہاں آپ سے کوئی رقم نہیں لی جاتی۔"),
    ("d_store_refresh", "کیٹلاگ تازہ کریں"),
    ("d_store_activate", "فعال کریں"),
    ("d_store_code", "لائسنس کوڈ"),
    ("d_store_addon", "ایڈ آن"),
    ("d_store_owned", "خریدا ہوا"),
    ("d_store_empty", "ابھی کوئی کیٹلاگ نہیں۔ لوڈ کرنے کے لیے تازہ کریں۔"),
    ("d_store_activated", "لائسنس فعال ہو گیا۔"),
];

const STORE_ID: Table = &[
    ("d_store_soon", "segera hadir"),
    ("d_store_title", "Toko"),
    ("d_store_note", "Add-on dari katalog ARA. Kode lisensi diterbitkan untuk perangkat ini setelah pembelian di luar aplikasi; di sini tidak ada tagihan."),
    ("d_store_refresh", "Segarkan katalog"),
    ("d_store_activate", "Aktifkan"),
    ("d_store_code", "Kode lisensi"),
    ("d_store_addon", "Add-on"),
    ("d_store_owned", "Dimiliki"),
    ("d_store_empty", "Belum ada katalog. Segarkan untuk memuat."),
    ("d_store_activated", "Lisensi diaktifkan."),
];

const STORE_MS: Table = &[
    ("d_store_soon", "akan datang"),
    ("d_store_title", "Kedai"),
    ("d_store_note", "Tambahan daripada katalog ARA. Kod lesen dikeluarkan untuk peranti ini selepas pembelian di luar aplikasi; tiada caj di sini."),
    ("d_store_refresh", "Segarkan katalog"),
    ("d_store_activate", "Aktifkan"),
    ("d_store_code", "Kod lesen"),
    ("d_store_addon", "Tambahan"),
    ("d_store_owned", "Dimiliki"),
    ("d_store_empty", "Belum ada katalog. Segarkan untuk memuatkan."),
    ("d_store_activated", "Lesen diaktifkan."),
];

const STORE_VI: Table = &[
    ("d_store_soon", "sắp ra mắt"),
    ("d_store_title", "Cửa hàng"),
    ("d_store_note", "Tiện ích từ danh mục ARA. Mã giấy phép được cấp cho thiết bị này sau khi mua ngoài ứng dụng; ở đây không thu phí."),
    ("d_store_refresh", "Làm mới danh mục"),
    ("d_store_activate", "Kích hoạt"),
    ("d_store_code", "Mã giấy phép"),
    ("d_store_addon", "Tiện ích"),
    ("d_store_owned", "Đã sở hữu"),
    ("d_store_empty", "Chưa có danh mục. Làm mới để tải."),
    ("d_store_activated", "Đã kích hoạt giấy phép."),
];

const STORE_HI: Table = &[
    ("d_store_soon", "जल्द आ रहा है"),
    ("d_store_title", "स्टोर"),
    ("d_store_note", "ARA कैटलॉग के ऐड-ऑन। खरीदारी ऐप के बाहर होने के बाद इस डिवाइस के लिए लाइसेंस कोड जारी होता है; यहाँ कोई शुल्क नहीं लिया जाता।"),
    ("d_store_refresh", "कैटलॉग ताज़ा करें"),
    ("d_store_activate", "सक्रिय करें"),
    ("d_store_code", "लाइसेंस कोड"),
    ("d_store_addon", "ऐड-ऑन"),
    ("d_store_owned", "स्वामित्व"),
    ("d_store_empty", "अभी कोई कैटलॉग नहीं। लोड करने के लिए ताज़ा करें।"),
    ("d_store_activated", "लाइसेंस सक्रिय हो गया।"),
];

const STORE_BN: Table = &[
    ("d_store_soon", "শীঘ্রই আসছে"),
    ("d_store_title", "স্টোর"),
    ("d_store_note", "ARA ক্যাটালগের অ্যাড-অন। অ্যাপের বাইরে কেনার পর এই ডিভাইসের জন্য লাইসেন্স কোড দেওয়া হয়; এখানে কোনো চার্জ নেই।"),
    ("d_store_refresh", "ক্যাটালগ রিফ্রেশ"),
    ("d_store_activate", "সক্রিয় করুন"),
    ("d_store_code", "লাইসেন্স কোড"),
    ("d_store_addon", "অ্যাড-অন"),
    ("d_store_owned", "মালিকানাধীন"),
    ("d_store_empty", "এখনো কোনো ক্যাটালগ নেই। লোড করতে রিফ্রেশ করুন।"),
    ("d_store_activated", "লাইসেন্স সক্রিয় হয়েছে।"),
];

const STORE_ZH: Table = &[
    ("d_store_soon", "即将推出"),
    ("d_store_title", "商店"),
    ("d_store_note", "ARA 目录中的附加组件。在应用外购买后，会为本设备签发许可证代码；这里不向你收取任何费用。"),
    ("d_store_refresh", "刷新目录"),
    ("d_store_activate", "激活"),
    ("d_store_code", "许可证代码"),
    ("d_store_addon", "附加组件"),
    ("d_store_owned", "已拥有"),
    ("d_store_empty", "还没有目录。刷新以加载。"),
    ("d_store_activated", "许可证已激活。"),
];

const STORE_JA: Table = &[
    ("d_store_soon", "近日公開"),
    ("d_store_title", "ストア"),
    ("d_store_note", "ARA カタログのアドオンです。アプリ外での購入後に、この端末用のライセンスコードが発行されます。ここでは料金はかかりません。"),
    ("d_store_refresh", "カタログを更新"),
    ("d_store_activate", "有効化"),
    ("d_store_code", "ライセンスコード"),
    ("d_store_addon", "アドオン"),
    ("d_store_owned", "所有済み"),
    ("d_store_empty", "カタログがありません。更新して読み込みます。"),
    ("d_store_activated", "ライセンスを有効化しました。"),
];

const STORE_KO: Table = &[
    ("d_store_soon", "곧 출시"),
    ("d_store_title", "스토어"),
    ("d_store_note", "ARA 카탈로그의 추가 기능입니다. 앱 밖에서 구매한 뒤 이 기기용 라이선스 코드가 발급됩니다. 여기서는 요금이 청구되지 않습니다."),
    ("d_store_refresh", "카탈로그 새로 고침"),
    ("d_store_activate", "활성화"),
    ("d_store_code", "라이선스 코드"),
    ("d_store_addon", "추가 기능"),
    ("d_store_owned", "보유함"),
    ("d_store_empty", "아직 카탈로그가 없습니다. 새로 고침하여 불러오세요."),
    ("d_store_activated", "라이선스가 활성화되었습니다."),
];

const STORE_SW: Table = &[
    ("d_store_soon", "hivi karibuni"),
    ("d_store_title", "Duka"),
    ("d_store_note", "Viongezi kutoka katalogi ya ARA. Msimbo wa leseni hutolewa kwa kifaa hiki baada ya ununuzi nje ya programu; hapa hakuna malipo."),
    ("d_store_refresh", "Onyesha katalogi upya"),
    ("d_store_activate", "Washa"),
    ("d_store_code", "Msimbo wa leseni"),
    ("d_store_addon", "Kiongezi"),
    ("d_store_owned", "Inamilikiwa"),
    ("d_store_empty", "Hakuna katalogi bado. Onyesha upya kuipakia."),
    ("d_store_activated", "Leseni imewashwa."),
];

const STORE_EL: Table = &[
    ("d_store_soon", "έρχεται σύντομα"),
    ("d_store_title", "Κατάστημα"),
    ("d_store_note", "Πρόσθετα από τον κατάλογο ARA. Ο κωδικός άδειας εκδίδεται για αυτή τη συσκευή μετά από αγορά εκτός εφαρμογής· εδώ δεν χρεώνεσαι."),
    ("d_store_refresh", "Ανανέωση καταλόγου"),
    ("d_store_activate", "Ενεργοποίηση"),
    ("d_store_code", "Κωδικός άδειας"),
    ("d_store_addon", "Πρόσθετο"),
    ("d_store_owned", "Κατοχή"),
    ("d_store_empty", "Δεν υπάρχει κατάλογος. Ανανέωσε για φόρτωση."),
    ("d_store_activated", "Η άδεια ενεργοποιήθηκε."),
];

const ACC_AR: Table = &[
    ("d_acc_title", "الحسابات المرتبطة"),
    ("d_acc_note", "اربط GitHub أو Telegram ليتمكن آرا من العمل عليهما بالنيابة عنك. يُفحص الرمز مرة واحدة مع الخدمة عبر https ثم يبقى محميًا بواسطة النظام؛ لا يُخزَّن في ملفات التطبيق سوى اسم الحساب ومعرّف المحادثة."),
    ("d_acc_github_token", "رمز GitHub"),
    ("d_acc_telegram_token", "رمز بوت Telegram"),
    ("d_acc_chat_id", "معرّف محادثة Telegram (اختياري)"),
    ("d_acc_connect", "ربط"),
    ("d_acc_disconnect", "إلغاء الربط"),
    ("d_acc_allow", "السماح والربط"),
    ("d_acc_cancel", "إلغاء"),
    ("d_acc_consent", "الربط يرسل هذا الرمز إلى %1$s مرة واحدة عبر https لتتأكد الخدمة منه. لا يُرسل شيء آخر. أتسمح؟"),
    ("d_acc_connected_as", "مرتبط باسم %1$s"),
    ("d_acc_cancelled", "أُلغيت العملية. لم يُرسل شيء."),
    ("d_acc_disconnected", "تم إلغاء الربط."),
];

const ACC_BN: Table = &[
    ("d_acc_title", "সংযুক্ত অ্যাকাউন্ট"),
    ("d_acc_note", "GitHub বা Telegram সংযুক্ত করুন যাতে ARA সেখানে আপনার হয়ে কাজ করতে পারে। টোকেন একবার https-এ সেবার সঙ্গে যাচাই করা হয়, তারপর সিস্টেম সেটি সুরক্ষিত রাখে; অ্যাপের ফাইলে শুধু অ্যাকাউন্টের নাম ও চ্যাট আইডি থাকে।"),
    ("d_acc_github_token", "GitHub টোকেন"),
    ("d_acc_telegram_token", "Telegram বট টোকেন"),
    ("d_acc_chat_id", "Telegram চ্যাট আইডি (ঐচ্ছিক)"),
    ("d_acc_connect", "সংযুক্ত করুন"),
    ("d_acc_disconnect", "বিচ্ছিন্ন করুন"),
    ("d_acc_allow", "অনুমতি দিন ও সংযুক্ত করুন"),
    ("d_acc_cancel", "বাতিল"),
    ("d_acc_consent", "সংযুক্ত করলে এই টোকেন একবার https-এ %1$s-এ পাঠানো হয় যাতে সেবা এটি নিশ্চিত করে। অন্য কিছু পাঠানো হয় না। অনুমতি দেবেন?"),
    ("d_acc_connected_as", "%1$s হিসেবে সংযুক্ত"),
    ("d_acc_cancelled", "বাতিল হয়েছে। কিছু পাঠানো হয়নি।"),
    ("d_acc_disconnected", "বিচ্ছিন্ন হয়েছে।"),
];

const ACC_DE: Table = &[
    ("d_acc_title", "Verbundene Konten"),
    ("d_acc_note", "Verbinde GitHub oder Telegram, damit ARA dort für dich handeln kann. Das Token wird einmal über https beim Dienst geprüft und danach vom System geschützt; in den Dateien der App stehen nur Kontoname und Chat-ID."),
    ("d_acc_github_token", "GitHub-Token"),
    ("d_acc_telegram_token", "Telegram-Bot-Token"),
    ("d_acc_chat_id", "Telegram-Chat-ID (optional)"),
    ("d_acc_connect", "Verbinden"),
    ("d_acc_disconnect", "Trennen"),
    ("d_acc_allow", "Erlauben und verbinden"),
    ("d_acc_cancel", "Abbrechen"),
    ("d_acc_consent", "Beim Verbinden wird dieses Token einmal über https an %1$s gesendet, damit der Dienst es bestätigt. Mehr wird nicht gesendet. Erlauben?"),
    ("d_acc_connected_as", "Verbunden als %1$s"),
    ("d_acc_cancelled", "Abgebrochen. Es wurde nichts gesendet."),
    ("d_acc_disconnected", "Verbindung getrennt."),
];

const ACC_EL: Table = &[
    ("d_acc_title", "Συνδεδεμένοι λογαριασμοί"),
    ("d_acc_note", "Σύνδεσε GitHub ή Telegram ώστε το ARA να ενεργεί εκεί για σένα. Το token ελέγχεται μία φορά με την υπηρεσία μέσω https και μετά προστατεύεται από το σύστημα· στα αρχεία της εφαρμογής μένουν μόνο το όνομα λογαριασμού και το id συνομιλίας."),
    ("d_acc_github_token", "Token GitHub"),
    ("d_acc_telegram_token", "Token bot Telegram"),
    ("d_acc_chat_id", "Id συνομιλίας Telegram (προαιρετικό)"),
    ("d_acc_connect", "Σύνδεση"),
    ("d_acc_disconnect", "Αποσύνδεση"),
    ("d_acc_allow", "Να επιτραπεί και σύνδεση"),
    ("d_acc_cancel", "Άκυρο"),
    ("d_acc_consent", "Η σύνδεση στέλνει αυτό το token μία φορά στο %1$s μέσω https για να το επιβεβαιώσει η υπηρεσία. Τίποτε άλλο δεν στέλνεται. Να επιτραπεί;"),
    ("d_acc_connected_as", "Συνδεδεμένο ως %1$s"),
    ("d_acc_cancelled", "Ακυρώθηκε. Δεν στάλθηκε τίποτα."),
    ("d_acc_disconnected", "Αποσυνδέθηκε."),
];

const ACC_EN: Table = &[
    ("d_acc_title", "Connected accounts"),
    ("d_acc_note", "Link GitHub or Telegram so ARA can act for you there. The token is checked once with the service over https, then kept protected by the system; only the account name and chat id are stored in the app's files."),
    ("d_acc_github_token", "GitHub token"),
    ("d_acc_telegram_token", "Telegram bot token"),
    ("d_acc_chat_id", "Telegram chat id (optional)"),
    ("d_acc_connect", "Connect"),
    ("d_acc_disconnect", "Disconnect"),
    ("d_acc_allow", "Allow and connect"),
    ("d_acc_cancel", "Cancel"),
    ("d_acc_consent", "Connecting sends this token to %1$s once, over https, so the service can confirm it. Nothing else is sent. Allow?"),
    ("d_acc_connected_as", "Connected as %1$s"),
    ("d_acc_cancelled", "Cancelled. Nothing was sent."),
    ("d_acc_disconnected", "Disconnected."),
];

const ACC_ES: Table = &[
    ("d_acc_title", "Cuentas conectadas"),
    ("d_acc_note", "Conecta GitHub o Telegram para que ARA pueda actuar por ti. El token se comprueba una vez con el servicio por https y luego el sistema lo protege; en los archivos de la app solo quedan el nombre de la cuenta y el id de chat."),
    ("d_acc_github_token", "Token de GitHub"),
    ("d_acc_telegram_token", "Token de bot de Telegram"),
    ("d_acc_chat_id", "Id de chat de Telegram (opcional)"),
    ("d_acc_connect", "Conectar"),
    ("d_acc_disconnect", "Desconectar"),
    ("d_acc_allow", "Permitir y conectar"),
    ("d_acc_cancel", "Cancelar"),
    ("d_acc_consent", "Al conectar se envía este token una vez a %1$s por https para que el servicio lo confirme. No se envía nada más. ¿Permitir?"),
    ("d_acc_connected_as", "Conectado como %1$s"),
    ("d_acc_cancelled", "Cancelado. No se envió nada."),
    ("d_acc_disconnected", "Desconectado."),
];

const ACC_FA: Table = &[
    ("d_acc_title", "حساب‌های متصل"),
    ("d_acc_note", "GitHub یا Telegram را وصل کنید تا آرا بتواند از طرف شما در آن‌ها کار کند. توکن یک بار از طریق https با سرویس بررسی و سپس توسط سیستم محافظت می‌شود؛ در فایل‌های برنامه فقط نام حساب و شناسه گفتگو ذخیره می‌شود."),
    ("d_acc_github_token", "توکن GitHub"),
    ("d_acc_telegram_token", "توکن ربات Telegram"),
    ("d_acc_chat_id", "شناسه گفتگوی Telegram (اختیاری)"),
    ("d_acc_connect", "اتصال"),
    ("d_acc_disconnect", "قطع اتصال"),
    ("d_acc_allow", "اجازه و اتصال"),
    ("d_acc_cancel", "لغو"),
    ("d_acc_consent", "اتصال این توکن را یک بار از طریق https به %1$s می‌فرستد تا سرویس آن را تأیید کند. چیز دیگری فرستاده نمی‌شود. اجازه می‌دهید؟"),
    ("d_acc_connected_as", "متصل به‌عنوان %1$s"),
    ("d_acc_cancelled", "لغو شد. چیزی فرستاده نشد."),
    ("d_acc_disconnected", "اتصال قطع شد."),
];

const ACC_FR: Table = &[
    ("d_acc_title", "Comptes connectés"),
    ("d_acc_note", "Associez GitHub ou Telegram pour qu'ARA puisse agir à votre place. Le jeton est vérifié une fois auprès du service via https, puis protégé par le système ; seuls le nom du compte et l'identifiant de discussion sont enregistrés dans les fichiers de l'application."),
    ("d_acc_github_token", "Jeton GitHub"),
    ("d_acc_telegram_token", "Jeton de bot Telegram"),
    ("d_acc_chat_id", "ID de discussion Telegram (facultatif)"),
    ("d_acc_connect", "Connecter"),
    ("d_acc_disconnect", "Déconnecter"),
    ("d_acc_allow", "Autoriser et connecter"),
    ("d_acc_cancel", "Annuler"),
    ("d_acc_consent", "La connexion envoie ce jeton une fois à %1$s via https pour que le service le confirme. Rien d'autre n'est envoyé. Autoriser ?"),
    ("d_acc_connected_as", "Connecté en tant que %1$s"),
    ("d_acc_cancelled", "Annulé. Rien n'a été envoyé."),
    ("d_acc_disconnected", "Déconnecté."),
];

const ACC_HI: Table = &[
    ("d_acc_title", "जुड़े खाते"),
    ("d_acc_note", "GitHub या Telegram जोड़ें ताकि ARA आपकी ओर से वहाँ काम कर सके। टोकन एक बार https से सेवा के पास जाँचा जाता है, फिर सिस्टम उसकी सुरक्षा करता है; ऐप की फ़ाइलों में सिर्फ़ खाते का नाम और चैट आईडी रहती है।"),
    ("d_acc_github_token", "GitHub टोकन"),
    ("d_acc_telegram_token", "Telegram बॉट टोकन"),
    ("d_acc_chat_id", "Telegram चैट आईडी (वैकल्पिक)"),
    ("d_acc_connect", "जोड़ें"),
    ("d_acc_disconnect", "हटाएँ"),
    ("d_acc_allow", "अनुमति दें और जोड़ें"),
    ("d_acc_cancel", "रद्द करें"),
    ("d_acc_consent", "जोड़ने पर यह टोकन एक बार https से %1$s को भेजा जाता है ताकि सेवा इसे जाँच सके। और कुछ नहीं भेजा जाता। अनुमति दें?"),
    ("d_acc_connected_as", "%1$s के रूप में जुड़ा"),
    ("d_acc_cancelled", "रद्द किया। कुछ नहीं भेजा गया।"),
    ("d_acc_disconnected", "हटा दिया गया।"),
];

const ACC_ID: Table = &[
    ("d_acc_title", "Akun terhubung"),
    ("d_acc_note", "Hubungkan GitHub atau Telegram agar ARA bisa bertindak untuk Anda di sana. Token diperiksa sekali ke layanan lewat https, lalu dilindungi sistem; di berkas aplikasi hanya tersimpan nama akun dan id chat."),
    ("d_acc_github_token", "Token GitHub"),
    ("d_acc_telegram_token", "Token bot Telegram"),
    ("d_acc_chat_id", "Id chat Telegram (opsional)"),
    ("d_acc_connect", "Hubungkan"),
    ("d_acc_disconnect", "Putuskan"),
    ("d_acc_allow", "Izinkan dan hubungkan"),
    ("d_acc_cancel", "Batal"),
    ("d_acc_consent", "Menghubungkan mengirim token ini sekali ke %1$s lewat https agar layanan memastikannya. Tidak ada yang lain dikirim. Izinkan?"),
    ("d_acc_connected_as", "Terhubung sebagai %1$s"),
    ("d_acc_cancelled", "Dibatalkan. Tidak ada yang dikirim."),
    ("d_acc_disconnected", "Terputus."),
];

const ACC_IT: Table = &[
    ("d_acc_title", "Account collegati"),
    ("d_acc_note", "Collega GitHub o Telegram così ARA può agire per te. Il token viene verificato una volta con il servizio via https, poi è protetto dal sistema; nei file dell'app restano solo il nome dell'account e l'id della chat."),
    ("d_acc_github_token", "Token GitHub"),
    ("d_acc_telegram_token", "Token del bot Telegram"),
    ("d_acc_chat_id", "ID chat Telegram (facoltativo)"),
    ("d_acc_connect", "Collega"),
    ("d_acc_disconnect", "Scollega"),
    ("d_acc_allow", "Consenti e collega"),
    ("d_acc_cancel", "Annulla"),
    ("d_acc_consent", "Il collegamento invia questo token una volta a %1$s via https perché il servizio lo confermi. Non viene inviato altro. Consentire?"),
    ("d_acc_connected_as", "Collegato come %1$s"),
    ("d_acc_cancelled", "Annullato. Non è stato inviato nulla."),
    ("d_acc_disconnected", "Scollegato."),
];

const ACC_JA: Table = &[
    ("d_acc_title", "接続済みアカウント"),
    ("d_acc_note", "GitHub または Telegram を接続すると、ARA がそこで代わりに動けます。トークンは https でサービスに一度確認され、その後はシステムが保護します。アプリのファイルにはアカウント名とチャット ID だけが残ります。"),
    ("d_acc_github_token", "GitHub トークン"),
    ("d_acc_telegram_token", "Telegram ボットトークン"),
    ("d_acc_chat_id", "Telegram チャット ID（任意）"),
    ("d_acc_connect", "接続"),
    ("d_acc_disconnect", "切断"),
    ("d_acc_allow", "許可して接続"),
    ("d_acc_cancel", "キャンセル"),
    ("d_acc_consent", "接続すると、このトークンを https で %1$s に一度送り、サービスに確認させます。それ以外は送信しません。許可しますか？"),
    ("d_acc_connected_as", "%1$s として接続済み"),
    ("d_acc_cancelled", "キャンセルしました。何も送信していません。"),
    ("d_acc_disconnected", "切断しました。"),
];

const ACC_KO: Table = &[
    ("d_acc_title", "연결된 계정"),
    ("d_acc_note", "GitHub 또는 Telegram을 연결하면 ARA가 그곳에서 대신 작업할 수 있습니다. 토큰은 https로 서비스에 한 번 확인된 뒤 시스템이 보호합니다. 앱 파일에는 계정 이름과 채팅 ID만 남습니다."),
    ("d_acc_github_token", "GitHub 토큰"),
    ("d_acc_telegram_token", "Telegram 봇 토큰"),
    ("d_acc_chat_id", "Telegram 채팅 ID(선택)"),
    ("d_acc_connect", "연결"),
    ("d_acc_disconnect", "연결 해제"),
    ("d_acc_allow", "허용하고 연결"),
    ("d_acc_cancel", "취소"),
    ("d_acc_consent", "연결하면 이 토큰을 https로 %1$s에 한 번 보내 서비스가 확인합니다. 다른 것은 보내지 않습니다. 허용할까요?"),
    ("d_acc_connected_as", "%1$s(으)로 연결됨"),
    ("d_acc_cancelled", "취소했습니다. 아무것도 보내지 않았습니다."),
    ("d_acc_disconnected", "연결을 해제했습니다."),
];

const ACC_MS: Table = &[
    ("d_acc_title", "Akaun disambungkan"),
    ("d_acc_note", "Sambungkan GitHub atau Telegram supaya ARA boleh bertindak bagi pihak anda. Token disemak sekali dengan perkhidmatan melalui https, kemudian dilindungi oleh sistem; dalam fail aplikasi hanya nama akaun dan id sembang disimpan."),
    ("d_acc_github_token", "Token GitHub"),
    ("d_acc_telegram_token", "Token bot Telegram"),
    ("d_acc_chat_id", "Id sembang Telegram (pilihan)"),
    ("d_acc_connect", "Sambung"),
    ("d_acc_disconnect", "Putuskan"),
    ("d_acc_allow", "Benarkan dan sambung"),
    ("d_acc_cancel", "Batal"),
    ("d_acc_consent", "Menyambung menghantar token ini sekali ke %1$s melalui https supaya perkhidmatan mengesahkannya. Tiada apa-apa lagi dihantar. Benarkan?"),
    ("d_acc_connected_as", "Disambungkan sebagai %1$s"),
    ("d_acc_cancelled", "Dibatalkan. Tiada apa-apa dihantar."),
    ("d_acc_disconnected", "Diputuskan."),
];

const ACC_NL: Table = &[
    ("d_acc_title", "Gekoppelde accounts"),
    ("d_acc_note", "Koppel GitHub of Telegram zodat ARA daar voor je kan handelen. Het token wordt één keer via https bij de dienst gecontroleerd en daarna door het systeem beschermd; in de bestanden van de app staan alleen de accountnaam en het chat-id."),
    ("d_acc_github_token", "GitHub-token"),
    ("d_acc_telegram_token", "Telegram-bottoken"),
    ("d_acc_chat_id", "Telegram-chat-id (optioneel)"),
    ("d_acc_connect", "Koppelen"),
    ("d_acc_disconnect", "Ontkoppelen"),
    ("d_acc_allow", "Toestaan en koppelen"),
    ("d_acc_cancel", "Annuleren"),
    ("d_acc_consent", "Koppelen stuurt dit token één keer via https naar %1$s zodat de dienst het bevestigt. Er wordt niets anders verstuurd. Toestaan?"),
    ("d_acc_connected_as", "Gekoppeld als %1$s"),
    ("d_acc_cancelled", "Geannuleerd. Er is niets verstuurd."),
    ("d_acc_disconnected", "Ontkoppeld."),
];

const ACC_PL: Table = &[
    ("d_acc_title", "Połączone konta"),
    ("d_acc_note", "Połącz GitHub lub Telegram, aby ARA mógł tam działać za Ciebie. Token jest raz sprawdzany w usłudze przez https, a potem chroniony przez system; w plikach aplikacji zostają tylko nazwa konta i id czatu."),
    ("d_acc_github_token", "Token GitHub"),
    ("d_acc_telegram_token", "Token bota Telegram"),
    ("d_acc_chat_id", "Id czatu Telegram (opcjonalnie)"),
    ("d_acc_connect", "Połącz"),
    ("d_acc_disconnect", "Odłącz"),
    ("d_acc_allow", "Zezwól i połącz"),
    ("d_acc_cancel", "Anuluj"),
    ("d_acc_consent", "Połączenie wysyła ten token raz do %1$s przez https, aby usługa go potwierdziła. Nic więcej nie jest wysyłane. Zezwolić?"),
    ("d_acc_connected_as", "Połączono jako %1$s"),
    ("d_acc_cancelled", "Anulowano. Nic nie wysłano."),
    ("d_acc_disconnected", "Odłączono."),
];

const ACC_PT: Table = &[
    ("d_acc_title", "Contas ligadas"),
    ("d_acc_note", "Ligue o GitHub ou o Telegram para a ARA poder agir por si. O token é verificado uma vez com o serviço por https e depois fica protegido pelo sistema; nos ficheiros da aplicação só ficam o nome da conta e o id da conversa."),
    ("d_acc_github_token", "Token do GitHub"),
    ("d_acc_telegram_token", "Token do bot do Telegram"),
    ("d_acc_chat_id", "Id da conversa do Telegram (opcional)"),
    ("d_acc_connect", "Ligar"),
    ("d_acc_disconnect", "Desligar"),
    ("d_acc_allow", "Permitir e ligar"),
    ("d_acc_cancel", "Cancelar"),
    ("d_acc_consent", "Ligar envia este token uma vez a %1$s por https para o serviço o confirmar. Não é enviado mais nada. Permitir?"),
    ("d_acc_connected_as", "Ligado como %1$s"),
    ("d_acc_cancelled", "Cancelado. Nada foi enviado."),
    ("d_acc_disconnected", "Desligado."),
];

const ACC_RU: Table = &[
    ("d_acc_title", "Подключённые аккаунты"),
    ("d_acc_note", "Подключите GitHub или Telegram, чтобы ARA мог действовать за вас. Токен один раз проверяется у сервиса по https, затем хранится под защитой системы; в файлах приложения остаются только имя аккаунта и id чата."),
    ("d_acc_github_token", "Токен GitHub"),
    ("d_acc_telegram_token", "Токен бота Telegram"),
    ("d_acc_chat_id", "Id чата Telegram (необязательно)"),
    ("d_acc_connect", "Подключить"),
    ("d_acc_disconnect", "Отключить"),
    ("d_acc_allow", "Разрешить и подключить"),
    ("d_acc_cancel", "Отмена"),
    ("d_acc_consent", "При подключении этот токен один раз отправляется на %1$s по https, чтобы сервис его подтвердил. Больше ничего не отправляется. Разрешить?"),
    ("d_acc_connected_as", "Подключено как %1$s"),
    ("d_acc_cancelled", "Отменено. Ничего не отправлено."),
    ("d_acc_disconnected", "Отключено."),
];

const ACC_SW: Table = &[
    ("d_acc_title", "Akaunti zilizounganishwa"),
    ("d_acc_note", "Unganisha GitHub au Telegram ili ARA ifanye kazi huko kwa niaba yako. Tokeni hukaguliwa mara moja na huduma kwa https, kisha hulindwa na mfumo; kwenye faili za programu hubaki jina la akaunti na kitambulisho cha gumzo pekee."),
    ("d_acc_github_token", "Tokeni ya GitHub"),
    ("d_acc_telegram_token", "Tokeni ya boti ya Telegram"),
    ("d_acc_chat_id", "Kitambulisho cha gumzo cha Telegram (si lazima)"),
    ("d_acc_connect", "Unganisha"),
    ("d_acc_disconnect", "Tenganisha"),
    ("d_acc_allow", "Ruhusu na unganisha"),
    ("d_acc_cancel", "Ghairi"),
    ("d_acc_consent", "Kuunganisha hutuma tokeni hii mara moja kwa %1$s kwa https ili huduma iithibitishe. Hakuna kingine kinachotumwa. Ruhusu?"),
    ("d_acc_connected_as", "Imeunganishwa kama %1$s"),
    ("d_acc_cancelled", "Imeghairiwa. Hakuna kilichotumwa."),
    ("d_acc_disconnected", "Imetenganishwa."),
];

const ACC_TR: Table = &[
    ("d_acc_title", "Bağlı hesaplar"),
    ("d_acc_note", "GitHub veya Telegram'ı bağla, ARA senin adına orada işlem yapabilsin. Belirteç bir kez https üzerinden hizmete sorulur, sonra sistem tarafından korunur; uygulama dosyalarında yalnızca hesap adı ve sohbet kimliği kalır."),
    ("d_acc_github_token", "GitHub belirteci"),
    ("d_acc_telegram_token", "Telegram bot belirteci"),
    ("d_acc_chat_id", "Telegram sohbet kimliği (isteğe bağlı)"),
    ("d_acc_connect", "Bağla"),
    ("d_acc_disconnect", "Bağlantıyı kes"),
    ("d_acc_allow", "İzin ver ve bağla"),
    ("d_acc_cancel", "Vazgeç"),
    ("d_acc_consent", "Bağlanmak bu belirteci bir kez https üzerinden %1$s adresine gönderir, hizmet doğrulasın diye. Başka bir şey gönderilmez. İzin verilsin mi?"),
    ("d_acc_connected_as", "%1$s olarak bağlı"),
    ("d_acc_cancelled", "Vazgeçildi. Hiçbir şey gönderilmedi."),
    ("d_acc_disconnected", "Bağlantı kesildi."),
];

const ACC_UK: Table = &[
    ("d_acc_title", "Підключені акаунти"),
    ("d_acc_note", "Підключіть GitHub або Telegram, щоб ARA міг діяти за вас. Токен один раз перевіряється в сервісі через https, далі його захищає система; у файлах застосунку лишаються тільки ім'я акаунта й id чату."),
    ("d_acc_github_token", "Токен GitHub"),
    ("d_acc_telegram_token", "Токен бота Telegram"),
    ("d_acc_chat_id", "Id чату Telegram (необов'язково)"),
    ("d_acc_connect", "Підключити"),
    ("d_acc_disconnect", "Відключити"),
    ("d_acc_allow", "Дозволити й підключити"),
    ("d_acc_cancel", "Скасувати"),
    ("d_acc_consent", "Підключення надсилає цей токен один раз на %1$s через https, щоб сервіс його підтвердив. Більше нічого не надсилається. Дозволити?"),
    ("d_acc_connected_as", "Підключено як %1$s"),
    ("d_acc_cancelled", "Скасовано. Нічого не надіслано."),
    ("d_acc_disconnected", "Відключено."),
];

const ACC_UR: Table = &[
    ("d_acc_title", "منسلک اکاؤنٹس"),
    ("d_acc_note", "GitHub یا Telegram منسلک کریں تا آرا آپ کی طرف سے وہاں کام کر سکے۔ ٹوکن ایک بار https کے ذریعے سروس سے جانچا جاتا ہے، پھر سسٹم اسے محفوظ رکھتا ہے؛ ایپ کی فائلوں میں صرف اکاؤنٹ کا نام اور چیٹ آئی ڈی رہتی ہے۔"),
    ("d_acc_github_token", "GitHub ٹوکن"),
    ("d_acc_telegram_token", "Telegram بوٹ ٹوکن"),
    ("d_acc_chat_id", "Telegram چیٹ آئی ڈی (اختیاری)"),
    ("d_acc_connect", "منسلک کریں"),
    ("d_acc_disconnect", "منقطع کریں"),
    ("d_acc_allow", "اجازت دیں اور منسلک کریں"),
    ("d_acc_cancel", "منسوخ"),
    ("d_acc_consent", "منسلک کرنے پر یہ ٹوکن ایک بار https کے ذریعے %1$s کو بھیجا جاتا ہے تاکہ سروس تصدیق کرے۔ اس کے علاوہ کچھ نہیں بھیجا جاتا۔ اجازت دیں؟"),
    ("d_acc_connected_as", "%1$s کے طور پر منسلک"),
    ("d_acc_cancelled", "منسوخ۔ کچھ نہیں بھیجا گیا۔"),
    ("d_acc_disconnected", "منقطع ہو گیا۔"),
];

const ACC_VI: Table = &[
    ("d_acc_title", "Tài khoản đã kết nối"),
    ("d_acc_note", "Kết nối GitHub hoặc Telegram để ARA hành động thay bạn ở đó. Mã thông báo được kiểm tra một lần với dịch vụ qua https, sau đó được hệ thống bảo vệ; trong tệp của ứng dụng chỉ lưu tên tài khoản và id trò chuyện."),
    ("d_acc_github_token", "Mã GitHub"),
    ("d_acc_telegram_token", "Mã bot Telegram"),
    ("d_acc_chat_id", "Id trò chuyện Telegram (tùy chọn)"),
    ("d_acc_connect", "Kết nối"),
    ("d_acc_disconnect", "Ngắt kết nối"),
    ("d_acc_allow", "Cho phép và kết nối"),
    ("d_acc_cancel", "Hủy"),
    ("d_acc_consent", "Kết nối sẽ gửi mã này một lần tới %1$s qua https để dịch vụ xác nhận. Không gửi gì khác. Cho phép?"),
    ("d_acc_connected_as", "Đã kết nối với tên %1$s"),
    ("d_acc_cancelled", "Đã hủy. Không gửi gì cả."),
    ("d_acc_disconnected", "Đã ngắt kết nối."),
];

const ACC_ZH: Table = &[
    ("d_acc_title", "已连接账户"),
    ("d_acc_note", "连接 GitHub 或 Telegram，ARA 就能在那里替你操作。令牌会通过 https 向服务核对一次，之后由系统保护；应用文件里只保留账户名和聊天 ID。"),
    ("d_acc_github_token", "GitHub 令牌"),
    ("d_acc_telegram_token", "Telegram 机器人令牌"),
    ("d_acc_chat_id", "Telegram 聊天 ID（可选）"),
    ("d_acc_connect", "连接"),
    ("d_acc_disconnect", "断开"),
    ("d_acc_allow", "允许并连接"),
    ("d_acc_cancel", "取消"),
    ("d_acc_consent", "连接会通过 https 把此令牌发送给 %1$s 一次，让服务确认。不会发送其他内容。允许吗？"),
    ("d_acc_connected_as", "已连接为 %1$s"),
    ("d_acc_cancelled", "已取消。未发送任何内容。"),
    ("d_acc_disconnected", "已断开。"),
];

const ACC_TABLES: &[(&str, Table)] = &[
    ("ar", ACC_AR),
    ("bn", ACC_BN),
    ("de", ACC_DE),
    ("el", ACC_EL),
    ("en", ACC_EN),
    ("es", ACC_ES),
    ("fa", ACC_FA),
    ("fr", ACC_FR),
    ("hi", ACC_HI),
    ("id", ACC_ID),
    ("it", ACC_IT),
    ("ja", ACC_JA),
    ("ko", ACC_KO),
    ("ms", ACC_MS),
    ("nl", ACC_NL),
    ("pl", ACC_PL),
    ("pt", ACC_PT),
    ("ru", ACC_RU),
    ("sw", ACC_SW),
    ("tr", ACC_TR),
    ("uk", ACC_UK),
    ("ur", ACC_UR),
    ("vi", ACC_VI),
    ("zh", ACC_ZH),
];

const SMH_AR: Table = &[
    ("d_sh_title", "المنزل الذكي"),
    ("d_sh_note", "اربط نسختك من Home Assistant لترى أجهزتها وتتحكم بها. آرا يتحدث مع مركزك فقط، ولا يتصل بأي جهاز مباشرة."),
    ("d_sh_url", "عنوان Home Assistant"),
    ("d_sh_token", "رمز وصول طويل الأمد"),
    ("d_sh_http", "http غير مشفّر: استخدمه فقط لمركز داخل شبكتك."),
    ("d_sh_connect", "ربط"),
    ("d_sh_connected_count", "متصل: %1$d جهازًا"),
    ("d_sh_connected_to", "متصل بـ %1$s"),
    ("d_sh_disconnect", "إلغاء الربط"),
    ("d_sh_refresh", "تحديث الأجهزة"),
    ("d_sh_turn_on", "تشغيل"),
    ("d_sh_turn_off", "إيقاف"),
    ("d_sh_confirm_on", "تشغيل %1$s؟"),
    ("d_sh_confirm_off", "إيقاف %1$s؟"),
    ("d_sh_confirm", "نفّذ"),
    ("d_sh_cancelled", "أُلغيت العملية. لم يُرسل شيء."),
    ("d_sh_done", "تم."),
    ("d_sh_lock", "إقفال"),
    ("d_sh_unlock", "فتح القفل"),
];

const SMH_BN: Table = &[
    ("d_sh_title", "স্মার্ট হোম"),
    ("d_sh_note", "নিজের Home Assistant সংযুক্ত করুন এর ডিভাইস দেখতে ও নিয়ন্ত্রণ করতে। ARA শুধু আপনার হাবের সঙ্গে কথা বলে, কোনো ডিভাইসের সঙ্গে সরাসরি নয়।"),
    ("d_sh_url", "Home Assistant ঠিকানা"),
    ("d_sh_token", "দীর্ঘমেয়াদি অ্যাক্সেস টোকেন"),
    ("d_sh_http", "এনক্রিপশনহীন http: শুধু নিজের নেটওয়ার্কের হাবের জন্য।"),
    ("d_sh_connect", "সংযুক্ত করুন"),
    ("d_sh_connected_count", "সংযুক্ত: %1$d ডিভাইস"),
    ("d_sh_connected_to", "%1$s-এ সংযুক্ত"),
    ("d_sh_disconnect", "বিচ্ছিন্ন করুন"),
    ("d_sh_refresh", "ডিভাইস রিফ্রেশ"),
    ("d_sh_turn_on", "চালু"),
    ("d_sh_turn_off", "বন্ধ"),
    ("d_sh_confirm_on", "%1$s চালু করবেন?"),
    ("d_sh_confirm_off", "%1$s বন্ধ করবেন?"),
    ("d_sh_confirm", "করুন"),
    ("d_sh_cancelled", "বাতিল। কিছু পাঠানো হয়নি।"),
    ("d_sh_done", "সম্পন্ন।"),
    ("d_sh_lock", "লক করুন"),
    ("d_sh_unlock", "আনলক করুন"),
];

const SMH_DE: Table = &[
    ("d_sh_title", "Smart Home"),
    ("d_sh_note", "Verbinde dein eigenes Home Assistant, um dessen Geräte zu sehen und zu steuern. ARA spricht nur mit deinem Hub, nie direkt mit einem Gerät."),
    ("d_sh_url", "Home-Assistant-URL"),
    ("d_sh_token", "Langlebiger Zugriffstoken"),
    ("d_sh_http", "Unverschlüsseltes http: nur für einen Hub in deinem eigenen Netz verwenden."),
    ("d_sh_connect", "Verbinden"),
    ("d_sh_connected_count", "Verbunden: %1$d Geräte"),
    ("d_sh_connected_to", "Verbunden mit %1$s"),
    ("d_sh_disconnect", "Trennen"),
    ("d_sh_refresh", "Geräte aktualisieren"),
    ("d_sh_turn_on", "Einschalten"),
    ("d_sh_turn_off", "Ausschalten"),
    ("d_sh_confirm_on", "%1$s einschalten?"),
    ("d_sh_confirm_off", "%1$s ausschalten?"),
    ("d_sh_confirm", "Ausführen"),
    ("d_sh_cancelled", "Abgebrochen. Es wurde nichts gesendet."),
    ("d_sh_done", "Fertig."),
    ("d_sh_lock", "Abschließen"),
    ("d_sh_unlock", "Aufschließen"),
];

const SMH_EL: Table = &[
    ("d_sh_title", "Έξυπνο σπίτι"),
    ("d_sh_note", "Σύνδεσε το δικό σου Home Assistant για να βλέπεις και να ελέγχεις τις συσκευές του. Το ARA μιλά μόνο με το hub σου, ποτέ απευθείας με συσκευή."),
    ("d_sh_url", "URL του Home Assistant"),
    ("d_sh_token", "Token πρόσβασης μακράς διάρκειας"),
    ("d_sh_http", "Μη κρυπτογραφημένο http: μόνο για hub στο δικό σου δίκτυο."),
    ("d_sh_connect", "Σύνδεση"),
    ("d_sh_connected_count", "Συνδεδεμένο: %1$d συσκευές"),
    ("d_sh_connected_to", "Συνδεδεμένο με %1$s"),
    ("d_sh_disconnect", "Αποσύνδεση"),
    ("d_sh_refresh", "Ανανέωση συσκευών"),
    ("d_sh_turn_on", "Άναμμα"),
    ("d_sh_turn_off", "Σβήσιμο"),
    ("d_sh_confirm_on", "Άναμμα %1$s;"),
    ("d_sh_confirm_off", "Σβήσιμο %1$s;"),
    ("d_sh_confirm", "Εκτέλεση"),
    ("d_sh_cancelled", "Ακυρώθηκε. Δεν στάλθηκε τίποτα."),
    ("d_sh_done", "Έγινε."),
    ("d_sh_lock", "Κλείδωμα"),
    ("d_sh_unlock", "Ξεκλείδωμα"),
];

const SMH_EN: Table = &[
    ("d_sh_title", "Smart home"),
    ("d_sh_note", "Connect your own Home Assistant to see and control its devices. ARA talks only to your hub, never to a device directly."),
    ("d_sh_url", "Home Assistant URL"),
    ("d_sh_token", "Long-lived access token"),
    ("d_sh_http", "Plain http is unencrypted: use it only for a hub on your own network."),
    ("d_sh_connect", "Connect"),
    ("d_sh_connected_count", "Connected: %1$d devices"),
    ("d_sh_connected_to", "Connected to %1$s"),
    ("d_sh_disconnect", "Disconnect"),
    ("d_sh_refresh", "Refresh devices"),
    ("d_sh_turn_on", "Turn on"),
    ("d_sh_turn_off", "Turn off"),
    ("d_sh_confirm_on", "Turn on %1$s?"),
    ("d_sh_confirm_off", "Turn off %1$s?"),
    ("d_sh_confirm", "Do it"),
    ("d_sh_cancelled", "Cancelled. Nothing was sent."),
    ("d_sh_done", "Done."),
    ("d_sh_lock", "Lock"),
    ("d_sh_unlock", "Unlock"),
];

const SMH_ES: Table = &[
    ("d_sh_title", "Casa inteligente"),
    ("d_sh_note", "Conecta tu propio Home Assistant para ver y controlar sus dispositivos. ARA solo habla con tu hub, nunca con un dispositivo directamente."),
    ("d_sh_url", "URL de Home Assistant"),
    ("d_sh_token", "Token de acceso de larga duración"),
    ("d_sh_http", "http sin cifrar: úsalo solo para un hub en tu propia red."),
    ("d_sh_connect", "Conectar"),
    ("d_sh_connected_count", "Conectado: %1$d dispositivos"),
    ("d_sh_connected_to", "Conectado a %1$s"),
    ("d_sh_disconnect", "Desconectar"),
    ("d_sh_refresh", "Actualizar dispositivos"),
    ("d_sh_turn_on", "Encender"),
    ("d_sh_turn_off", "Apagar"),
    ("d_sh_confirm_on", "¿Encender %1$s?"),
    ("d_sh_confirm_off", "¿Apagar %1$s?"),
    ("d_sh_confirm", "Hacerlo"),
    ("d_sh_cancelled", "Cancelado. No se envió nada."),
    ("d_sh_done", "Hecho."),
    ("d_sh_lock", "Bloquear"),
    ("d_sh_unlock", "Desbloquear"),
];

const SMH_FA: Table = &[
    ("d_sh_title", "خانه هوشمند"),
    ("d_sh_note", "Home Assistant خودتان را وصل کنید تا دستگاه‌هایش را ببینید و کنترل کنید. آرا فقط با هاب شما صحبت می‌کند، هرگز مستقیم با یک دستگاه."),
    ("d_sh_url", "نشانی Home Assistant"),
    ("d_sh_token", "توکن دسترسی بلندمدت"),
    ("d_sh_http", "http بدون رمزنگاری: فقط برای هابی در شبکه خودتان."),
    ("d_sh_connect", "اتصال"),
    ("d_sh_connected_count", "متصل: %1$d دستگاه"),
    ("d_sh_connected_to", "متصل به %1$s"),
    ("d_sh_disconnect", "قطع اتصال"),
    ("d_sh_refresh", "به‌روزرسانی دستگاه‌ها"),
    ("d_sh_turn_on", "روشن"),
    ("d_sh_turn_off", "خاموش"),
    ("d_sh_confirm_on", "%1$s روشن شود؟"),
    ("d_sh_confirm_off", "%1$s خاموش شود؟"),
    ("d_sh_confirm", "انجام بده"),
    ("d_sh_cancelled", "لغو شد. چیزی فرستاده نشد."),
    ("d_sh_done", "انجام شد."),
    ("d_sh_lock", "قفل کردن"),
    ("d_sh_unlock", "باز کردن قفل"),
];

const SMH_FR: Table = &[
    ("d_sh_title", "Maison connectée"),
    ("d_sh_note", "Connectez votre propre Home Assistant pour voir et piloter ses appareils. ARA ne parle qu'à votre hub, jamais directement à un appareil."),
    ("d_sh_url", "URL de Home Assistant"),
    ("d_sh_token", "Jeton d'accès de longue durée"),
    ("d_sh_http", "http non chiffré : à réserver à un hub de votre propre réseau."),
    ("d_sh_connect", "Connecter"),
    ("d_sh_connected_count", "Connecté : %1$d appareils"),
    ("d_sh_connected_to", "Connecté à %1$s"),
    ("d_sh_disconnect", "Déconnecter"),
    ("d_sh_refresh", "Actualiser les appareils"),
    ("d_sh_turn_on", "Allumer"),
    ("d_sh_turn_off", "Éteindre"),
    ("d_sh_confirm_on", "Allumer %1$s ?"),
    ("d_sh_confirm_off", "Éteindre %1$s ?"),
    ("d_sh_confirm", "Exécuter"),
    ("d_sh_cancelled", "Annulé. Rien n'a été envoyé."),
    ("d_sh_done", "Terminé."),
    ("d_sh_lock", "Verrouiller"),
    ("d_sh_unlock", "Déverrouiller"),
];

const SMH_HI: Table = &[
    ("d_sh_title", "स्मार्ट होम"),
    ("d_sh_note", "अपना Home Assistant जोड़ें ताकि उसके डिवाइस देख और नियंत्रित कर सकें। ARA सिर्फ़ आपके हब से बात करता है, किसी डिवाइस से सीधे नहीं।"),
    ("d_sh_url", "Home Assistant पता"),
    ("d_sh_token", "लंबी अवधि का एक्सेस टोकन"),
    ("d_sh_http", "बिना एन्क्रिप्शन वाला http: सिर्फ़ अपने नेटवर्क के हब के लिए।"),
    ("d_sh_connect", "जोड़ें"),
    ("d_sh_connected_count", "जुड़ा: %1$d डिवाइस"),
    ("d_sh_connected_to", "%1$s से जुड़ा"),
    ("d_sh_disconnect", "हटाएँ"),
    ("d_sh_refresh", "डिवाइस ताज़ा करें"),
    ("d_sh_turn_on", "चालू करें"),
    ("d_sh_turn_off", "बंद करें"),
    ("d_sh_confirm_on", "%1$s चालू करें?"),
    ("d_sh_confirm_off", "%1$s बंद करें?"),
    ("d_sh_confirm", "करें"),
    ("d_sh_cancelled", "रद्द किया। कुछ नहीं भेजा गया।"),
    ("d_sh_done", "हो गया।"),
    ("d_sh_lock", "लॉक करें"),
    ("d_sh_unlock", "अनलॉक करें"),
];

const SMH_ID: Table = &[
    ("d_sh_title", "Rumah pintar"),
    ("d_sh_note", "Hubungkan Home Assistant Anda untuk melihat dan mengendalikan perangkatnya. ARA hanya berbicara dengan hub Anda, tidak pernah langsung ke perangkat."),
    ("d_sh_url", "URL Home Assistant"),
    ("d_sh_token", "Token akses jangka panjang"),
    ("d_sh_http", "http tanpa enkripsi: hanya untuk hub di jaringan Anda sendiri."),
    ("d_sh_connect", "Hubungkan"),
    ("d_sh_connected_count", "Terhubung: %1$d perangkat"),
    ("d_sh_connected_to", "Terhubung ke %1$s"),
    ("d_sh_disconnect", "Putuskan"),
    ("d_sh_refresh", "Segarkan perangkat"),
    ("d_sh_turn_on", "Nyalakan"),
    ("d_sh_turn_off", "Matikan"),
    ("d_sh_confirm_on", "Nyalakan %1$s?"),
    ("d_sh_confirm_off", "Matikan %1$s?"),
    ("d_sh_confirm", "Lakukan"),
    ("d_sh_cancelled", "Dibatalkan. Tidak ada yang dikirim."),
    ("d_sh_done", "Selesai."),
    ("d_sh_lock", "Kunci"),
    ("d_sh_unlock", "Buka kunci"),
];

const SMH_IT: Table = &[
    ("d_sh_title", "Casa intelligente"),
    ("d_sh_note", "Collega il tuo Home Assistant per vedere e controllare i suoi dispositivi. ARA parla solo con il tuo hub, mai direttamente con un dispositivo."),
    ("d_sh_url", "URL di Home Assistant"),
    ("d_sh_token", "Token di accesso a lunga durata"),
    ("d_sh_http", "http non cifrato: usalo solo per un hub sulla tua rete."),
    ("d_sh_connect", "Collega"),
    ("d_sh_connected_count", "Collegato: %1$d dispositivi"),
    ("d_sh_connected_to", "Collegato a %1$s"),
    ("d_sh_disconnect", "Scollega"),
    ("d_sh_refresh", "Aggiorna dispositivi"),
    ("d_sh_turn_on", "Accendi"),
    ("d_sh_turn_off", "Spegni"),
    ("d_sh_confirm_on", "Accendere %1$s?"),
    ("d_sh_confirm_off", "Spegnere %1$s?"),
    ("d_sh_confirm", "Fallo"),
    ("d_sh_cancelled", "Annullato. Non è stato inviato nulla."),
    ("d_sh_done", "Fatto."),
    ("d_sh_lock", "Blocca"),
    ("d_sh_unlock", "Sblocca"),
];

const SMH_JA: Table = &[
    ("d_sh_title", "スマートホーム"),
    ("d_sh_note", "自分の Home Assistant を接続すると、その機器を表示して操作できます。ARA はあなたのハブとだけ通信し、機器と直接通信しません。"),
    ("d_sh_url", "Home Assistant の URL"),
    ("d_sh_token", "長期アクセストークン"),
    ("d_sh_http", "暗号化されない http：自分のネットワーク内のハブにのみ使用してください。"),
    ("d_sh_connect", "接続"),
    ("d_sh_connected_count", "接続済み：%1$d 台"),
    ("d_sh_connected_to", "%1$s に接続済み"),
    ("d_sh_disconnect", "切断"),
    ("d_sh_refresh", "機器を更新"),
    ("d_sh_turn_on", "オン"),
    ("d_sh_turn_off", "オフ"),
    ("d_sh_confirm_on", "%1$s をオンにしますか？"),
    ("d_sh_confirm_off", "%1$s をオフにしますか？"),
    ("d_sh_confirm", "実行"),
    ("d_sh_cancelled", "キャンセルしました。何も送信していません。"),
    ("d_sh_done", "完了。"),
    ("d_sh_lock", "施錠"),
    ("d_sh_unlock", "解錠"),
];

const SMH_KO: Table = &[
    ("d_sh_title", "스마트 홈"),
    ("d_sh_note", "자신의 Home Assistant를 연결하면 기기를 보고 제어할 수 있습니다. ARA는 당신의 허브와만 통신하며 기기와 직접 통신하지 않습니다."),
    ("d_sh_url", "Home Assistant URL"),
    ("d_sh_token", "장기 액세스 토큰"),
    ("d_sh_http", "암호화되지 않은 http: 자신의 네트워크에 있는 허브에만 사용하세요."),
    ("d_sh_connect", "연결"),
    ("d_sh_connected_count", "연결됨: %1$d개 기기"),
    ("d_sh_connected_to", "%1$s에 연결됨"),
    ("d_sh_disconnect", "연결 해제"),
    ("d_sh_refresh", "기기 새로 고침"),
    ("d_sh_turn_on", "켜기"),
    ("d_sh_turn_off", "끄기"),
    ("d_sh_confirm_on", "%1$s을(를) 켤까요?"),
    ("d_sh_confirm_off", "%1$s을(를) 끌까요?"),
    ("d_sh_confirm", "실행"),
    ("d_sh_cancelled", "취소했습니다. 아무것도 보내지 않았습니다."),
    ("d_sh_done", "완료."),
    ("d_sh_lock", "잠금"),
    ("d_sh_unlock", "잠금 해제"),
];

const SMH_MS: Table = &[
    ("d_sh_title", "Rumah pintar"),
    ("d_sh_note", "Sambungkan Home Assistant anda untuk melihat dan mengawal perantinya. ARA hanya bercakap dengan hab anda, tidak pernah terus dengan peranti."),
    ("d_sh_url", "URL Home Assistant"),
    ("d_sh_token", "Token akses jangka panjang"),
    ("d_sh_http", "http tanpa penyulitan: hanya untuk hab dalam rangkaian anda sendiri."),
    ("d_sh_connect", "Sambung"),
    ("d_sh_connected_count", "Disambungkan: %1$d peranti"),
    ("d_sh_connected_to", "Disambungkan ke %1$s"),
    ("d_sh_disconnect", "Putuskan"),
    ("d_sh_refresh", "Segarkan peranti"),
    ("d_sh_turn_on", "Hidupkan"),
    ("d_sh_turn_off", "Matikan"),
    ("d_sh_confirm_on", "Hidupkan %1$s?"),
    ("d_sh_confirm_off", "Matikan %1$s?"),
    ("d_sh_confirm", "Lakukan"),
    ("d_sh_cancelled", "Dibatalkan. Tiada apa-apa dihantar."),
    ("d_sh_done", "Selesai."),
    ("d_sh_lock", "Kunci"),
    ("d_sh_unlock", "Buka kunci"),
];

const SMH_NL: Table = &[
    ("d_sh_title", "Slimme woning"),
    ("d_sh_note", "Koppel je eigen Home Assistant om de apparaten te zien en te bedienen. ARA praat alleen met je hub, nooit direct met een apparaat."),
    ("d_sh_url", "Home Assistant-URL"),
    ("d_sh_token", "Langdurig toegangstoken"),
    ("d_sh_http", "Onversleutelde http: alleen voor een hub in je eigen netwerk."),
    ("d_sh_connect", "Koppelen"),
    ("d_sh_connected_count", "Gekoppeld: %1$d apparaten"),
    ("d_sh_connected_to", "Gekoppeld aan %1$s"),
    ("d_sh_disconnect", "Ontkoppelen"),
    ("d_sh_refresh", "Apparaten vernieuwen"),
    ("d_sh_turn_on", "Inschakelen"),
    ("d_sh_turn_off", "Uitschakelen"),
    ("d_sh_confirm_on", "%1$s inschakelen?"),
    ("d_sh_confirm_off", "%1$s uitschakelen?"),
    ("d_sh_confirm", "Uitvoeren"),
    ("d_sh_cancelled", "Geannuleerd. Er is niets verstuurd."),
    ("d_sh_done", "Klaar."),
    ("d_sh_lock", "Vergrendelen"),
    ("d_sh_unlock", "Ontgrendelen"),
];

const SMH_PL: Table = &[
    ("d_sh_title", "Inteligentny dom"),
    ("d_sh_note", "Połącz własny Home Assistant, aby widzieć i sterować jego urządzeniami. ARA rozmawia tylko z Twoim hubem, nigdy bezpośrednio z urządzeniem."),
    ("d_sh_url", "Adres Home Assistant"),
    ("d_sh_token", "Długoterminowy token dostępu"),
    ("d_sh_http", "Niezaszyfrowane http: tylko dla huba w Twojej sieci."),
    ("d_sh_connect", "Połącz"),
    ("d_sh_connected_count", "Połączono: %1$d urządzeń"),
    ("d_sh_connected_to", "Połączono z %1$s"),
    ("d_sh_disconnect", "Odłącz"),
    ("d_sh_refresh", "Odśwież urządzenia"),
    ("d_sh_turn_on", "Włącz"),
    ("d_sh_turn_off", "Wyłącz"),
    ("d_sh_confirm_on", "Włączyć %1$s?"),
    ("d_sh_confirm_off", "Wyłączyć %1$s?"),
    ("d_sh_confirm", "Wykonaj"),
    ("d_sh_cancelled", "Anulowano. Nic nie wysłano."),
    ("d_sh_done", "Gotowe."),
    ("d_sh_lock", "Zablokuj"),
    ("d_sh_unlock", "Odblokuj"),
];

const SMH_PT: Table = &[
    ("d_sh_title", "Casa inteligente"),
    ("d_sh_note", "Ligue o seu próprio Home Assistant para ver e controlar os dispositivos. A ARA fala apenas com o seu hub, nunca diretamente com um dispositivo."),
    ("d_sh_url", "URL do Home Assistant"),
    ("d_sh_token", "Token de acesso de longa duração"),
    ("d_sh_http", "http sem encriptação: use apenas para um hub na sua própria rede."),
    ("d_sh_connect", "Ligar"),
    ("d_sh_connected_count", "Ligado: %1$d dispositivos"),
    ("d_sh_connected_to", "Ligado a %1$s"),
    ("d_sh_disconnect", "Desligar"),
    ("d_sh_refresh", "Atualizar dispositivos"),
    ("d_sh_turn_on", "Acender"),
    ("d_sh_turn_off", "Apagar"),
    ("d_sh_confirm_on", "Acender %1$s?"),
    ("d_sh_confirm_off", "Apagar %1$s?"),
    ("d_sh_confirm", "Fazer"),
    ("d_sh_cancelled", "Cancelado. Nada foi enviado."),
    ("d_sh_done", "Concluído."),
    ("d_sh_lock", "Trancar"),
    ("d_sh_unlock", "Destrancar"),
];

const SMH_RU: Table = &[
    ("d_sh_title", "Умный дом"),
    ("d_sh_note", "Подключите свой Home Assistant, чтобы видеть устройства и управлять ими. ARA общается только с вашим хабом, никогда напрямую с устройством."),
    ("d_sh_url", "Адрес Home Assistant"),
    ("d_sh_token", "Долгосрочный токен доступа"),
    ("d_sh_http", "http без шифрования: только для хаба в вашей сети."),
    ("d_sh_connect", "Подключить"),
    ("d_sh_connected_count", "Подключено: %1$d устройств"),
    ("d_sh_connected_to", "Подключено к %1$s"),
    ("d_sh_disconnect", "Отключить"),
    ("d_sh_refresh", "Обновить устройства"),
    ("d_sh_turn_on", "Включить"),
    ("d_sh_turn_off", "Выключить"),
    ("d_sh_confirm_on", "Включить %1$s?"),
    ("d_sh_confirm_off", "Выключить %1$s?"),
    ("d_sh_confirm", "Выполнить"),
    ("d_sh_cancelled", "Отменено. Ничего не отправлено."),
    ("d_sh_done", "Готово."),
    ("d_sh_lock", "Запереть"),
    ("d_sh_unlock", "Отпереть"),
];

const SMH_SW: Table = &[
    ("d_sh_title", "Nyumba janja"),
    ("d_sh_note", "Unganisha Home Assistant yako kuona na kudhibiti vifaa vyake. ARA huzungumza na kitovu chako pekee, kamwe si kifaa moja kwa moja."),
    ("d_sh_url", "Anwani ya Home Assistant"),
    ("d_sh_token", "Tokeni ya ufikiaji ya muda mrefu"),
    ("d_sh_http", "http isiyosimbwa: tumia kwa kitovu kilicho kwenye mtandao wako pekee."),
    ("d_sh_connect", "Unganisha"),
    ("d_sh_connected_count", "Imeunganishwa: vifaa %1$d"),
    ("d_sh_connected_to", "Imeunganishwa na %1$s"),
    ("d_sh_disconnect", "Tenganisha"),
    ("d_sh_refresh", "Onyesha vifaa upya"),
    ("d_sh_turn_on", "Washa"),
    ("d_sh_turn_off", "Zima"),
    ("d_sh_confirm_on", "Washa %1$s?"),
    ("d_sh_confirm_off", "Zima %1$s?"),
    ("d_sh_confirm", "Tekeleza"),
    ("d_sh_cancelled", "Imeghairiwa. Hakuna kilichotumwa."),
    ("d_sh_done", "Imekamilika."),
    ("d_sh_lock", "Funga"),
    ("d_sh_unlock", "Fungua"),
];

const SMH_TR: Table = &[
    ("d_sh_title", "Akıllı ev"),
    ("d_sh_note", "Kendi Home Assistant'ını bağla, cihazlarını gör ve yönet. ARA yalnızca merkezinle konuşur, bir cihazla asla doğrudan konuşmaz."),
    ("d_sh_url", "Home Assistant adresi"),
    ("d_sh_token", "Uzun ömürlü erişim belirteci"),
    ("d_sh_http", "Şifresiz http: yalnızca kendi ağındaki bir merkez için kullan."),
    ("d_sh_connect", "Bağla"),
    ("d_sh_connected_count", "Bağlı: %1$d cihaz"),
    ("d_sh_connected_to", "Bağlı: %1$s"),
    ("d_sh_disconnect", "Bağlantıyı kes"),
    ("d_sh_refresh", "Cihazları yenile"),
    ("d_sh_turn_on", "Aç"),
    ("d_sh_turn_off", "Kapat"),
    ("d_sh_confirm_on", "%1$s açılsın mı?"),
    ("d_sh_confirm_off", "%1$s kapatılsın mı?"),
    ("d_sh_confirm", "Uygula"),
    ("d_sh_cancelled", "Vazgeçildi. Hiçbir şey gönderilmedi."),
    ("d_sh_done", "Tamam."),
    ("d_sh_lock", "Kilitle"),
    ("d_sh_unlock", "Kilidi aç"),
];

const SMH_UK: Table = &[
    ("d_sh_title", "Розумний дім"),
    ("d_sh_note", "Підключіть свій Home Assistant, щоб бачити пристрої та керувати ними. ARA говорить лише з вашим хабом, ніколи напряму з пристроєм."),
    ("d_sh_url", "Адреса Home Assistant"),
    ("d_sh_token", "Довготривалий токен доступу"),
    ("d_sh_http", "http без шифрування: лише для хаба у вашій мережі."),
    ("d_sh_connect", "Підключити"),
    ("d_sh_connected_count", "Підключено: %1$d пристроїв"),
    ("d_sh_connected_to", "Підключено до %1$s"),
    ("d_sh_disconnect", "Відключити"),
    ("d_sh_refresh", "Оновити пристрої"),
    ("d_sh_turn_on", "Увімкнути"),
    ("d_sh_turn_off", "Вимкнути"),
    ("d_sh_confirm_on", "Увімкнути %1$s?"),
    ("d_sh_confirm_off", "Вимкнути %1$s?"),
    ("d_sh_confirm", "Виконати"),
    ("d_sh_cancelled", "Скасовано. Нічого не надіслано."),
    ("d_sh_done", "Готово."),
    ("d_sh_lock", "Замкнути"),
    ("d_sh_unlock", "Відімкнути"),
];

const SMH_UR: Table = &[
    ("d_sh_title", "سمارٹ ہوم"),
    ("d_sh_note", "اپنا Home Assistant منسلک کریں تا اس کے آلات دیکھ اور کنٹرول کر سکیں۔ آرا صرف آپ کے ہب سے بات کرتا ہے، کسی آلے سے براہِ راست نہیں۔"),
    ("d_sh_url", "Home Assistant ایڈریس"),
    ("d_sh_token", "طویل مدتی رسائی ٹوکن"),
    ("d_sh_http", "غیر محفوظ http: صرف اپنے نیٹ ورک کے ہب کے لیے۔"),
    ("d_sh_connect", "منسلک کریں"),
    ("d_sh_connected_count", "منسلک: %1$d آلات"),
    ("d_sh_connected_to", "%1$s سے منسلک"),
    ("d_sh_disconnect", "منقطع کریں"),
    ("d_sh_refresh", "آلات تازہ کریں"),
    ("d_sh_turn_on", "آن کریں"),
    ("d_sh_turn_off", "آف کریں"),
    ("d_sh_confirm_on", "%1$s آن کریں؟"),
    ("d_sh_confirm_off", "%1$s آف کریں؟"),
    ("d_sh_confirm", "عمل میں لائیں"),
    ("d_sh_cancelled", "منسوخ۔ کچھ نہیں بھیجا گیا۔"),
    ("d_sh_done", "ہو گیا۔"),
    ("d_sh_lock", "قفل کریں"),
    ("d_sh_unlock", "قفل کھولیں"),
];

const SMH_VI: Table = &[
    ("d_sh_title", "Nhà thông minh"),
    ("d_sh_note", "Kết nối Home Assistant của bạn để xem và điều khiển thiết bị. ARA chỉ nói với hub của bạn, không bao giờ trực tiếp với thiết bị."),
    ("d_sh_url", "Địa chỉ Home Assistant"),
    ("d_sh_token", "Mã truy cập dài hạn"),
    ("d_sh_http", "http không mã hóa: chỉ dùng cho hub trong mạng của bạn."),
    ("d_sh_connect", "Kết nối"),
    ("d_sh_connected_count", "Đã kết nối: %1$d thiết bị"),
    ("d_sh_connected_to", "Đã kết nối tới %1$s"),
    ("d_sh_disconnect", "Ngắt kết nối"),
    ("d_sh_refresh", "Làm mới thiết bị"),
    ("d_sh_turn_on", "Bật"),
    ("d_sh_turn_off", "Tắt"),
    ("d_sh_confirm_on", "Bật %1$s?"),
    ("d_sh_confirm_off", "Tắt %1$s?"),
    ("d_sh_confirm", "Thực hiện"),
    ("d_sh_cancelled", "Đã hủy. Không gửi gì cả."),
    ("d_sh_done", "Xong."),
    ("d_sh_lock", "Khóa"),
    ("d_sh_unlock", "Mở khóa"),
];

const SMH_ZH: Table = &[
    ("d_sh_title", "智能家居"),
    ("d_sh_note", "连接你自己的 Home Assistant 来查看和控制其设备。ARA 只与你的中枢通信，绝不直接连接设备。"),
    ("d_sh_url", "Home Assistant 地址"),
    ("d_sh_token", "长期访问令牌"),
    ("d_sh_http", "未加密的 http：仅用于你自己网络内的中枢。"),
    ("d_sh_connect", "连接"),
    ("d_sh_connected_count", "已连接：%1$d 个设备"),
    ("d_sh_connected_to", "已连接到 %1$s"),
    ("d_sh_disconnect", "断开"),
    ("d_sh_refresh", "刷新设备"),
    ("d_sh_turn_on", "打开"),
    ("d_sh_turn_off", "关闭"),
    ("d_sh_confirm_on", "打开 %1$s？"),
    ("d_sh_confirm_off", "关闭 %1$s？"),
    ("d_sh_confirm", "执行"),
    ("d_sh_cancelled", "已取消。未发送任何内容。"),
    ("d_sh_done", "完成。"),
    ("d_sh_lock", "上锁"),
    ("d_sh_unlock", "开锁"),
];

const SMH_TABLES: &[(&str, Table)] = &[
    ("ar", SMH_AR),
    ("bn", SMH_BN),
    ("de", SMH_DE),
    ("el", SMH_EL),
    ("en", SMH_EN),
    ("es", SMH_ES),
    ("fa", SMH_FA),
    ("fr", SMH_FR),
    ("hi", SMH_HI),
    ("id", SMH_ID),
    ("it", SMH_IT),
    ("ja", SMH_JA),
    ("ko", SMH_KO),
    ("ms", SMH_MS),
    ("nl", SMH_NL),
    ("pl", SMH_PL),
    ("pt", SMH_PT),
    ("ru", SMH_RU),
    ("sw", SMH_SW),
    ("tr", SMH_TR),
    ("uk", SMH_UK),
    ("ur", SMH_UR),
    ("vi", SMH_VI),
    ("zh", SMH_ZH),
];

const EV_AR: Table = &[
    ("d_ev_title", "الأحداث"),
    ("d_ev_note", "عندما يحدث شيء على هذا الكمبيوتر، يبدأ آرا مهمة وصفتها. تُرصد الأحداث أثناء تشغيل آرا."),
    ("d_ev_battery_low", "البطارية منخفضة"),
    ("d_ev_power_connected", "توصيل الكهرباء"),
    ("d_ev_power_disconnected", "فصل الكهرباء"),
    ("d_ev_network_available", "توفر الشبكة"),
    ("d_ev_network_lost", "انقطاع الشبكة"),
    ("d_ev_confirm", "عندما يحدث «%1$s» سيبدأ آرا مهمة بهذا الهدف. أتتابع؟"),
    ("d_ev_enabled", "مفعّل"),
];

const EV_BN: Table = &[
    ("d_ev_title", "ইভেন্ট"),
    ("d_ev_note", "এই পিসিতে কিছু ঘটলে ARA আপনার বর্ণিত কাজ শুরু করে। ARA চলাকালীন ইভেন্ট দেখা হয়।"),
    ("d_ev_battery_low", "ব্যাটারি কম"),
    ("d_ev_power_connected", "বিদ্যুৎ সংযুক্ত"),
    ("d_ev_power_disconnected", "বিদ্যুৎ বিচ্ছিন্ন"),
    ("d_ev_network_available", "নেটওয়ার্ক আছে"),
    ("d_ev_network_lost", "নেটওয়ার্ক নেই"),
    ("d_ev_confirm", "যখন %1$s ঘটবে, ARA এই লক্ষ্য নিয়ে কাজ শুরু করবে। চালিয়ে যাবেন?"),
    ("d_ev_enabled", "চালু"),
];

const EV_DE: Table = &[
    ("d_ev_title", "Ereignisse"),
    ("d_ev_note", "Wenn auf diesem PC etwas passiert, startet ARA eine von dir beschriebene Aufgabe. Ereignisse werden erkannt, solange ARA läuft."),
    ("d_ev_battery_low", "Akku schwach"),
    ("d_ev_power_connected", "Netzstrom verbunden"),
    ("d_ev_power_disconnected", "Netzstrom getrennt"),
    ("d_ev_network_available", "Netzwerk verfügbar"),
    ("d_ev_network_lost", "Netzwerk verloren"),
    ("d_ev_confirm", "Wenn %1$s eintritt, startet ARA eine Aufgabe mit diesem Ziel. Fortfahren?"),
    ("d_ev_enabled", "An"),
];

const EV_EL: Table = &[
    ("d_ev_title", "Συμβάντα"),
    ("d_ev_note", "Όταν κάτι συμβαίνει σε αυτόν τον υπολογιστή, το ARA ξεκινά μια εργασία που περιέγραψες. Τα συμβάντα φαίνονται όσο το ARA εκτελείται."),
    ("d_ev_battery_low", "Χαμηλή μπαταρία"),
    ("d_ev_power_connected", "Ρεύμα συνδέθηκε"),
    ("d_ev_power_disconnected", "Ρεύμα αποσυνδέθηκε"),
    ("d_ev_network_available", "Δίκτυο διαθέσιμο"),
    ("d_ev_network_lost", "Δίκτυο χάθηκε"),
    ("d_ev_confirm", "Όταν συμβεί «%1$s», το ARA θα ξεκινήσει εργασία με αυτόν τον στόχο. Συνέχεια;"),
    ("d_ev_enabled", "Ενεργό"),
];

const EV_EN: Table = &[
    ("d_ev_title", "Events"),
    ("d_ev_note", "When something happens on this PC, ARA starts a task you described. Events are seen while ARA is running."),
    ("d_ev_battery_low", "Battery low"),
    ("d_ev_power_connected", "Power connected"),
    ("d_ev_power_disconnected", "Power disconnected"),
    ("d_ev_network_available", "Network available"),
    ("d_ev_network_lost", "Network lost"),
    ("d_ev_confirm", "When %1$s happens, ARA will start a task with this goal. Continue?"),
    ("d_ev_enabled", "On"),
];

const EV_ES: Table = &[
    ("d_ev_title", "Eventos"),
    ("d_ev_note", "Cuando algo ocurre en este PC, ARA inicia una tarea que describiste. Los eventos se ven mientras ARA está abierto."),
    ("d_ev_battery_low", "Batería baja"),
    ("d_ev_power_connected", "Corriente conectada"),
    ("d_ev_power_disconnected", "Corriente desconectada"),
    ("d_ev_network_available", "Red disponible"),
    ("d_ev_network_lost", "Red perdida"),
    ("d_ev_confirm", "Cuando ocurra %1$s, ARA iniciará una tarea con este objetivo. ¿Continuar?"),
    ("d_ev_enabled", "Activo"),
];

const EV_FA: Table = &[
    ("d_ev_title", "رویدادها"),
    ("d_ev_note", "وقتی چیزی روی این رایانه رخ دهد، آرا وظیفه‌ای را که توصیف کرده‌اید آغاز می‌کند. رویدادها تا وقتی آرا باز است دیده می‌شوند."),
    ("d_ev_battery_low", "باتری کم"),
    ("d_ev_power_connected", "برق وصل شد"),
    ("d_ev_power_disconnected", "برق قطع شد"),
    ("d_ev_network_available", "شبکه در دسترس"),
    ("d_ev_network_lost", "شبکه قطع شد"),
    ("d_ev_confirm", "وقتی «%1$s» رخ دهد، آرا وظیفه‌ای با این هدف آغاز می‌کند. ادامه می‌دهید؟"),
    ("d_ev_enabled", "فعال"),
];

const EV_FR: Table = &[
    ("d_ev_title", "Événements"),
    ("d_ev_note", "Quand quelque chose se produit sur ce PC, ARA lance une tâche que vous avez décrite. Les événements sont vus pendant qu'ARA fonctionne."),
    ("d_ev_battery_low", "Batterie faible"),
    ("d_ev_power_connected", "Secteur branché"),
    ("d_ev_power_disconnected", "Secteur débranché"),
    ("d_ev_network_available", "Réseau disponible"),
    ("d_ev_network_lost", "Réseau perdu"),
    ("d_ev_confirm", "Quand %1$s survient, ARA lance une tâche avec cet objectif. Continuer ?"),
    ("d_ev_enabled", "Actif"),
];

const EV_HI: Table = &[
    ("d_ev_title", "इवेंट"),
    ("d_ev_note", "जब इस पीसी पर कुछ होता है, ARA आपका बताया काम शुरू करता है। इवेंट ARA चलने के दौरान देखे जाते हैं।"),
    ("d_ev_battery_low", "बैटरी कम"),
    ("d_ev_power_connected", "बिजली जुड़ी"),
    ("d_ev_power_disconnected", "बिजली हटी"),
    ("d_ev_network_available", "नेटवर्क उपलब्ध"),
    ("d_ev_network_lost", "नेटवर्क गया"),
    ("d_ev_confirm", "जब %1$s हो, ARA इस लक्ष्य के साथ काम शुरू करेगा। जारी रखें?"),
    ("d_ev_enabled", "चालू"),
];

const EV_ID: Table = &[
    ("d_ev_title", "Peristiwa"),
    ("d_ev_note", "Saat sesuatu terjadi di PC ini, ARA memulai tugas yang Anda jelaskan. Peristiwa terlihat selama ARA berjalan."),
    ("d_ev_battery_low", "Baterai lemah"),
    ("d_ev_power_connected", "Daya tersambung"),
    ("d_ev_power_disconnected", "Daya terputus"),
    ("d_ev_network_available", "Jaringan tersedia"),
    ("d_ev_network_lost", "Jaringan hilang"),
    ("d_ev_confirm", "Saat %1$s terjadi, ARA akan memulai tugas dengan tujuan ini. Lanjutkan?"),
    ("d_ev_enabled", "Aktif"),
];

const EV_IT: Table = &[
    ("d_ev_title", "Eventi"),
    ("d_ev_note", "Quando qualcosa accade su questo PC, ARA avvia un'attività che hai descritto. Gli eventi sono visti mentre ARA è in esecuzione."),
    ("d_ev_battery_low", "Batteria scarica"),
    ("d_ev_power_connected", "Alimentazione collegata"),
    ("d_ev_power_disconnected", "Alimentazione scollegata"),
    ("d_ev_network_available", "Rete disponibile"),
    ("d_ev_network_lost", "Rete persa"),
    ("d_ev_confirm", "Quando accade %1$s, ARA avvia un'attività con questo obiettivo. Continuare?"),
    ("d_ev_enabled", "Attivo"),
];

const EV_JA: Table = &[
    ("d_ev_title", "イベント"),
    ("d_ev_note", "この PC で何かが起きると、ARA はあなたが書いたタスクを開始します。イベントは ARA の実行中のみ監視されます。"),
    ("d_ev_battery_low", "バッテリー低下"),
    ("d_ev_power_connected", "電源接続"),
    ("d_ev_power_disconnected", "電源切断"),
    ("d_ev_network_available", "ネットワーク利用可"),
    ("d_ev_network_lost", "ネットワーク切断"),
    ("d_ev_confirm", "%1$s が起きたら、ARA はこの目標でタスクを開始します。続行しますか？"),
    ("d_ev_enabled", "オン"),
];

const EV_KO: Table = &[
    ("d_ev_title", "이벤트"),
    ("d_ev_note", "이 PC에서 무언가 일어나면 ARA가 당신이 적은 작업을 시작합니다. 이벤트는 ARA가 실행 중일 때만 감지됩니다."),
    ("d_ev_battery_low", "배터리 부족"),
    ("d_ev_power_connected", "전원 연결됨"),
    ("d_ev_power_disconnected", "전원 분리됨"),
    ("d_ev_network_available", "네트워크 사용 가능"),
    ("d_ev_network_lost", "네트워크 끊김"),
    ("d_ev_confirm", "%1$s이(가) 발생하면 ARA가 이 목표로 작업을 시작합니다. 계속할까요?"),
    ("d_ev_enabled", "켜짐"),
];

const EV_MS: Table = &[
    ("d_ev_title", "Peristiwa"),
    ("d_ev_note", "Apabila sesuatu berlaku pada PC ini, ARA memulakan tugasan yang anda terangkan. Peristiwa dilihat semasa ARA berjalan."),
    ("d_ev_battery_low", "Bateri lemah"),
    ("d_ev_power_connected", "Kuasa disambung"),
    ("d_ev_power_disconnected", "Kuasa terputus"),
    ("d_ev_network_available", "Rangkaian tersedia"),
    ("d_ev_network_lost", "Rangkaian hilang"),
    ("d_ev_confirm", "Apabila %1$s berlaku, ARA akan memulakan tugasan dengan matlamat ini. Teruskan?"),
    ("d_ev_enabled", "Aktif"),
];

const EV_NL: Table = &[
    ("d_ev_title", "Gebeurtenissen"),
    ("d_ev_note", "Als er iets gebeurt op deze pc, start ARA een taak die jij beschreef. Gebeurtenissen worden gezien zolang ARA draait."),
    ("d_ev_battery_low", "Batterij bijna leeg"),
    ("d_ev_power_connected", "Stroom aangesloten"),
    ("d_ev_power_disconnected", "Stroom losgekoppeld"),
    ("d_ev_network_available", "Netwerk beschikbaar"),
    ("d_ev_network_lost", "Netwerk weg"),
    ("d_ev_confirm", "Als %1$s gebeurt, start ARA een taak met dit doel. Doorgaan?"),
    ("d_ev_enabled", "Aan"),
];

const EV_PL: Table = &[
    ("d_ev_title", "Zdarzenia"),
    ("d_ev_note", "Gdy na tym PC coś się stanie, ARA uruchamia opisane przez Ciebie zadanie. Zdarzenia są widoczne, gdy ARA działa."),
    ("d_ev_battery_low", "Niski poziom baterii"),
    ("d_ev_power_connected", "Zasilanie podłączone"),
    ("d_ev_power_disconnected", "Zasilanie odłączone"),
    ("d_ev_network_available", "Sieć dostępna"),
    ("d_ev_network_lost", "Sieć utracona"),
    ("d_ev_confirm", "Gdy wystąpi %1$s, ARA uruchomi zadanie z tym celem. Kontynuować?"),
    ("d_ev_enabled", "Wł."),
];

const EV_PT: Table = &[
    ("d_ev_title", "Eventos"),
    ("d_ev_note", "Quando algo acontece neste PC, a ARA inicia uma tarefa que descreveu. Os eventos são vistos enquanto a ARA está a correr."),
    ("d_ev_battery_low", "Bateria fraca"),
    ("d_ev_power_connected", "Corrente ligada"),
    ("d_ev_power_disconnected", "Corrente desligada"),
    ("d_ev_network_available", "Rede disponível"),
    ("d_ev_network_lost", "Rede perdida"),
    ("d_ev_confirm", "Quando %1$s acontecer, a ARA inicia uma tarefa com este objetivo. Continuar?"),
    ("d_ev_enabled", "Ativo"),
];

const EV_RU: Table = &[
    ("d_ev_title", "События"),
    ("d_ev_note", "Когда на этом ПК что-то происходит, ARA запускает задачу, которую вы описали. События видны, пока ARA запущена."),
    ("d_ev_battery_low", "Низкий заряд"),
    ("d_ev_power_connected", "Питание подключено"),
    ("d_ev_power_disconnected", "Питание отключено"),
    ("d_ev_network_available", "Сеть доступна"),
    ("d_ev_network_lost", "Сеть потеряна"),
    ("d_ev_confirm", "Когда произойдёт «%1$s», ARA запустит задачу с этой целью. Продолжить?"),
    ("d_ev_enabled", "Вкл."),
];

const EV_SW: Table = &[
    ("d_ev_title", "Matukio"),
    ("d_ev_note", "Kitu kinapotokea kwenye PC hii, ARA huanza kazi uliyoeleza. Matukio huonekana ARA ikiwa imefunguliwa."),
    ("d_ev_battery_low", "Betri chini"),
    ("d_ev_power_connected", "Umeme umeunganishwa"),
    ("d_ev_power_disconnected", "Umeme umekatika"),
    ("d_ev_network_available", "Mtandao unapatikana"),
    ("d_ev_network_lost", "Mtandao umepotea"),
    ("d_ev_confirm", "%1$s inapotokea, ARA itaanza kazi kwa lengo hili. Endelea?"),
    ("d_ev_enabled", "Imewaka"),
];

const EV_TR: Table = &[
    ("d_ev_title", "Olaylar"),
    ("d_ev_note", "Bu bilgisayarda bir şey olduğunda ARA tarif ettiğin görevi başlatır. Olaylar ARA açıkken izlenir."),
    ("d_ev_battery_low", "Pil düşük"),
    ("d_ev_power_connected", "Güç bağlandı"),
    ("d_ev_power_disconnected", "Güç kesildi"),
    ("d_ev_network_available", "Ağ kullanılabilir"),
    ("d_ev_network_lost", "Ağ kayboldu"),
    ("d_ev_confirm", "%1$s olduğunda ARA bu hedefle bir görev başlatacak. Devam?"),
    ("d_ev_enabled", "Açık"),
];

const EV_UK: Table = &[
    ("d_ev_title", "Події"),
    ("d_ev_note", "Коли на цьому ПК щось відбувається, ARA запускає описане вами завдання. Події видно, поки ARA працює."),
    ("d_ev_battery_low", "Низький заряд"),
    ("d_ev_power_connected", "Живлення підключено"),
    ("d_ev_power_disconnected", "Живлення відключено"),
    ("d_ev_network_available", "Мережа доступна"),
    ("d_ev_network_lost", "Мережа втрачена"),
    ("d_ev_confirm", "Коли станеться «%1$s», ARA запустить завдання з цією метою. Продовжити?"),
    ("d_ev_enabled", "Увімк."),
];

const EV_UR: Table = &[
    ("d_ev_title", "واقعات"),
    ("d_ev_note", "جب اس کمپیوٹر پر کچھ ہوتا ہے تو آرا آپ کا بیان کردہ کام شروع کرتا ہے۔ واقعات آرا کے چلنے کے دوران دیکھے جاتے ہیں۔"),
    ("d_ev_battery_low", "بیٹری کم"),
    ("d_ev_power_connected", "بجلی منسلک"),
    ("d_ev_power_disconnected", "بجلی منقطع"),
    ("d_ev_network_available", "نیٹ ورک دستیاب"),
    ("d_ev_network_lost", "نیٹ ورک ختم"),
    ("d_ev_confirm", "جب %1$s ہو تو آرا اس مقصد کے ساتھ کام شروع کرے گا۔ جاری رکھیں؟"),
    ("d_ev_enabled", "فعال"),
];

const EV_VI: Table = &[
    ("d_ev_title", "Sự kiện"),
    ("d_ev_note", "Khi có điều gì đó xảy ra trên PC này, ARA bắt đầu một tác vụ bạn đã mô tả. Sự kiện được theo dõi khi ARA đang chạy."),
    ("d_ev_battery_low", "Pin yếu"),
    ("d_ev_power_connected", "Đã cắm điện"),
    ("d_ev_power_disconnected", "Đã rút điện"),
    ("d_ev_network_available", "Có mạng"),
    ("d_ev_network_lost", "Mất mạng"),
    ("d_ev_confirm", "Khi %1$s xảy ra, ARA sẽ bắt đầu một tác vụ với mục tiêu này. Tiếp tục?"),
    ("d_ev_enabled", "Bật"),
];

const EV_ZH: Table = &[
    ("d_ev_title", "事件"),
    ("d_ev_note", "当这台电脑上发生某事时，ARA 会启动你描述的任务。事件仅在 ARA 运行时被监测。"),
    ("d_ev_battery_low", "电量低"),
    ("d_ev_power_connected", "已接电源"),
    ("d_ev_power_disconnected", "已断电源"),
    ("d_ev_network_available", "网络可用"),
    ("d_ev_network_lost", "网络断开"),
    ("d_ev_confirm", "当“%1$s”发生时，ARA 将以该目标启动任务。继续吗？"),
    ("d_ev_enabled", "开启"),
];

const VOICE_AR: Table = &[
    ("d_voice_read", "اقرأ بصوت عالٍ"),
    ("d_voice_stop", "إيقاف"),
    ("d_voice_reading", "يُقرأ بصوت عالٍ بالأصوات المثبتة في ويندوز."),
    ("d_voice_unsupported", "الإخراج الصوتي غير متاح على هذا النظام."),
    ("d_voice_nothing", "لا يوجد رد لقراءته بعد."),
    ("d_voice_title", "الصوت"),
    ("d_voice_note", "قراءة الردود بصوت عالٍ تستخدم الأصوات المثبتة في ويندوز. النطق بالعربية يحتاج صوتًا عربيًا مثبتًا هناك."),
    ("d_voice_packs", "حزم الإدخال الصوتي"),
    ("d_voice_packs_note", "تُنزَّل عند الضغط على تثبيت فقط. يُفحص كل ملف ببصمة SHA-256 ويعمل دون إنترنت."),
    ("d_voice_install", "تثبيت"),
    ("d_voice_installed", "مثبّتة"),
    ("d_voice_failed", "لم يكتمل التنزيل."),
    ("d_voice_speak", "تحدّث"),
    ("d_voice_recording", "جارٍ التسجيل"),
    ("d_voice_input_missing", "الإدخال الصوتي غير مبني في هذا الإصدار بعد."),
    ("d_voice_pack_missing", "ثبّت حزمة صوت من الإعدادات ← الصوت أولًا."),
    ("d_voice_capped", "توقّف التسجيل عند خمس دقائق."),
    ("d_msg_edit", "تعديل وإعادة إرسال"),
    ("d_msg_regenerate", "إعادة التوليد"),
    ("d_msg_copied", "تم النسخ."),
    ("d_msg_archive", "أرشفة"),
    ("d_msg_unarchive", "إلغاء الأرشفة"),
    ("d_show_archived", "إظهار المؤرشف"),
];

const VOICE_BN: Table = &[
    ("d_voice_read", "জোরে পড়ুন"),
    ("d_voice_stop", "থামুন"),
    ("d_voice_reading", "উইন্ডোজে ইনস্টল করা কণ্ঠে জোরে পড়া হচ্ছে।"),
    ("d_voice_unsupported", "এই সিস্টেমে কথা বলা উপলব্ধ নেই।"),
    ("d_voice_nothing", "পড়ার মতো কোনো উত্তর এখনো নেই।"),
    ("d_voice_title", "কণ্ঠস্বর"),
    ("d_voice_note", "জোরে উত্তর পড়া উইন্ডোজে ইনস্টল করা কণ্ঠ ব্যবহার করে। আরবিতে পড়তে সেখানে আরবি কণ্ঠ ইনস্টল থাকা দরকার।"),
    ("d_voice_packs", "স্পিচ ইনপুট প্যাক"),
    ("d_voice_packs_note", "শুধু ইনস্টল চাপলে ডাউনলোড হয়। প্রতিটি ফাইল SHA-256 দিয়ে যাচাই হয় এবং ইন্টারনেট ছাড়াই কাজ করে।"),
    ("d_voice_install", "ইনস্টল"),
    ("d_voice_installed", "ইনস্টল হয়েছে"),
    ("d_voice_failed", "ডাউনলোড শেষ হয়নি।"),
    ("d_voice_speak", "বলুন"),
    ("d_voice_recording", "রেকর্ড হচ্ছে"),
    ("d_voice_input_missing", "এই বিল্ডে ভয়েস ইনপুট এখনো নেই।"),
    ("d_voice_pack_missing", "আগে সেটিংস > ভয়েস থেকে একটি ভয়েস প্যাক ইনস্টল করুন।"),
    ("d_voice_capped", "রেকর্ডিং পাঁচ মিনিটে থেমে গেছে।"),
    ("d_msg_edit", "সম্পাদনা করে আবার পাঠান"),
    ("d_msg_regenerate", "আবার তৈরি করুন"),
    ("d_msg_copied", "কপি হয়েছে।"),
    ("d_msg_archive", "সংরক্ষণাগারভুক্ত করুন"),
    ("d_msg_unarchive", "সংরক্ষণাগার থেকে ফেরান"),
    ("d_show_archived", "সংরক্ষণাগারভুক্ত দেখান"),
];

const VOICE_DE: Table = &[
    ("d_voice_read", "Vorlesen"),
    ("d_voice_stop", "Stopp"),
    ("d_voice_reading", "Wird mit den in Windows installierten Stimmen vorgelesen."),
    ("d_voice_unsupported", "Sprachausgabe ist auf diesem System nicht verfügbar."),
    ("d_voice_nothing", "Es gibt noch keine Antwort zum Vorlesen."),
    ("d_voice_title", "Stimme"),
    ("d_voice_note", "Antworten werden mit den in Windows installierten Stimmen vorgelesen. Für Arabisch muss dort eine arabische Stimme installiert sein."),
    ("d_voice_packs", "Spracheingabe-Pakete"),
    ("d_voice_packs_note", "Wird nur beim Tippen auf Installieren geladen. Jede Datei wird per SHA-256 geprüft und funktioniert offline."),
    ("d_voice_install", "Installieren"),
    ("d_voice_installed", "Installiert"),
    ("d_voice_failed", "Der Download wurde nicht fertig."),
    ("d_voice_speak", "Sprechen"),
    ("d_voice_recording", "Aufnahme läuft"),
    ("d_voice_input_missing", "Spracheingabe ist in diesem Build noch nicht enthalten."),
    ("d_voice_pack_missing", "Installiere zuerst ein Sprachpaket unter Einstellungen > Sprache."),
    ("d_voice_capped", "Die Aufnahme endete nach fünf Minuten."),
    ("d_msg_edit", "Bearbeiten und erneut senden"),
    ("d_msg_regenerate", "Neu erzeugen"),
    ("d_msg_copied", "Kopiert."),
    ("d_msg_archive", "Archivieren"),
    ("d_msg_unarchive", "Aus dem Archiv holen"),
    ("d_show_archived", "Archivierte anzeigen"),
];

const VOICE_EL: Table = &[
    ("d_voice_read", "Ανάγνωση φωναχτά"),
    ("d_voice_stop", "Διακοπή"),
    ("d_voice_reading", "Ανάγνωση με τις φωνές που είναι εγκατεστημένες στα Windows."),
    ("d_voice_unsupported", "Η εκφώνηση δεν είναι διαθέσιμη σε αυτό το σύστημα."),
    ("d_voice_nothing", "Δεν υπάρχει ακόμη απάντηση για ανάγνωση."),
    ("d_voice_title", "Φωνή"),
    ("d_voice_note", "Η ανάγνωση απαντήσεων χρησιμοποιεί τις φωνές που είναι εγκατεστημένες στα Windows. Για αραβικά χρειάζεται αραβική φωνή εγκατεστημένη εκεί."),
    ("d_voice_packs", "Πακέτα φωνητικής εισόδου"),
    ("d_voice_packs_note", "Κατεβαίνουν μόνο όταν πατήσετε Εγκατάσταση. Κάθε αρχείο ελέγχεται με SHA-256 και δουλεύει χωρίς σύνδεση."),
    ("d_voice_install", "Εγκατάσταση"),
    ("d_voice_installed", "Εγκατεστημένο"),
    ("d_voice_failed", "Η λήψη δεν ολοκληρώθηκε."),
    ("d_voice_speak", "Μίλα"),
    ("d_voice_recording", "Γίνεται εγγραφή"),
    ("d_voice_input_missing", "Η φωνητική εισαγωγή δεν υπάρχει ακόμη σε αυτή τη έκδοση."),
    ("d_voice_pack_missing", "Εγκατέστησε πρώτα ένα πακέτο φωνής από Ρυθμίσεις > Φωνή."),
    ("d_voice_capped", "Η εγγραφή σταμάτησε στα πέντε λεπτά."),
    ("d_msg_edit", "Επεξεργασία και νέα αποστολή"),
    ("d_msg_regenerate", "Νέα παραγωγή"),
    ("d_msg_copied", "Αντιγράφηκε."),
    ("d_msg_archive", "Αρχειοθέτηση"),
    ("d_msg_unarchive", "Κατάργηση αρχειοθέτησης"),
    ("d_show_archived", "Εμφάνιση αρχειοθετημένων"),
];

const VOICE_EN: Table = &[
    ("d_voice_read", "Read aloud"),
    ("d_voice_stop", "Stop"),
    ("d_voice_reading", "Reading aloud with the voices installed in Windows."),
    ("d_voice_unsupported", "Speech output isn't available on this system."),
    ("d_voice_nothing", "There is no reply to read yet."),
    ("d_voice_title", "Voice"),
    ("d_voice_note", "Reading replies aloud uses the voices installed in Windows. Arabic speech needs an Arabic voice installed there."),
    ("d_voice_packs", "Speech input packs"),
    ("d_voice_packs_note", "Downloaded only when you tap install. Each file is checked against its SHA-256 and works offline."),
    ("d_voice_install", "Install"),
    ("d_voice_installed", "Installed"),
    ("d_voice_failed", "The download didn't finish."),
    ("d_voice_speak", "Speak"),
    ("d_voice_recording", "Recording"),
    ("d_voice_input_missing", "Speech input isn't built into this build yet."),
    ("d_voice_pack_missing", "Install a voice pack in Settings > Voice first."),
    ("d_voice_capped", "Recording stopped at five minutes."),
    ("d_msg_edit", "Edit and resend"),
    ("d_msg_regenerate", "Regenerate"),
    ("d_msg_copied", "Copied."),
    ("d_msg_archive", "Archive"),
    ("d_msg_unarchive", "Unarchive"),
    ("d_show_archived", "Show archived"),
];

const VOICE_ES: Table = &[
    ("d_voice_read", "Leer en voz alta"),
    ("d_voice_stop", "Detener"),
    ("d_voice_reading", "Leyendo en voz alta con las voces instaladas en Windows."),
    ("d_voice_unsupported", "La salida de voz no está disponible en este sistema."),
    ("d_voice_nothing", "Todavía no hay una respuesta que leer."),
    ("d_voice_title", "Voz"),
    ("d_voice_note", "Leer respuestas en voz alta usa las voces instaladas en Windows. Para el árabe hace falta una voz árabe instalada allí."),
    ("d_voice_packs", "Paquetes de entrada de voz"),
    ("d_voice_packs_note", "Se descargan solo al pulsar Instalar. Cada archivo se comprueba con SHA-256 y funciona sin conexión."),
    ("d_voice_install", "Instalar"),
    ("d_voice_installed", "Instalado"),
    ("d_voice_failed", "La descarga no terminó."),
    ("d_voice_speak", "Hablar"),
    ("d_voice_recording", "Grabando"),
    ("d_voice_input_missing", "La entrada de voz aún no está en esta versión."),
    ("d_voice_pack_missing", "Instala primero un paquete de voz en Ajustes > Voz."),
    ("d_voice_capped", "La grabación se detuvo a los cinco minutos."),
    ("d_msg_edit", "Editar y reenviar"),
    ("d_msg_regenerate", "Regenerar"),
    ("d_msg_copied", "Copiado."),
    ("d_msg_archive", "Archivar"),
    ("d_msg_unarchive", "Desarchivar"),
    ("d_show_archived", "Mostrar archivados"),
];

const VOICE_FA: Table = &[
    ("d_voice_read", "بلند خواندن"),
    ("d_voice_stop", "توقف"),
    ("d_voice_reading", "با صداهای نصب‌شده در ویندوز بلند خوانده می‌شود."),
    ("d_voice_unsupported", "خواندن با صدا در این سیستم در دسترس نیست."),
    ("d_voice_nothing", "هنوز پاسخی برای خواندن نیست."),
    ("d_voice_title", "صدا"),
    ("d_voice_note", "خواندن پاسخ‌ها با صدا از صداهای نصب‌شده در ویندوز استفاده می‌کند. برای عربی باید صدای عربی در آنجا نصب باشد."),
    ("d_voice_packs", "بسته‌های ورودی گفتار"),
    ("d_voice_packs_note", "فقط با زدن نصب دانلود می‌شوند. هر فایل با SHA-256 بررسی می‌شود و بدون اینترنت کار می‌کند."),
    ("d_voice_install", "نصب"),
    ("d_voice_installed", "نصب شد"),
    ("d_voice_failed", "دانلود کامل نشد."),
    ("d_voice_speak", "صحبت"),
    ("d_voice_recording", "در حال ضبط"),
    ("d_voice_input_missing", "ورودی گفتار هنوز در این نسخه نیست."),
    ("d_voice_pack_missing", "ابتدا یک بستهٔ صدا را از تنظیمات ← صدا نصب کنید."),
    ("d_voice_capped", "ضبط در پنج دقیقه متوقف شد."),
    ("d_msg_edit", "ویرایش و ارسال دوباره"),
    ("d_msg_regenerate", "تولید دوباره"),
    ("d_msg_copied", "کپی شد."),
    ("d_msg_archive", "بایگانی"),
    ("d_msg_unarchive", "خارج کردن از بایگانی"),
    ("d_show_archived", "نمایش بایگانی‌شده‌ها"),
];

const VOICE_FR: Table = &[
    ("d_voice_read", "Lire à voix haute"),
    ("d_voice_stop", "Arrêter"),
    ("d_voice_reading", "Lecture avec les voix installées dans Windows."),
    ("d_voice_unsupported", "La lecture audio n'est pas disponible sur ce système."),
    ("d_voice_nothing", "Il n'y a pas encore de réponse à lire."),
    ("d_voice_title", "Voix"),
    ("d_voice_note", "La lecture des réponses utilise les voix installées dans Windows. Pour l'arabe, une voix arabe doit y être installée."),
    ("d_voice_packs", "Paquets de saisie vocale"),
    ("d_voice_packs_note", "Téléchargés seulement quand vous appuyez sur Installer. Chaque fichier est vérifié par SHA-256 et fonctionne hors ligne."),
    ("d_voice_install", "Installer"),
    ("d_voice_installed", "Installé"),
    ("d_voice_failed", "Le téléchargement ne s'est pas terminé."),
    ("d_voice_speak", "Parler"),
    ("d_voice_recording", "Enregistrement"),
    ("d_voice_input_missing", "La saisie vocale n'est pas encore dans cette version."),
    ("d_voice_pack_missing", "Installe d'abord un paquet vocal dans Réglages > Voix."),
    ("d_voice_capped", "L'enregistrement s'est arrêté à cinq minutes."),
    ("d_msg_edit", "Modifier et renvoyer"),
    ("d_msg_regenerate", "Régénérer"),
    ("d_msg_copied", "Copié."),
    ("d_msg_archive", "Archiver"),
    ("d_msg_unarchive", "Désarchiver"),
    ("d_show_archived", "Afficher les archivés"),
];

const VOICE_HI: Table = &[
    ("d_voice_read", "ज़ोर से पढ़ें"),
    ("d_voice_stop", "रोकें"),
    ("d_voice_reading", "Windows में इंस्टॉल आवाज़ों से ज़ोर से पढ़ा जा रहा है।"),
    ("d_voice_unsupported", "इस सिस्टम पर आवाज़ में पढ़ना उपलब्ध नहीं है।"),
    ("d_voice_nothing", "अभी पढ़ने के लिए कोई जवाब नहीं है।"),
    ("d_voice_title", "आवाज़"),
    ("d_voice_note", "ज़ोर से जवाब पढ़ना Windows में इंस्टॉल आवाज़ों का उपयोग करता है। अरबी के लिए वहाँ अरबी आवाज़ इंस्टॉल होनी चाहिए।"),
    ("d_voice_packs", "स्पीच इनपुट पैक"),
    ("d_voice_packs_note", "इंस्टॉल दबाने पर ही डाउनलोड होते हैं। हर फ़ाइल SHA-256 से जाँची जाती है और बिना इंटरनेट काम करती है।"),
    ("d_voice_install", "इंस्टॉल"),
    ("d_voice_installed", "इंस्टॉल है"),
    ("d_voice_failed", "डाउनलोड पूरा नहीं हुआ।"),
    ("d_voice_speak", "बोलें"),
    ("d_voice_recording", "रिकॉर्ड हो रहा है"),
    ("d_voice_input_missing", "इस बिल्ड में वॉइस इनपुट अभी नहीं है।"),
    ("d_voice_pack_missing", "पहले सेटिंग्स > आवाज़ में जाकर वॉइस पैक इंस्टॉल करें।"),
    ("d_voice_capped", "रिकॉर्डिंग पाँच मिनट पर रुक गई।"),
    ("d_msg_edit", "संपादित करें और फिर भेजें"),
    ("d_msg_regenerate", "फिर से बनाएँ"),
    ("d_msg_copied", "कॉपी हो गया।"),
    ("d_msg_archive", "संग्रह करें"),
    ("d_msg_unarchive", "संग्रह से निकालें"),
    ("d_show_archived", "संग्रहीत दिखाएँ"),
];

const VOICE_ID: Table = &[
    ("d_voice_read", "Bacakan"),
    ("d_voice_stop", "Berhenti"),
    ("d_voice_reading", "Dibacakan dengan suara yang terpasang di Windows."),
    ("d_voice_unsupported", "Keluaran suara tidak tersedia di sistem ini."),
    ("d_voice_nothing", "Belum ada balasan untuk dibacakan."),
    ("d_voice_title", "Suara"),
    ("d_voice_note", "Membacakan balasan memakai suara yang terpasang di Windows. Untuk bahasa Arab perlu suara Arab terpasang di sana."),
    ("d_voice_packs", "Pak input suara"),
    ("d_voice_packs_note", "Diunduh hanya saat Anda menekan pasang. Setiap file diperiksa dengan SHA-256 dan bekerja tanpa internet."),
    ("d_voice_install", "Pasang"),
    ("d_voice_installed", "Terpasang"),
    ("d_voice_failed", "Unduhan tidak selesai."),
    ("d_voice_speak", "Bicara"),
    ("d_voice_recording", "Merekam"),
    ("d_voice_input_missing", "Input suara belum ada di versi ini."),
    ("d_voice_pack_missing", "Pasang paket suara di Pengaturan > Suara dulu."),
    ("d_voice_capped", "Rekaman berhenti di menit kelima."),
    ("d_msg_edit", "Edit lalu kirim ulang"),
    ("d_msg_regenerate", "Buat ulang"),
    ("d_msg_copied", "Disalin."),
    ("d_msg_archive", "Arsipkan"),
    ("d_msg_unarchive", "Batal arsip"),
    ("d_show_archived", "Tampilkan yang diarsipkan"),
];

const VOICE_IT: Table = &[
    ("d_voice_read", "Leggi ad alta voce"),
    ("d_voice_stop", "Ferma"),
    ("d_voice_reading", "Lettura con le voci installate in Windows."),
    ("d_voice_unsupported", "L'uscita vocale non è disponibile su questo sistema."),
    ("d_voice_nothing", "Non c'è ancora una risposta da leggere."),
    ("d_voice_title", "Voce"),
    ("d_voice_note", "La lettura delle risposte usa le voci installate in Windows. Per l'arabo serve una voce araba installata lì."),
    ("d_voice_packs", "Pacchetti di input vocale"),
    ("d_voice_packs_note", "Scaricati solo quando tocchi Installa. Ogni file è verificato con SHA-256 e funziona offline."),
    ("d_voice_install", "Installa"),
    ("d_voice_installed", "Installato"),
    ("d_voice_failed", "Il download non è terminato."),
    ("d_voice_speak", "Parla"),
    ("d_voice_recording", "Registrazione"),
    ("d_voice_input_missing", "L'input vocale non è ancora in questa versione."),
    ("d_voice_pack_missing", "Installa prima un pacchetto voce in Impostazioni > Voce."),
    ("d_voice_capped", "La registrazione si è fermata a cinque minuti."),
    ("d_msg_edit", "Modifica e invia di nuovo"),
    ("d_msg_regenerate", "Rigenera"),
    ("d_msg_copied", "Copiato."),
    ("d_msg_archive", "Archivia"),
    ("d_msg_unarchive", "Ripristina"),
    ("d_show_archived", "Mostra archiviati"),
];

const VOICE_JA: Table = &[
    ("d_voice_read", "読み上げ"),
    ("d_voice_stop", "停止"),
    ("d_voice_reading", "Windows にインストールされた音声で読み上げています。"),
    ("d_voice_unsupported", "このシステムでは読み上げを利用できません。"),
    ("d_voice_nothing", "まだ読み上げる返信がありません。"),
    ("d_voice_title", "音声"),
    ("d_voice_note", "返信の読み上げには Windows にインストールされた音声を使います。アラビア語を読むには、そこにアラビア語の音声が必要です。"),
    ("d_voice_packs", "音声入力パック"),
    ("d_voice_packs_note", "インストールを押したときだけダウンロードします。各ファイルは SHA-256 で検証され、オフラインで動作します。"),
    ("d_voice_install", "インストール"),
    ("d_voice_installed", "インストール済み"),
    ("d_voice_failed", "ダウンロードが完了しませんでした。"),
    ("d_voice_speak", "話す"),
    ("d_voice_recording", "録音中"),
    ("d_voice_input_missing", "このビルドには音声入力がまだ含まれていません。"),
    ("d_voice_pack_missing", "先に設定 > 音声で音声パックをインストールしてください。"),
    ("d_voice_capped", "録音は5分で停止しました。"),
    ("d_msg_edit", "編集して再送信"),
    ("d_msg_regenerate", "再生成"),
    ("d_msg_copied", "コピーしました。"),
    ("d_msg_archive", "アーカイブ"),
    ("d_msg_unarchive", "アーカイブ解除"),
    ("d_show_archived", "アーカイブを表示"),
];

const VOICE_KO: Table = &[
    ("d_voice_read", "소리 내어 읽기"),
    ("d_voice_stop", "중지"),
    ("d_voice_reading", "Windows에 설치된 음성으로 읽고 있습니다."),
    ("d_voice_unsupported", "이 시스템에서는 음성 출력을 사용할 수 없습니다."),
    ("d_voice_nothing", "아직 읽을 답변이 없습니다."),
    ("d_voice_title", "음성"),
    ("d_voice_note", "답변 읽기는 Windows에 설치된 음성을 사용합니다. 아랍어를 읽으려면 거기에 아랍어 음성이 설치되어 있어야 합니다."),
    ("d_voice_packs", "음성 입력 팩"),
    ("d_voice_packs_note", "설치를 누를 때만 내려받습니다. 각 파일은 SHA-256으로 확인되며 인터넷 없이 작동합니다."),
    ("d_voice_install", "설치"),
    ("d_voice_installed", "설치됨"),
    ("d_voice_failed", "다운로드가 끝나지 않았습니다."),
    ("d_voice_speak", "말하기"),
    ("d_voice_recording", "녹음 중"),
    ("d_voice_input_missing", "이 빌드에는 음성 입력이 아직 없습니다."),
    ("d_voice_pack_missing", "먼저 설정 > 음성에서 음성 팩을 설치하세요."),
    ("d_voice_capped", "녹음이 5분에서 멈췄습니다."),
    ("d_msg_edit", "편집 후 다시 보내기"),
    ("d_msg_regenerate", "다시 생성"),
    ("d_msg_copied", "복사했습니다."),
    ("d_msg_archive", "보관"),
    ("d_msg_unarchive", "보관 해제"),
    ("d_show_archived", "보관된 항목 표시"),
];

const VOICE_MS: Table = &[
    ("d_voice_read", "Baca dengan kuat"),
    ("d_voice_stop", "Hentikan"),
    ("d_voice_reading", "Dibaca dengan suara yang dipasang dalam Windows."),
    ("d_voice_unsupported", "Output suara tidak tersedia pada sistem ini."),
    ("d_voice_nothing", "Belum ada balasan untuk dibaca."),
    ("d_voice_title", "Suara"),
    ("d_voice_note", "Membaca balasan menggunakan suara yang dipasang dalam Windows. Untuk bahasa Arab, suara Arab perlu dipasang di sana."),
    ("d_voice_packs", "Pek input suara"),
    ("d_voice_packs_note", "Dimuat turun hanya apabila anda tekan pasang. Setiap fail disahkan dengan SHA-256 dan berfungsi tanpa internet."),
    ("d_voice_install", "Pasang"),
    ("d_voice_installed", "Dipasang"),
    ("d_voice_failed", "Muat turun tidak selesai."),
    ("d_voice_speak", "Bercakap"),
    ("d_voice_recording", "Merakam"),
    ("d_voice_input_missing", "Input suara belum ada dalam binaan ini."),
    ("d_voice_pack_missing", "Pasang pek suara di Tetapan > Suara dahulu."),
    ("d_voice_capped", "Rakaman berhenti pada lima minit."),
    ("d_msg_edit", "Sunting dan hantar semula"),
    ("d_msg_regenerate", "Jana semula"),
    ("d_msg_copied", "Disalin."),
    ("d_msg_archive", "Arkib"),
    ("d_msg_unarchive", "Nyaharkib"),
    ("d_show_archived", "Tunjuk yang diarkibkan"),
];

const VOICE_NL: Table = &[
    ("d_voice_read", "Hardop voorlezen"),
    ("d_voice_stop", "Stop"),
    ("d_voice_reading", "Wordt voorgelezen met de stemmen die in Windows zijn geïnstalleerd."),
    ("d_voice_unsupported", "Spraakuitvoer is niet beschikbaar op dit systeem."),
    ("d_voice_nothing", "Er is nog geen antwoord om voor te lezen."),
    ("d_voice_title", "Stem"),
    ("d_voice_note", "Antwoorden worden voorgelezen met de stemmen die in Windows zijn geïnstalleerd. Voor Arabisch moet daar een Arabische stem zijn geïnstalleerd."),
    ("d_voice_packs", "Pakketten voor spraakinvoer"),
    ("d_voice_packs_note", "Worden alleen gedownload als je op Installeren tikt. Elk bestand wordt met SHA-256 gecontroleerd en werkt offline."),
    ("d_voice_install", "Installeren"),
    ("d_voice_installed", "Geïnstalleerd"),
    ("d_voice_failed", "De download is niet afgerond."),
    ("d_voice_speak", "Spreken"),
    ("d_voice_recording", "Opnemen"),
    ("d_voice_input_missing", "Spraakinvoer zit nog niet in deze build."),
    ("d_voice_pack_missing", "Installeer eerst een spraakpakket in Instellingen > Spraak."),
    ("d_voice_capped", "De opname stopte na vijf minuten."),
    ("d_msg_edit", "Bewerken en opnieuw versturen"),
    ("d_msg_regenerate", "Opnieuw genereren"),
    ("d_msg_copied", "Gekopieerd."),
    ("d_msg_archive", "Archiveren"),
    ("d_msg_unarchive", "Uit archief halen"),
    ("d_show_archived", "Gearchiveerde tonen"),
];

const VOICE_PL: Table = &[
    ("d_voice_read", "Czytaj na głos"),
    ("d_voice_stop", "Zatrzymaj"),
    ("d_voice_reading", "Czytanie głosami zainstalowanymi w Windows."),
    ("d_voice_unsupported", "Wymowa nie jest dostępna w tym systemie."),
    ("d_voice_nothing", "Nie ma jeszcze odpowiedzi do przeczytania."),
    ("d_voice_title", "Głos"),
    ("d_voice_note", "Czytanie odpowiedzi używa głosów zainstalowanych w Windows. Do arabskiego potrzebny jest tam zainstalowany głos arabski."),
    ("d_voice_packs", "Pakiety wprowadzania mowy"),
    ("d_voice_packs_note", "Pobierane tylko po naciśnięciu Zainstaluj. Każdy plik jest sprawdzany przez SHA-256 i działa bez internetu."),
    ("d_voice_install", "Zainstaluj"),
    ("d_voice_installed", "Zainstalowano"),
    ("d_voice_failed", "Pobieranie nie zakończyło się."),
    ("d_voice_speak", "Mów"),
    ("d_voice_recording", "Nagrywanie"),
    ("d_voice_input_missing", "Wprowadzanie mowy nie jest jeszcze w tej wersji."),
    ("d_voice_pack_missing", "Najpierw zainstaluj pakiet mowy w Ustawienia > Mowa."),
    ("d_voice_capped", "Nagrywanie zatrzymało się po pięciu minutach."),
    ("d_msg_edit", "Edytuj i wyślij ponownie"),
    ("d_msg_regenerate", "Wygeneruj ponownie"),
    ("d_msg_copied", "Skopiowano."),
    ("d_msg_archive", "Archiwizuj"),
    ("d_msg_unarchive", "Przywróć z archiwum"),
    ("d_show_archived", "Pokaż zarchiwizowane"),
];

const VOICE_PT: Table = &[
    ("d_voice_read", "Ler em voz alta"),
    ("d_voice_stop", "Parar"),
    ("d_voice_reading", "A ler com as vozes instaladas no Windows."),
    ("d_voice_unsupported", "A saída de voz não está disponível neste sistema."),
    ("d_voice_nothing", "Ainda não há resposta para ler."),
    ("d_voice_title", "Voz"),
    ("d_voice_note", "Ler respostas em voz alta usa as vozes instaladas no Windows. Para árabe é preciso uma voz árabe instalada lá."),
    ("d_voice_packs", "Pacotes de entrada de voz"),
    ("d_voice_packs_note", "Descarregados só quando toca em Instalar. Cada ficheiro é verificado por SHA-256 e funciona sem internet."),
    ("d_voice_install", "Instalar"),
    ("d_voice_installed", "Instalado"),
    ("d_voice_failed", "O download não terminou."),
    ("d_voice_speak", "Falar"),
    ("d_voice_recording", "A gravar"),
    ("d_voice_input_missing", "A entrada de voz ainda não está nesta versão."),
    ("d_voice_pack_missing", "Instala primeiro um pacote de voz em Configurações > Voz."),
    ("d_voice_capped", "A gravação parou aos cinco minutos."),
    ("d_msg_edit", "Editar e reenviar"),
    ("d_msg_regenerate", "Regenerar"),
    ("d_msg_copied", "Copiado."),
    ("d_msg_archive", "Arquivar"),
    ("d_msg_unarchive", "Desarquivar"),
    ("d_show_archived", "Mostrar arquivados"),
];

const VOICE_RU: Table = &[
    ("d_voice_read", "Прочитать вслух"),
    ("d_voice_stop", "Стоп"),
    ("d_voice_reading", "Чтение голосами, установленными в Windows."),
    ("d_voice_unsupported", "Озвучивание недоступно в этой системе."),
    ("d_voice_nothing", "Ответа для чтения пока нет."),
    ("d_voice_title", "Голос"),
    ("d_voice_note", "Чтение ответов использует голоса, установленные в Windows. Для арабского там нужен установленный арабский голос."),
    ("d_voice_packs", "Пакеты распознавания речи"),
    ("d_voice_packs_note", "Скачиваются только при нажатии «Установить». Каждый файл проверяется по SHA-256 и работает без интернета."),
    ("d_voice_install", "Установить"),
    ("d_voice_installed", "Установлено"),
    ("d_voice_failed", "Загрузка не завершилась."),
    ("d_voice_speak", "Говорить"),
    ("d_voice_recording", "Идёт запись"),
    ("d_voice_input_missing", "Голосовой ввод ещё не в этой сборке."),
    ("d_voice_pack_missing", "Сначала установи голосовой пакет в Настройки > Голос."),
    ("d_voice_capped", "Запись остановилась на пяти минутах."),
    ("d_msg_edit", "Изменить и отправить снова"),
    ("d_msg_regenerate", "Сгенерировать заново"),
    ("d_msg_copied", "Скопировано."),
    ("d_msg_archive", "В архив"),
    ("d_msg_unarchive", "Вернуть из архива"),
    ("d_show_archived", "Показать архив"),
];

const VOICE_SW: Table = &[
    ("d_voice_read", "Soma kwa sauti"),
    ("d_voice_stop", "Acha"),
    ("d_voice_reading", "Inasomwa kwa sauti zilizosakinishwa kwenye Windows."),
    ("d_voice_unsupported", "Sauti haipatikani kwenye mfumo huu."),
    ("d_voice_nothing", "Hakuna jibu la kusoma bado."),
    ("d_voice_title", "Sauti"),
    ("d_voice_note", "Kusoma majibu kwa sauti hutumia sauti zilizosakinishwa kwenye Windows. Kwa Kiarabu, sauti ya Kiarabu inahitaji kusakinishwa hapo."),
    ("d_voice_packs", "Pakiti za uingizaji wa sauti"),
    ("d_voice_packs_note", "Hupakuliwa tu unapogusa sakinisha. Kila faili hukaguliwa kwa SHA-256 na hufanya kazi bila mtandao."),
    ("d_voice_install", "Sakinisha"),
    ("d_voice_installed", "Imesakinishwa"),
    ("d_voice_failed", "Upakuaji haukukamilika."),
    ("d_voice_speak", "Zungumza"),
    ("d_voice_recording", "Inarekodi"),
    ("d_voice_input_missing", "Uingizaji wa sauti haupo kwenye toleo hili bado."),
    ("d_voice_pack_missing", "Sakinisha kifurushi cha sauti kwenye Mipangilio > Sauti kwanza."),
    ("d_voice_capped", "Urekodi umesimama dakika tano."),
    ("d_msg_edit", "Hariri na tuma tena"),
    ("d_msg_regenerate", "Tengeneza upya"),
    ("d_msg_copied", "Imenakiliwa."),
    ("d_msg_archive", "Hifadhi kwenye kumbukumbu"),
    ("d_msg_unarchive", "Ondoa kwenye kumbukumbu"),
    ("d_show_archived", "Onyesha zilizohifadhiwa"),
];

const VOICE_TR: Table = &[
    ("d_voice_read", "Sesli oku"),
    ("d_voice_stop", "Durdur"),
    ("d_voice_reading", "Windows'ta yüklü seslerle sesli okunuyor."),
    ("d_voice_unsupported", "Bu sistemde sesli okuma kullanılamıyor."),
    ("d_voice_nothing", "Henüz okunacak bir yanıt yok."),
    ("d_voice_title", "Ses"),
    ("d_voice_note", "Yanıtları sesli okuma, Windows'ta yüklü sesleri kullanır. Arapça için orada Arapça bir sesin yüklü olması gerekir."),
    ("d_voice_packs", "Konuşma girişi paketleri"),
    ("d_voice_packs_note", "Yalnızca Yükle'ye dokunduğunuzda indirilir. Her dosya SHA-256 ile doğrulanır ve çevrimdışı çalışır."),
    ("d_voice_install", "Yükle"),
    ("d_voice_installed", "Yüklü"),
    ("d_voice_failed", "İndirme tamamlanmadı."),
    ("d_voice_speak", "Konuş"),
    ("d_voice_recording", "Kaydediliyor"),
    ("d_voice_input_missing", "Sesli giriş henüz bu sürümde yok."),
    ("d_voice_pack_missing", "Önce Ayarlar > Ses bölümünden bir ses paketi kur."),
    ("d_voice_capped", "Kayıt beş dakikada durdu."),
    ("d_msg_edit", "Düzenle ve yeniden gönder"),
    ("d_msg_regenerate", "Yeniden oluştur"),
    ("d_msg_copied", "Kopyalandı."),
    ("d_msg_archive", "Arşivle"),
    ("d_msg_unarchive", "Arşivden çıkar"),
    ("d_show_archived", "Arşivlenenleri göster"),
];

const VOICE_UK: Table = &[
    ("d_voice_read", "Прочитати вголос"),
    ("d_voice_stop", "Стоп"),
    ("d_voice_reading", "Читання голосами, встановленими у Windows."),
    ("d_voice_unsupported", "Озвучення недоступне в цій системі."),
    ("d_voice_nothing", "Відповіді для читання ще немає."),
    ("d_voice_title", "Голос"),
    ("d_voice_note", "Читання відповідей використовує голоси, встановлені у Windows. Для арабської там потрібен встановлений арабський голос."),
    ("d_voice_packs", "Пакети розпізнавання мовлення"),
    ("d_voice_packs_note", "Завантажуються лише після натискання «Встановити». Кожен файл перевіряється за SHA-256 і працює без інтернету."),
    ("d_voice_install", "Встановити"),
    ("d_voice_installed", "Встановлено"),
    ("d_voice_failed", "Завантаження не завершилося."),
    ("d_voice_speak", "Говорити"),
    ("d_voice_recording", "Триває запис"),
    ("d_voice_input_missing", "Голосового введення ще немає в цій збірці."),
    ("d_voice_pack_missing", "Спершу встанови голосовий пакет у Налаштування > Голос."),
    ("d_voice_capped", "Запис зупинився на п'яти хвилинах."),
    ("d_msg_edit", "Змінити й надіслати знову"),
    ("d_msg_regenerate", "Згенерувати знову"),
    ("d_msg_copied", "Скопійовано."),
    ("d_msg_archive", "В архів"),
    ("d_msg_unarchive", "Повернути з архіву"),
    ("d_show_archived", "Показати архів"),
];

const VOICE_UR: Table = &[
    ("d_voice_read", "بلند آواز میں پڑھیں"),
    ("d_voice_stop", "رکیں"),
    ("d_voice_reading", "ونڈوز میں نصب آوازوں کے ساتھ بلند آواز میں پڑھا جا رہا ہے۔"),
    ("d_voice_unsupported", "اس سسٹم پر آواز میں پڑھنا دستیاب نہیں۔"),
    ("d_voice_nothing", "ابھی پڑھنے کے لیے کوئی جواب نہیں۔"),
    ("d_voice_title", "آواز"),
    ("d_voice_note", "جوابات بلند آواز میں پڑھنا ونڈوز میں نصب آوازوں سے ہوتا ہے۔ عربی کے لیے وہاں عربی آواز نصب ہونی چاہیے۔"),
    ("d_voice_packs", "تقریر ان پٹ پیک"),
    ("d_voice_packs_note", "صرف انسٹال دبانے پر ڈاؤن لوڈ ہوتے ہیں۔ ہر فائل SHA-256 سے جانچی جاتی ہے اور انٹرنیٹ کے بغیر کام کرتی ہے۔"),
    ("d_voice_install", "انسٹال"),
    ("d_voice_installed", "انسٹال شدہ"),
    ("d_voice_failed", "ڈاؤن لوڈ مکمل نہیں ہوا۔"),
    ("d_voice_speak", "بولیں"),
    ("d_voice_recording", "ریکارڈ ہو رہا ہے"),
    ("d_voice_input_missing", "اس بلڈ میں صوتی ان پٹ ابھی نہیں ہے۔"),
    ("d_voice_pack_missing", "پہلے ترتیبات > آواز میں جا کر وائس پیک انسٹال کریں۔"),
    ("d_voice_capped", "ریکارڈنگ پانچ منٹ پر رک گئی۔"),
    ("d_msg_edit", "ترمیم کر کے دوبارہ بھیجیں"),
    ("d_msg_regenerate", "دوبارہ بنائیں"),
    ("d_msg_copied", "نقل ہو گیا۔"),
    ("d_msg_archive", "محفوظ کریں"),
    ("d_msg_unarchive", "محفوظات سے واپس"),
    ("d_show_archived", "محفوظ شدہ دکھائیں"),
];

const VOICE_VI: Table = &[
    ("d_voice_read", "Đọc to"),
    ("d_voice_stop", "Dừng"),
    ("d_voice_reading", "Đang đọc bằng giọng có sẵn trong Windows."),
    ("d_voice_unsupported", "Tính năng đọc thành tiếng không có trên hệ thống này."),
    ("d_voice_nothing", "Chưa có câu trả lời để đọc."),
    ("d_voice_title", "Giọng nói"),
    ("d_voice_note", "Đọc to câu trả lời dùng giọng đã cài trong Windows. Muốn đọc tiếng Ả Rập cần cài giọng Ả Rập ở đó."),
    ("d_voice_packs", "Gói nhập giọng nói"),
    ("d_voice_packs_note", "Chỉ tải khi bạn nhấn cài đặt. Mỗi tệp được kiểm tra bằng SHA-256 và hoạt động khi không có mạng."),
    ("d_voice_install", "Cài đặt"),
    ("d_voice_installed", "Đã cài"),
    ("d_voice_failed", "Tải xuống chưa xong."),
    ("d_voice_speak", "Nói"),
    ("d_voice_recording", "Đang ghi âm"),
    ("d_voice_input_missing", "Bản dựng này chưa có nhập giọng nói."),
    ("d_voice_pack_missing", "Hãy cài gói giọng nói trong Cài đặt > Giọng nói trước."),
    ("d_voice_capped", "Bản ghi đã dừng ở phút thứ năm."),
    ("d_msg_edit", "Sửa và gửi lại"),
    ("d_msg_regenerate", "Tạo lại"),
    ("d_msg_copied", "Đã sao chép."),
    ("d_msg_archive", "Lưu trữ"),
    ("d_msg_unarchive", "Bỏ lưu trữ"),
    ("d_show_archived", "Hiện mục đã lưu trữ"),
];

const VOICE_ZH: Table = &[
    ("d_voice_read", "朗读"),
    ("d_voice_stop", "停止"),
    ("d_voice_reading", "正在使用 Windows 中已安装的语音朗读。"),
    ("d_voice_unsupported", "此系统不支持语音朗读。"),
    ("d_voice_nothing", "还没有可朗读的回复。"),
    ("d_voice_title", "语音"),
    ("d_voice_note", "朗读回复使用 Windows 中已安装的语音。朗读阿拉伯语需要在其中安装阿拉伯语语音。"),
    ("d_voice_packs", "语音输入包"),
    ("d_voice_packs_note", "仅在你点击安装时下载。每个文件都会用 SHA-256 校验，并可在离线状态下使用。"),
    ("d_voice_install", "安装"),
    ("d_voice_installed", "已安装"),
    ("d_voice_failed", "下载未完成。"),
    ("d_voice_speak", "说话"),
    ("d_voice_recording", "正在录音"),
    ("d_voice_input_missing", "此版本还没有语音输入。"),
    ("d_voice_pack_missing", "请先在设置 > 语音中安装语音包。"),
    ("d_voice_capped", "录音在五分钟时停止。"),
    ("d_msg_edit", "编辑并重新发送"),
    ("d_msg_regenerate", "重新生成"),
    ("d_msg_copied", "已复制。"),
    ("d_msg_archive", "归档"),
    ("d_msg_unarchive", "取消归档"),
    ("d_show_archived", "显示已归档"),
];
const VOICE_TABLES: &[(&str, Table)] = &[
    ("ar", VOICE_AR),
    ("bn", VOICE_BN),
    ("de", VOICE_DE),
    ("el", VOICE_EL),
    ("en", VOICE_EN),
    ("es", VOICE_ES),
    ("fa", VOICE_FA),
    ("fr", VOICE_FR),
    ("hi", VOICE_HI),
    ("id", VOICE_ID),
    ("it", VOICE_IT),
    ("ja", VOICE_JA),
    ("ko", VOICE_KO),
    ("ms", VOICE_MS),
    ("nl", VOICE_NL),
    ("pl", VOICE_PL),
    ("pt", VOICE_PT),
    ("ru", VOICE_RU),
    ("sw", VOICE_SW),
    ("tr", VOICE_TR),
    ("uk", VOICE_UK),
    ("ur", VOICE_UR),
    ("vi", VOICE_VI),
    ("zh", VOICE_ZH),
];

const TOOLS_AR: Table = &[
    ("d_tools_title", "أدوات محلية"),
    ("d_tool_calc", "آلة حاسبة"),
    ("d_tool_units", "تحويل وحدات"),
    ("d_tool_date", "حساب التاريخ"),
    ("d_tool_text", "إحصائيات النص"),
    ("d_tool_expr", "التعبير الحسابي"),
    ("d_tool_value", "القيمة"),
    ("d_tool_date_field", "التاريخ بصيغة YYYY-MM-DD"),
    ("d_tool_text_field", "النص"),
    ("d_tool_from_unit", "من وحدة (مثل كم)"),
    ("d_tool_to_unit", "إلى وحدة (مثل م)"),
    ("d_tool_date_hint", "يعرض يوم الأسبوع. استخدم YYYY-MM-DD."),
    ("d_tool_run", "تشغيل الأداة"),
];

const TOOLS_BN: Table = &[
    ("d_tools_title", "স্থানীয় সরঞ্জাম"),
    ("d_tool_calc", "ক্যালকুলেটর"),
    ("d_tool_units", "একক রূপান্তর"),
    ("d_tool_date", "তারিখ গণনা"),
    ("d_tool_text", "পাঠ্য পরিসংখ্যান"),
    ("d_tool_expr", "গাণিতিক অভিব্যক্তি"),
    ("d_tool_value", "মান"),
    ("d_tool_date_field", "তারিখ YYYY-MM-DD"),
    ("d_tool_text_field", "পাঠ্য"),
    ("d_tool_from_unit", "থেকে একক (যেমন কিমি)"),
    ("d_tool_to_unit", "প্রতি একক (যেমন মি)"),
    ("d_tool_date_hint", "সপ্তাহের দিন দেখায়। YYYY-MM-DD ব্যবহার করুন।"),
    ("d_tool_run", "স্থানীয় সরঞ্জাম চালান"),
];

const TOOLS_DE: Table = &[
    ("d_tools_title", "Lokale Werkzeuge"),
    ("d_tool_calc", "Rechner"),
    ("d_tool_units", "Einheiten umrechnen"),
    ("d_tool_date", "Datumsrechnung"),
    ("d_tool_text", "Textstatistik"),
    ("d_tool_expr", "Rechenausdruck"),
    ("d_tool_value", "Wert"),
    ("d_tool_date_field", "Datum YYYY-MM-DD"),
    ("d_tool_text_field", "Text"),
    ("d_tool_from_unit", "Von Einheit (z. B. km)"),
    ("d_tool_to_unit", "Nach Einheit (z. B. m)"),
    ("d_tool_date_hint", "Zeigt den Wochentag. Format YYYY-MM-DD."),
    ("d_tool_run", "Lokales Werkzeug ausführen"),
];

const TOOLS_EL: Table = &[
    ("d_tools_title", "Τοπικά εργαλεία"),
    ("d_tool_calc", "Αριθμομηχανή"),
    ("d_tool_units", "Μετατροπή μονάδων"),
    ("d_tool_date", "Υπολογισμός ημερομηνίας"),
    ("d_tool_text", "Στατιστικά κειμένου"),
    ("d_tool_expr", "Μαθηματική παράσταση"),
    ("d_tool_value", "Τιμή"),
    ("d_tool_date_field", "Ημερομηνία YYYY-MM-DD"),
    ("d_tool_text_field", "Κείμενο"),
    ("d_tool_from_unit", "Από μονάδα (π.χ. km)"),
    ("d_tool_to_unit", "Σε μονάδα (π.χ. m)"),
    ("d_tool_date_hint", "Δείχνει την ημέρα της εβδομάδας. Χρήση YYYY-MM-DD."),
    ("d_tool_run", "Εκτέλεση τοπικού εργαλείου"),
];

const TOOLS_EN: Table = &[
    ("d_tools_title", "Local tools"),
    ("d_tool_calc", "Calculator"),
    ("d_tool_units", "Unit conversion"),
    ("d_tool_date", "Date calculation"),
    ("d_tool_text", "Text statistics"),
    ("d_tool_expr", "Expression"),
    ("d_tool_value", "Value"),
    ("d_tool_date_field", "Date YYYY-MM-DD"),
    ("d_tool_text_field", "Text"),
    ("d_tool_from_unit", "From unit (e.g. km)"),
    ("d_tool_to_unit", "To unit (e.g. m)"),
    ("d_tool_date_hint", "Shows weekday. Use YYYY-MM-DD."),
    ("d_tool_run", "Run local tool"),
];

const TOOLS_ES: Table = &[
    ("d_tools_title", "Herramientas locales"),
    ("d_tool_calc", "Calculadora"),
    ("d_tool_units", "Conversión de unidades"),
    ("d_tool_date", "Cálculo de fechas"),
    ("d_tool_text", "Estadísticas de texto"),
    ("d_tool_expr", "Expresión"),
    ("d_tool_value", "Valor"),
    ("d_tool_date_field", "Fecha YYYY-MM-DD"),
    ("d_tool_text_field", "Texto"),
    ("d_tool_from_unit", "De unidad (p. ej. km)"),
    ("d_tool_to_unit", "A unidad (p. ej. m)"),
    ("d_tool_date_hint", "Muestra el día de la semana. Usa YYYY-MM-DD."),
    ("d_tool_run", "Ejecutar herramienta local"),
];

const TOOLS_FA: Table = &[
    ("d_tools_title", "ابزارهای محلی"),
    ("d_tool_calc", "ماشین حساب"),
    ("d_tool_units", "تبدیل واحد"),
    ("d_tool_date", "محاسبه تاریخ"),
    ("d_tool_text", "آمار متن"),
    ("d_tool_expr", "عبارت محاسباتی"),
    ("d_tool_value", "مقدار"),
    ("d_tool_date_field", "تاریخ YYYY-MM-DD"),
    ("d_tool_text_field", "متن"),
    ("d_tool_from_unit", "از واحد (مثلاً کیلومتر)"),
    ("d_tool_to_unit", "به واحد (مثلاً متر)"),
    ("d_tool_date_hint", "روز هفته را نشان می‌دهد. از YYYY-MM-DD استفاده کنید."),
    ("d_tool_run", "اجرای ابزار محلی"),
];

const TOOLS_FR: Table = &[
    ("d_tools_title", "Outils locaux"),
    ("d_tool_calc", "Calculatrice"),
    ("d_tool_units", "Conversion d’unités"),
    ("d_tool_date", "Calcul de date"),
    ("d_tool_text", "Statistiques de texte"),
    ("d_tool_expr", "Expression"),
    ("d_tool_value", "Valeur"),
    ("d_tool_date_field", "Date YYYY-MM-DD"),
    ("d_tool_text_field", "Texte"),
    ("d_tool_from_unit", "Unité de départ (ex. km)"),
    ("d_tool_to_unit", "Unité d’arrivée (ex. m)"),
    ("d_tool_date_hint", "Affiche le jour de la semaine. Format YYYY-MM-DD."),
    ("d_tool_run", "Exécuter l’outil local"),
];

const TOOLS_HI: Table = &[
    ("d_tools_title", "स्थानीय टूल"),
    ("d_tool_calc", "कैलकुलेटर"),
    ("d_tool_units", "इकाई रूपांतरण"),
    ("d_tool_date", "तिथि गणना"),
    ("d_tool_text", "पाठ आँकड़े"),
    ("d_tool_expr", "गणितीय व्यंजक"),
    ("d_tool_value", "मान"),
    ("d_tool_date_field", "तिथि YYYY-MM-DD"),
    ("d_tool_text_field", "पाठ"),
    ("d_tool_from_unit", "से इकाई (जैसे किमी)"),
    ("d_tool_to_unit", "में इकाई (जैसे मी)"),
    ("d_tool_date_hint", "सप्ताह का दिन दिखाता है। YYYY-MM-DD लिखें।"),
    ("d_tool_run", "स्थानीय टूल चलाएँ"),
];

const TOOLS_ID: Table = &[
    ("d_tools_title", "Alat lokal"),
    ("d_tool_calc", "Kalkulator"),
    ("d_tool_units", "Konversi satuan"),
    ("d_tool_date", "Hitung tanggal"),
    ("d_tool_text", "Statistik teks"),
    ("d_tool_expr", "Ekspresi"),
    ("d_tool_value", "Nilai"),
    ("d_tool_date_field", "Tanggal YYYY-MM-DD"),
    ("d_tool_text_field", "Teks"),
    ("d_tool_from_unit", "Dari satuan (mis. km)"),
    ("d_tool_to_unit", "Ke satuan (mis. m)"),
    ("d_tool_date_hint", "Menampilkan hari dalam pekan. Pakai YYYY-MM-DD."),
    ("d_tool_run", "Jalankan alat lokal"),
];

const TOOLS_IT: Table = &[
    ("d_tools_title", "Strumenti locali"),
    ("d_tool_calc", "Calcolatrice"),
    ("d_tool_units", "Conversione di unità"),
    ("d_tool_date", "Calcolo della data"),
    ("d_tool_text", "Statistiche del testo"),
    ("d_tool_expr", "Espressione"),
    ("d_tool_value", "Valore"),
    ("d_tool_date_field", "Data YYYY-MM-DD"),
    ("d_tool_text_field", "Testo"),
    ("d_tool_from_unit", "Da unità (es. km)"),
    ("d_tool_to_unit", "A unità (es. m)"),
    ("d_tool_date_hint", "Mostra il giorno della settimana. Usa YYYY-MM-DD."),
    ("d_tool_run", "Esegui strumento locale"),
];

const TOOLS_JA: Table = &[
    ("d_tools_title", "ローカルツール"),
    ("d_tool_calc", "電卓"),
    ("d_tool_units", "単位変換"),
    ("d_tool_date", "日付計算"),
    ("d_tool_text", "テキスト統計"),
    ("d_tool_expr", "計算式"),
    ("d_tool_value", "値"),
    ("d_tool_date_field", "日付 YYYY-MM-DD"),
    ("d_tool_text_field", "テキスト"),
    ("d_tool_from_unit", "変換前の単位（例: km）"),
    ("d_tool_to_unit", "変換後の単位（例: m）"),
    ("d_tool_date_hint", "曜日を表示します。YYYY-MM-DD で入力。"),
    ("d_tool_run", "ローカルツールを実行"),
];

const TOOLS_KO: Table = &[
    ("d_tools_title", "로컬 도구"),
    ("d_tool_calc", "계산기"),
    ("d_tool_units", "단위 변환"),
    ("d_tool_date", "날짜 계산"),
    ("d_tool_text", "텍스트 통계"),
    ("d_tool_expr", "계산식"),
    ("d_tool_value", "값"),
    ("d_tool_date_field", "날짜 YYYY-MM-DD"),
    ("d_tool_text_field", "텍스트"),
    ("d_tool_from_unit", "변환 전 단위 (예: km)"),
    ("d_tool_to_unit", "변환 후 단위 (예: m)"),
    ("d_tool_date_hint", "요일을 표시합니다. YYYY-MM-DD 형식."),
    ("d_tool_run", "로컬 도구 실행"),
];

const TOOLS_MS: Table = &[
    ("d_tools_title", "Alat setempat"),
    ("d_tool_calc", "Kalkulator"),
    ("d_tool_units", "Penukaran unit"),
    ("d_tool_date", "Pengiraan tarikh"),
    ("d_tool_text", "Statistik teks"),
    ("d_tool_expr", "Ungkapan"),
    ("d_tool_value", "Nilai"),
    ("d_tool_date_field", "Tarikh YYYY-MM-DD"),
    ("d_tool_text_field", "Teks"),
    ("d_tool_from_unit", "Daripada unit (cth. km)"),
    ("d_tool_to_unit", "Kepada unit (cth. m)"),
    ("d_tool_date_hint", "Menunjukkan hari dalam minggu. Guna YYYY-MM-DD."),
    ("d_tool_run", "Jalankan alat setempat"),
];

const TOOLS_NL: Table = &[
    ("d_tools_title", "Lokale hulpmiddelen"),
    ("d_tool_calc", "Rekenmachine"),
    ("d_tool_units", "Eenheden omrekenen"),
    ("d_tool_date", "Datumberekening"),
    ("d_tool_text", "Tekststatistiek"),
    ("d_tool_expr", "Rekenuitdrukking"),
    ("d_tool_value", "Waarde"),
    ("d_tool_date_field", "Datum YYYY-MM-DD"),
    ("d_tool_text_field", "Tekst"),
    ("d_tool_from_unit", "Van eenheid (bijv. km)"),
    ("d_tool_to_unit", "Naar eenheid (bijv. m)"),
    ("d_tool_date_hint", "Toont de weekdag. Gebruik YYYY-MM-DD."),
    ("d_tool_run", "Lokaal hulpmiddel uitvoeren"),
];

const TOOLS_PL: Table = &[
    ("d_tools_title", "Narzędzia lokalne"),
    ("d_tool_calc", "Kalkulator"),
    ("d_tool_units", "Przeliczanie jednostek"),
    ("d_tool_date", "Obliczanie daty"),
    ("d_tool_text", "Statystyki tekstu"),
    ("d_tool_expr", "Wyrażenie"),
    ("d_tool_value", "Wartość"),
    ("d_tool_date_field", "Data YYYY-MM-DD"),
    ("d_tool_text_field", "Tekst"),
    ("d_tool_from_unit", "Z jednostki (np. km)"),
    ("d_tool_to_unit", "Na jednostkę (np. m)"),
    ("d_tool_date_hint", "Pokazuje dzień tygodnia. Użyj YYYY-MM-DD."),
    ("d_tool_run", "Uruchom narzędzie lokalne"),
];

const TOOLS_PT: Table = &[
    ("d_tools_title", "Ferramentas locais"),
    ("d_tool_calc", "Calculadora"),
    ("d_tool_units", "Conversão de unidades"),
    ("d_tool_date", "Cálculo de data"),
    ("d_tool_text", "Estatísticas de texto"),
    ("d_tool_expr", "Expressão"),
    ("d_tool_value", "Valor"),
    ("d_tool_date_field", "Data YYYY-MM-DD"),
    ("d_tool_text_field", "Texto"),
    ("d_tool_from_unit", "De unidade (ex. km)"),
    ("d_tool_to_unit", "Para unidade (ex. m)"),
    ("d_tool_date_hint", "Mostra o dia da semana. Use YYYY-MM-DD."),
    ("d_tool_run", "Executar ferramenta local"),
];

const TOOLS_RU: Table = &[
    ("d_tools_title", "Локальные инструменты"),
    ("d_tool_calc", "Калькулятор"),
    ("d_tool_units", "Перевод единиц"),
    ("d_tool_date", "Расчёт даты"),
    ("d_tool_text", "Статистика текста"),
    ("d_tool_expr", "Выражение"),
    ("d_tool_value", "Значение"),
    ("d_tool_date_field", "Дата YYYY-MM-DD"),
    ("d_tool_text_field", "Текст"),
    ("d_tool_from_unit", "Из единицы (например, км)"),
    ("d_tool_to_unit", "В единицу (например, м)"),
    ("d_tool_date_hint", "Показывает день недели. Формат YYYY-MM-DD."),
    ("d_tool_run", "Запустить инструмент"),
];

const TOOLS_SW: Table = &[
    ("d_tools_title", "Zana za ndani"),
    ("d_tool_calc", "Kikokotoo"),
    ("d_tool_units", "Ubadilishaji vipimo"),
    ("d_tool_date", "Hesabu ya tarehe"),
    ("d_tool_text", "Takwimu za maandishi"),
    ("d_tool_expr", "Usemi"),
    ("d_tool_value", "Thamani"),
    ("d_tool_date_field", "Tarehe YYYY-MM-DD"),
    ("d_tool_text_field", "Maandishi"),
    ("d_tool_from_unit", "Kutoka kipimo (mf. km)"),
    ("d_tool_to_unit", "Hadi kipimo (mf. m)"),
    ("d_tool_date_hint", "Huonyesha siku ya wiki. Tumia YYYY-MM-DD."),
    ("d_tool_run", "Endesha zana ya ndani"),
];

const TOOLS_TR: Table = &[
    ("d_tools_title", "Yerel araçlar"),
    ("d_tool_calc", "Hesap makinesi"),
    ("d_tool_units", "Birim dönüştürme"),
    ("d_tool_date", "Tarih hesaplama"),
    ("d_tool_text", "Metin istatistikleri"),
    ("d_tool_expr", "İfade"),
    ("d_tool_value", "Değer"),
    ("d_tool_date_field", "Tarih YYYY-MM-DD"),
    ("d_tool_text_field", "Metin"),
    ("d_tool_from_unit", "Kaynak birim (örn. km)"),
    ("d_tool_to_unit", "Hedef birim (örn. m)"),
    ("d_tool_date_hint", "Haftanın gününü gösterir. YYYY-MM-DD kullanın."),
    ("d_tool_run", "Yerel aracı çalıştır"),
];

const TOOLS_UK: Table = &[
    ("d_tools_title", "Локальні інструменти"),
    ("d_tool_calc", "Калькулятор"),
    ("d_tool_units", "Перетворення одиниць"),
    ("d_tool_date", "Обчислення дати"),
    ("d_tool_text", "Статистика тексту"),
    ("d_tool_expr", "Вираз"),
    ("d_tool_value", "Значення"),
    ("d_tool_date_field", "Дата YYYY-MM-DD"),
    ("d_tool_text_field", "Текст"),
    ("d_tool_from_unit", "З одиниці (напр. км)"),
    ("d_tool_to_unit", "В одиницю (напр. м)"),
    ("d_tool_date_hint", "Показує день тижня. Формат YYYY-MM-DD."),
    ("d_tool_run", "Запустити інструмент"),
];

const TOOLS_UR: Table = &[
    ("d_tools_title", "مقامی اوزار"),
    ("d_tool_calc", "کیلکولیٹر"),
    ("d_tool_units", "اکائی کی تبدیلی"),
    ("d_tool_date", "تاریخ کا حساب"),
    ("d_tool_text", "متن کے اعداد و شمار"),
    ("d_tool_expr", "حساب کی عبارت"),
    ("d_tool_value", "قدر"),
    ("d_tool_date_field", "تاریخ YYYY-MM-DD"),
    ("d_tool_text_field", "متن"),
    ("d_tool_from_unit", "سے اکائی (مثلاً کلومیٹر)"),
    ("d_tool_to_unit", "میں اکائی (مثلاً میٹر)"),
    ("d_tool_date_hint", "ہفتے کا دن دکھاتا ہے۔ YYYY-MM-DD لکھیں۔"),
    ("d_tool_run", "مقامی اوزار چلائیں"),
];

const TOOLS_VI: Table = &[
    ("d_tools_title", "Công cụ cục bộ"),
    ("d_tool_calc", "Máy tính"),
    ("d_tool_units", "Đổi đơn vị"),
    ("d_tool_date", "Tính ngày"),
    ("d_tool_text", "Thống kê văn bản"),
    ("d_tool_expr", "Biểu thức"),
    ("d_tool_value", "Giá trị"),
    ("d_tool_date_field", "Ngày YYYY-MM-DD"),
    ("d_tool_text_field", "Văn bản"),
    ("d_tool_from_unit", "Từ đơn vị (ví dụ km)"),
    ("d_tool_to_unit", "Sang đơn vị (ví dụ m)"),
    ("d_tool_date_hint", "Hiện thứ trong tuần. Dùng YYYY-MM-DD."),
    ("d_tool_run", "Chạy công cụ cục bộ"),
];

const TOOLS_ZH: Table = &[
    ("d_tools_title", "本地工具"),
    ("d_tool_calc", "计算器"),
    ("d_tool_units", "单位换算"),
    ("d_tool_date", "日期计算"),
    ("d_tool_text", "文本统计"),
    ("d_tool_expr", "表达式"),
    ("d_tool_value", "数值"),
    ("d_tool_date_field", "日期 YYYY-MM-DD"),
    ("d_tool_text_field", "文本"),
    ("d_tool_from_unit", "原单位（如 km）"),
    ("d_tool_to_unit", "目标单位（如 m）"),
    ("d_tool_date_hint", "显示星期几。请用 YYYY-MM-DD。"),
    ("d_tool_run", "运行本地工具"),
];

const SK_AR: Table = &[
    ("d_skills_intro", "أدوات محلية بحتة فقط. إجراءات أندرويد والمهارات المستوردة والتراخيص وأدوات الخدمات غير متاحة بعد على ويندوز."),
];

const SK_BN: Table = &[
    ("d_skills_intro", "শুধু স্থানীয় বিশুদ্ধ সরঞ্জাম। অ্যান্ড্রয়েড হোস্ট অ্যাকশন, আমদানি করা দক্ষতা, লাইসেন্স ও সেবা-সরঞ্জাম এখনো উইন্ডোজে নেই।"),
];

const SK_DE: Table = &[
    ("d_skills_intro", "Nur lokale, reine Werkzeuge. Android-Host-Aktionen, importierte Fähigkeiten, Lizenzen und Dienst-Werkzeuge gibt es unter Windows noch nicht."),
];

const SK_EL: Table = &[
    ("d_skills_intro", "Μόνο τοπικά, καθαρά εργαλεία. Οι ενέργειες υπολογιστή Android, οι εισαγόμενες δεξιότητες, οι άδειες και τα εργαλεία υπηρεσιών δεν είναι ακόμη διαθέσιμα στα Windows."),
];

const SK_EN: Table = &[
    ("d_skills_intro", "Local pure tools only. Android host actions, imported skills, licenses and service tools are not yet available on Windows."),
];

const SK_ES: Table = &[
    ("d_skills_intro", "Solo herramientas locales puras. Las acciones de host de Android, las habilidades importadas, las licencias y las herramientas de servicios aún no están disponibles en Windows."),
];

const SK_FA: Table = &[
    ("d_skills_intro", "فقط ابزارهای محلی ساده. اقدام‌های میزبان اندروید، مهارت‌های واردشده، مجوزها و ابزارهای خدماتی هنوز در ویندوز در دسترس نیستند."),
];

const SK_FR: Table = &[
    ("d_skills_intro", "Outils locaux simples uniquement. Les actions hôte Android, les compétences importées, les licences et les outils de service ne sont pas encore disponibles sous Windows."),
];

const SK_HI: Table = &[
    ("d_skills_intro", "केवल स्थानीय सरल टूल। Android होस्ट कार्रवाइयाँ, आयात किए कौशल, लाइसेंस और सेवा टूल अभी Windows पर उपलब्ध नहीं हैं।"),
];

const SK_ID: Table = &[
    ("d_skills_intro", "Hanya alat lokal murni. Aksi host Android, keahlian impor, lisensi, dan alat layanan belum tersedia di Windows."),
];

const SK_IT: Table = &[
    ("d_skills_intro", "Solo strumenti locali semplici. Le azioni host Android, le abilità importate, le licenze e gli strumenti di servizio non sono ancora disponibili su Windows."),
];

const SK_JA: Table = &[
    ("d_skills_intro", "ローカルの純粋なツールのみです。Android のホスト操作、インポートしたスキル、ライセンス、サービスツールは Windows ではまだ使えません。"),
];

const SK_KO: Table = &[
    ("d_skills_intro", "로컬 순수 도구만 제공합니다. Android 호스트 동작, 가져온 스킬, 라이선스, 서비스 도구는 아직 Windows에서 사용할 수 없습니다."),
];

const SK_MS: Table = &[
    ("d_skills_intro", "Alat setempat tulen sahaja. Tindakan hos Android, kemahiran diimport, lesen dan alat perkhidmatan belum tersedia di Windows."),
];

const SK_NL: Table = &[
    ("d_skills_intro", "Alleen lokale, pure hulpmiddelen. Android-hostacties, geïmporteerde vaardigheden, licenties en servicehulpmiddelen zijn nog niet beschikbaar op Windows."),
];

const SK_PL: Table = &[
    ("d_skills_intro", "Tylko lokalne, czyste narzędzia. Akcje hosta Androida, zaimportowane umiejętności, licencje i narzędzia usługowe nie są jeszcze dostępne w systemie Windows."),
];

const SK_PT: Table = &[
    ("d_skills_intro", "Apenas ferramentas locais simples. Ações de host do Android, habilidades importadas, licenças e ferramentas de serviço ainda não estão disponíveis no Windows."),
];

const SK_RU: Table = &[
    ("d_skills_intro", "Только локальные простые инструменты. Действия хоста Android, импортированные навыки, лицензии и сервисные инструменты пока недоступны в Windows."),
];

const SK_SW: Table = &[
    ("d_skills_intro", "Zana za ndani za kawaida pekee. Vitendo vya mwenyeji wa Android, ujuzi ulioingizwa, leseni na zana za huduma bado hazipatikani kwenye Windows."),
];

const SK_TR: Table = &[
    ("d_skills_intro", "Yalnızca yerel, saf araçlar. Android ana makine eylemleri, içe aktarılan beceriler, lisanslar ve hizmet araçları Windows'ta henüz yok."),
];

const SK_UK: Table = &[
    ("d_skills_intro", "Лише локальні прості інструменти. Дії хоста Android, імпортовані навички, ліцензії та сервісні інструменти ще недоступні у Windows."),
];

const SK_UR: Table = &[
    ("d_skills_intro", "صرف مقامی سادہ اوزار۔ اینڈرائیڈ ہوسٹ کارروائیاں، درآمد شدہ مہارتیں، لائسنس اور سروس ٹولز ابھی ونڈوز پر دستیاب نہیں ہیں۔"),
];

const SK_VI: Table = &[
    ("d_skills_intro", "Chỉ có công cụ cục bộ thuần. Hành động máy chủ Android, kỹ năng nhập, giấy phép và công cụ dịch vụ chưa có trên Windows."),
];

const SK_ZH: Table = &[
    ("d_skills_intro", "仅限本地纯工具。Android 主机操作、导入的技能、许可证和服务工具在 Windows 上暂不可用。"),
];

const TERM_AR: Table = &[
    ("d_term_title", "الطرفية"),
    ("d_term_note", "طرفية للقراءة فقط: عشرة أوامر تقرأ الملفات داخل مجلد آرا الخاص. لا يشغّل أي شيء هنا برنامجًا ولا يتصل بالشبكة."),
    ("d_term_run", "تشغيل"),
    ("d_term_hint", "اكتب أمرًا (جرّب help)"),
    ("d_term_confirm_title", "تشغيل هذا داخل مجلد العمل؟"),
    ("d_term_no_undo", "أوامر الكتابة تغيّر ملفات في هذا المجلد ولا يوجد تراجع."),
];

const TERM_BN: Table = &[
    ("d_term_title", "টার্মিনাল"),
    ("d_term_note", "শুধু পড়ার টার্মিনাল: দশটি কমান্ড যা আরার নিজের ফোল্ডারের ফাইল পড়ে। এখানে কোনো প্রোগ্রাম চলে না, নেটওয়ার্কেও যায় না।"),
    ("d_term_run", "চালান"),
    ("d_term_hint", "একটি কমান্ড লিখুন (help চেষ্টা করুন)"),
    ("d_term_confirm_title", "ওয়ার্কস্পেস ফোল্ডারে এটি চালাবেন?"),
    ("d_term_no_undo", "লেখার কমান্ড এই ফোল্ডারের ফাইল বদলায়, ফেরানোর উপায় নেই।"),
];

const TERM_DE: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Ein Terminal nur zum Lesen: zehn Befehle, die Dateien in ARAs eigenem Ordner lesen. Hier startet nichts ein Programm und nichts geht ins Netz."),
    ("d_term_run", "Ausführen"),
    ("d_term_hint", "Befehl eingeben (help zeigt die Liste)"),
    ("d_term_confirm_title", "Im Arbeitsordner ausführen?"),
    ("d_term_no_undo", "Schreibbefehle ändern Dateien in diesem Ordner, und es gibt kein Rückgängig."),
];

const TERM_EL: Table = &[
    ("d_term_title", "Τερματικό"),
    ("d_term_note", "Τερματικό μόνο για ανάγνωση: δέκα εντολές που διαβάζουν αρχεία στον φάκελο του ARA. Εδώ δεν ξεκινά πρόγραμμα και δεν αγγίζει το δίκτυο."),
    ("d_term_run", "Εκτέλεση"),
    ("d_term_hint", "Γράψτε μια εντολή (δοκιμάστε help)"),
    ("d_term_confirm_title", "Εκτέλεση στον φάκελο εργασίας;"),
    ("d_term_no_undo", "Οι εντολές εγγραφής αλλάζουν αρχεία σε αυτόν τον φάκελο και δεν υπάρχει αναίρεση."),
];

const TERM_EN: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "A read-only terminal: ten commands that read files inside ARA's own folder. Nothing here starts a program or reaches the network."),
    ("d_term_run", "Run"),
    ("d_term_hint", "Type a command (try help)"),
    ("d_term_confirm_title", "Run this in the workspace folder?"),
    ("d_term_no_undo", "Write commands change files in this folder, and there is no undo."),
];

const TERM_ES: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Una terminal de solo lectura: diez comandos que leen archivos dentro de la carpeta propia de ARA. Aquí nada inicia un programa ni llega a la red."),
    ("d_term_run", "Ejecutar"),
    ("d_term_hint", "Escribe un comando (prueba help)"),
    ("d_term_confirm_title", "¿Ejecutar esto en la carpeta de trabajo?"),
    ("d_term_no_undo", "Los comandos de escritura cambian archivos en esta carpeta y no hay deshacer."),
];

const TERM_FA: Table = &[
    ("d_term_title", "ترمینال"),
    ("d_term_note", "ترمینالی فقط برای خواندن: ده فرمان که فایل‌های داخل پوشه خود آرا را می‌خوانند. اینجا هیچ برنامه‌ای اجرا نمی‌شود و به شبکه وصل نمی‌شود."),
    ("d_term_run", "اجرا"),
    ("d_term_hint", "یک فرمان بنویسید (help را امتحان کنید)"),
    ("d_term_confirm_title", "این را در پوشه کاری اجرا کنم؟"),
    ("d_term_no_undo", "فرمان‌های نوشتن فایل‌های این پوشه را تغییر می‌دهند و بازگشتی وجود ندارد."),
];

const TERM_FR: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Un terminal en lecture seule : dix commandes qui lisent des fichiers dans le dossier propre à ARA. Rien ici ne lance un programme ni ne touche au réseau."),
    ("d_term_run", "Exécuter"),
    ("d_term_hint", "Tapez une commande (essayez help)"),
    ("d_term_confirm_title", "Exécuter dans le dossier de travail ?"),
    ("d_term_no_undo", "Les commandes d'écriture modifient des fichiers dans ce dossier, et il n'y a pas d'annulation."),
];

const TERM_HI: Table = &[
    ("d_term_title", "टर्मिनल"),
    ("d_term_note", "सिर्फ़ पढ़ने वाला टर्मिनल: दस कमांड जो ARA के अपने फ़ोल्डर की फ़ाइलें पढ़ते हैं। यहाँ कोई प्रोग्राम नहीं चलता और नेटवर्क तक नहीं पहुँचता।"),
    ("d_term_run", "चलाएँ"),
    ("d_term_hint", "कमांड लिखें (help आज़माएँ)"),
    ("d_term_confirm_title", "इसे वर्कस्पेस फ़ोल्डर में चलाएँ?"),
    ("d_term_no_undo", "लिखने वाले कमांड इस फ़ोल्डर की फ़ाइलें बदलते हैं, और इन्हें वापस नहीं किया जा सकता।"),
];

const TERM_ID: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Terminal hanya-baca: sepuluh perintah yang membaca berkas di dalam folder ARA sendiri. Tidak ada program yang dijalankan dan tidak ada akses jaringan."),
    ("d_term_run", "Jalankan"),
    ("d_term_hint", "Ketik perintah (coba help)"),
    ("d_term_confirm_title", "Jalankan ini di folder kerja?"),
    ("d_term_no_undo", "Perintah tulis mengubah berkas di folder ini, dan tidak ada pembatalan."),
];

const TERM_IT: Table = &[
    ("d_term_title", "Terminale"),
    ("d_term_note", "Un terminale in sola lettura: dieci comandi che leggono file nella cartella di ARA. Qui nulla avvia un programma né tocca la rete."),
    ("d_term_run", "Esegui"),
    ("d_term_hint", "Scrivi un comando (prova help)"),
    ("d_term_confirm_title", "Eseguire nella cartella di lavoro?"),
    ("d_term_no_undo", "I comandi di scrittura cambiano file in questa cartella e non c'è annullamento."),
];

const TERM_JA: Table = &[
    ("d_term_title", "ターミナル"),
    ("d_term_note", "読み取り専用のターミナルです。ARA 自身のフォルダー内のファイルを読む 10 個のコマンドだけで、プログラムの起動もネットワーク接続もありません。"),
    ("d_term_run", "実行"),
    ("d_term_hint", "コマンドを入力（help を試す）"),
    ("d_term_confirm_title", "ワークスペースフォルダーで実行しますか？"),
    ("d_term_no_undo", "書き込みコマンドはこのフォルダーのファイルを変更し、元に戻せません。"),
];

const TERM_KO: Table = &[
    ("d_term_title", "터미널"),
    ("d_term_note", "읽기 전용 터미널입니다. ARA 자체 폴더의 파일을 읽는 명령 10개만 있으며 프로그램 실행이나 네트워크 접속은 없습니다."),
    ("d_term_run", "실행"),
    ("d_term_hint", "명령을 입력하세요 (help 시도)"),
    ("d_term_confirm_title", "작업 폴더에서 실행할까요?"),
    ("d_term_no_undo", "쓰기 명령은 이 폴더의 파일을 바꾸며 되돌릴 수 없습니다."),
];

const TERM_MS: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Terminal baca sahaja: sepuluh arahan yang membaca fail dalam folder ARA sendiri. Tiada program dijalankan dan tiada akses rangkaian."),
    ("d_term_run", "Jalankan"),
    ("d_term_hint", "Taip arahan (cuba help)"),
    ("d_term_confirm_title", "Jalankan ini dalam folder kerja?"),
    ("d_term_no_undo", "Arahan tulis mengubah fail dalam folder ini, dan tiada pembatalan."),
];

const TERM_NL: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Een terminal die alleen leest: tien commando's die bestanden in ARA's eigen map lezen. Hier start niets een programma en niets gaat naar het netwerk."),
    ("d_term_run", "Uitvoeren"),
    ("d_term_hint", "Typ een commando (probeer help)"),
    ("d_term_confirm_title", "Dit uitvoeren in de werkmap?"),
    ("d_term_no_undo", "Schrijfcommando's wijzigen bestanden in deze map en er is geen ongedaan maken."),
];

const TERM_PL: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Terminal tylko do odczytu: dziesięć poleceń czytających pliki w folderze ARA. Nic tu nie uruchamia programu i nie sięga do sieci."),
    ("d_term_run", "Uruchom"),
    ("d_term_hint", "Wpisz polecenie (spróbuj help)"),
    ("d_term_confirm_title", "Uruchomić to w folderze roboczym?"),
    ("d_term_no_undo", "Polecenia zapisu zmieniają pliki w tym folderze i nie można ich cofnąć."),
];

const TERM_PT: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Um terminal só de leitura: dez comandos que leem ficheiros na pasta do próprio ARA. Aqui nada inicia um programa nem chega à rede."),
    ("d_term_run", "Executar"),
    ("d_term_hint", "Escreva um comando (experimente help)"),
    ("d_term_confirm_title", "Executar isto na pasta de trabalho?"),
    ("d_term_no_undo", "Os comandos de escrita alteram ficheiros nesta pasta e não há anular."),
];

const TERM_RU: Table = &[
    ("d_term_title", "Терминал"),
    ("d_term_note", "Терминал только для чтения: десять команд, читающих файлы в собственной папке ARA. Здесь ничего не запускает программу и не выходит в сеть."),
    ("d_term_run", "Выполнить"),
    ("d_term_hint", "Введите команду (попробуйте help)"),
    ("d_term_confirm_title", "Выполнить это в рабочей папке?"),
    ("d_term_no_undo", "Команды записи меняют файлы в этой папке, и отменить их нельзя."),
];

const TERM_SW: Table = &[
    ("d_term_title", "Terminali"),
    ("d_term_note", "Terminali ya kusoma tu: amri kumi zinazosoma faili ndani ya folda ya ARA yenyewe. Hakuna programu inayoanzishwa na hakuna mtandao."),
    ("d_term_run", "Endesha"),
    ("d_term_hint", "Andika amri (jaribu help)"),
    ("d_term_confirm_title", "Endesha hii kwenye folda ya kazi?"),
    ("d_term_no_undo", "Amri za kuandika hubadilisha faili kwenye folda hii, na hakuna kurejesha."),
];

const TERM_TR: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Yalnızca okuma terminali: ARA'nın kendi klasöründeki dosyaları okuyan on komut. Burada hiçbir program başlamaz ve ağa çıkılmaz."),
    ("d_term_run", "Çalıştır"),
    ("d_term_hint", "Bir komut yazın (help deneyin)"),
    ("d_term_confirm_title", "Bunu çalışma klasöründe çalıştır?"),
    ("d_term_no_undo", "Yazma komutları bu klasördeki dosyaları değiştirir ve geri alınamaz."),
];

const TERM_UK: Table = &[
    ("d_term_title", "Термінал"),
    ("d_term_note", "Термінал лише для читання: десять команд, що читають файли у власній теці ARA. Тут нічого не запускає програму й не виходить у мережу."),
    ("d_term_run", "Виконати"),
    ("d_term_hint", "Введіть команду (спробуйте help)"),
    ("d_term_confirm_title", "Виконати це в робочій теці?"),
    ("d_term_no_undo", "Команди запису змінюють файли в цій теці, і скасувати їх не можна."),
];

const TERM_UR: Table = &[
    ("d_term_title", "ٹرمینل"),
    ("d_term_note", "صرف پڑھنے والا ٹرمینل: دس کمانڈز جو آرا کے اپنے فولڈر کی فائلیں پڑھتی ہیں۔ یہاں کوئی پروگرام نہیں چلتا اور نہ نیٹ ورک تک پہنچتا ہے۔"),
    ("d_term_run", "چلائیں"),
    ("d_term_hint", "کمانڈ لکھیں (help آزمائیں)"),
    ("d_term_confirm_title", "اسے ورک اسپیس فولڈر میں چلائیں؟"),
    ("d_term_no_undo", "لکھنے والی کمانڈز اس فولڈر کی فائلیں بدلتی ہیں اور واپس نہیں ہو سکتیں۔"),
];

const TERM_VI: Table = &[
    ("d_term_title", "Terminal"),
    ("d_term_note", "Terminal chỉ đọc: mười lệnh đọc tệp trong thư mục riêng của ARA. Không có chương trình nào chạy và không truy cập mạng."),
    ("d_term_run", "Chạy"),
    ("d_term_hint", "Nhập lệnh (thử help)"),
    ("d_term_confirm_title", "Chạy lệnh này trong thư mục làm việc?"),
    ("d_term_no_undo", "Lệnh ghi thay đổi tệp trong thư mục này và không thể hoàn tác."),
];

const TERM_ZH: Table = &[
    ("d_term_title", "终端"),
    ("d_term_note", "只读终端：十个命令，读取 ARA 自己文件夹里的文件。这里不会启动任何程序，也不会访问网络。"),
    ("d_term_run", "运行"),
    ("d_term_hint", "输入命令（试试 help）"),
    ("d_term_confirm_title", "在工作文件夹中运行？"),
    ("d_term_no_undo", "写入命令会更改此文件夹中的文件，且无法撤销。"),
];

const TOOLS_TABLES: &[(&str, Table)] = &[
    ("ar", TOOLS_AR),
    ("bn", TOOLS_BN),
    ("de", TOOLS_DE),
    ("el", TOOLS_EL),
    ("en", TOOLS_EN),
    ("es", TOOLS_ES),
    ("fa", TOOLS_FA),
    ("fr", TOOLS_FR),
    ("hi", TOOLS_HI),
    ("id", TOOLS_ID),
    ("it", TOOLS_IT),
    ("ja", TOOLS_JA),
    ("ko", TOOLS_KO),
    ("ms", TOOLS_MS),
    ("nl", TOOLS_NL),
    ("pl", TOOLS_PL),
    ("pt", TOOLS_PT),
    ("ru", TOOLS_RU),
    ("sw", TOOLS_SW),
    ("tr", TOOLS_TR),
    ("uk", TOOLS_UK),
    ("ur", TOOLS_UR),
    ("vi", TOOLS_VI),
    ("zh", TOOLS_ZH),
];

const SK_TABLES: &[(&str, Table)] = &[
    ("ar", SK_AR),
    ("bn", SK_BN),
    ("de", SK_DE),
    ("el", SK_EL),
    ("en", SK_EN),
    ("es", SK_ES),
    ("fa", SK_FA),
    ("fr", SK_FR),
    ("hi", SK_HI),
    ("id", SK_ID),
    ("it", SK_IT),
    ("ja", SK_JA),
    ("ko", SK_KO),
    ("ms", SK_MS),
    ("nl", SK_NL),
    ("pl", SK_PL),
    ("pt", SK_PT),
    ("ru", SK_RU),
    ("sw", SK_SW),
    ("tr", SK_TR),
    ("uk", SK_UK),
    ("ur", SK_UR),
    ("vi", SK_VI),
    ("zh", SK_ZH),
];

const TERM_TABLES: &[(&str, Table)] = &[
    ("ar", TERM_AR),
    ("bn", TERM_BN),
    ("de", TERM_DE),
    ("el", TERM_EL),
    ("en", TERM_EN),
    ("es", TERM_ES),
    ("fa", TERM_FA),
    ("fr", TERM_FR),
    ("hi", TERM_HI),
    ("id", TERM_ID),
    ("it", TERM_IT),
    ("ja", TERM_JA),
    ("ko", TERM_KO),
    ("ms", TERM_MS),
    ("nl", TERM_NL),
    ("pl", TERM_PL),
    ("pt", TERM_PT),
    ("ru", TERM_RU),
    ("sw", TERM_SW),
    ("tr", TERM_TR),
    ("uk", TERM_UK),
    ("ur", TERM_UR),
    ("vi", TERM_VI),
    ("zh", TERM_ZH),
];
const EV_TABLES: &[(&str, Table)] = &[
    ("ar", EV_AR),
    ("bn", EV_BN),
    ("de", EV_DE),
    ("el", EV_EL),
    ("en", EV_EN),
    ("es", EV_ES),
    ("fa", EV_FA),
    ("fr", EV_FR),
    ("hi", EV_HI),
    ("id", EV_ID),
    ("it", EV_IT),
    ("ja", EV_JA),
    ("ko", EV_KO),
    ("ms", EV_MS),
    ("nl", EV_NL),
    ("pl", EV_PL),
    ("pt", EV_PT),
    ("ru", EV_RU),
    ("sw", EV_SW),
    ("tr", EV_TR),
    ("uk", EV_UK),
    ("ur", EV_UR),
    ("vi", EV_VI),
    ("zh", EV_ZH),
];

const STORE_TABLES: &[(&str, Table)] = &[
    ("bn", STORE_BN),
    ("el", STORE_EL),
    ("fa", STORE_FA),
    ("hi", STORE_HI),
    ("id", STORE_ID),
    ("ja", STORE_JA),
    ("ko", STORE_KO),
    ("ms", STORE_MS),
    ("sw", STORE_SW),
    ("ur", STORE_UR),
    ("vi", STORE_VI),
    ("zh", STORE_ZH),
    ("ar", STORE_AR),
    ("de", STORE_DE),
    ("en", STORE_EN),
    ("es", STORE_ES),
    ("fr", STORE_FR),
    ("it", STORE_IT),
    ("nl", STORE_NL),
    ("pl", STORE_PL),
    ("pt", STORE_PT),
    ("ru", STORE_RU),
    ("tr", STORE_TR),
    ("uk", STORE_UK),
];

const HUB_TABLES: &[(&str, Table)] = &[
    ("en", HUB_EN),
    ("ar", HUB_AR),
    ("bn", HUB_BN),
    ("de", HUB_DE),
    ("el", HUB_EL),
    ("es", HUB_ES),
    ("fa", HUB_FA),
    ("fr", HUB_FR),
    ("hi", HUB_HI),
    ("id", HUB_ID),
    ("it", HUB_IT),
    ("ja", HUB_JA),
    ("ko", HUB_KO),
    ("ms", HUB_MS),
    ("nl", HUB_NL),
    ("pl", HUB_PL),
    ("pt", HUB_PT),
    ("ru", HUB_RU),
    ("sw", HUB_SW),
    ("tr", HUB_TR),
    ("uk", HUB_UK),
    ("ur", HUB_UR),
    ("vi", HUB_VI),
    ("zh", HUB_ZH),
];

/// A translation written for this build, if there is one.
const CL_AR: Table = &[
    ("d_chat_search", "بحث في المحادثات"),
    ("d_grp_pinned", "المثبّتة"),
    ("d_grp_today", "اليوم"),
    ("d_grp_yesterday", "أمس"),
    ("d_grp_week", "هذا الأسبوع"),
    ("d_grp_earlier", "أقدم"),
];

const CL_BN: Table = &[
    ("d_chat_search", "চ্যাট খুঁজুন"),
    ("d_grp_pinned", "পিন করা"),
    ("d_grp_today", "আজ"),
    ("d_grp_yesterday", "গতকাল"),
    ("d_grp_week", "এই সপ্তাহ"),
    ("d_grp_earlier", "আরও আগের"),
];

const CL_DE: Table = &[
    ("d_chat_search", "Chats durchsuchen"),
    ("d_grp_pinned", "Angeheftet"),
    ("d_grp_today", "Heute"),
    ("d_grp_yesterday", "Gestern"),
    ("d_grp_week", "Diese Woche"),
    ("d_grp_earlier", "Früher"),
];

const CL_EL: Table = &[
    ("d_chat_search", "Αναζήτηση συνομιλιών"),
    ("d_grp_pinned", "Καρφιτσωμένες"),
    ("d_grp_today", "Σήμερα"),
    ("d_grp_yesterday", "Χθες"),
    ("d_grp_week", "Αυτή την εβδομάδα"),
    ("d_grp_earlier", "Παλαιότερες"),
];

const CL_EN: Table = &[
    ("d_chat_search", "Search chats"),
    ("d_grp_pinned", "Pinned"),
    ("d_grp_today", "Today"),
    ("d_grp_yesterday", "Yesterday"),
    ("d_grp_week", "This week"),
    ("d_grp_earlier", "Earlier"),
];

const CL_ES: Table = &[
    ("d_chat_search", "Buscar chats"),
    ("d_grp_pinned", "Fijados"),
    ("d_grp_today", "Hoy"),
    ("d_grp_yesterday", "Ayer"),
    ("d_grp_week", "Esta semana"),
    ("d_grp_earlier", "Anteriores"),
];

const CL_FA: Table = &[
    ("d_chat_search", "جست‌وجوی گفتگوها"),
    ("d_grp_pinned", "سنجاق‌شده"),
    ("d_grp_today", "امروز"),
    ("d_grp_yesterday", "دیروز"),
    ("d_grp_week", "این هفته"),
    ("d_grp_earlier", "قدیمی‌تر"),
];

const CL_FR: Table = &[
    ("d_chat_search", "Rechercher des discussions"),
    ("d_grp_pinned", "Épinglées"),
    ("d_grp_today", "Aujourd'hui"),
    ("d_grp_yesterday", "Hier"),
    ("d_grp_week", "Cette semaine"),
    ("d_grp_earlier", "Plus ancien"),
];

const CL_HI: Table = &[
    ("d_chat_search", "चैट खोजें"),
    ("d_grp_pinned", "पिन किए गए"),
    ("d_grp_today", "आज"),
    ("d_grp_yesterday", "कल"),
    ("d_grp_week", "इस सप्ताह"),
    ("d_grp_earlier", "पहले के"),
];

const CL_ID: Table = &[
    ("d_chat_search", "Cari obrolan"),
    ("d_grp_pinned", "Disematkan"),
    ("d_grp_today", "Hari ini"),
    ("d_grp_yesterday", "Kemarin"),
    ("d_grp_week", "Minggu ini"),
    ("d_grp_earlier", "Sebelumnya"),
];

const CL_IT: Table = &[
    ("d_chat_search", "Cerca chat"),
    ("d_grp_pinned", "Fissate"),
    ("d_grp_today", "Oggi"),
    ("d_grp_yesterday", "Ieri"),
    ("d_grp_week", "Questa settimana"),
    ("d_grp_earlier", "Precedenti"),
];

const CL_JA: Table = &[
    ("d_chat_search", "チャットを検索"),
    ("d_grp_pinned", "ピン留め"),
    ("d_grp_today", "今日"),
    ("d_grp_yesterday", "昨日"),
    ("d_grp_week", "今週"),
    ("d_grp_earlier", "それ以前"),
];

const CL_KO: Table = &[
    ("d_chat_search", "대화 검색"),
    ("d_grp_pinned", "고정됨"),
    ("d_grp_today", "오늘"),
    ("d_grp_yesterday", "어제"),
    ("d_grp_week", "이번 주"),
    ("d_grp_earlier", "이전"),
];

const CL_MS: Table = &[
    ("d_chat_search", "Cari sembang"),
    ("d_grp_pinned", "Disemat"),
    ("d_grp_today", "Hari ini"),
    ("d_grp_yesterday", "Semalam"),
    ("d_grp_week", "Minggu ini"),
    ("d_grp_earlier", "Lebih awal"),
];

const CL_NL: Table = &[
    ("d_chat_search", "Chats zoeken"),
    ("d_grp_pinned", "Vastgezet"),
    ("d_grp_today", "Vandaag"),
    ("d_grp_yesterday", "Gisteren"),
    ("d_grp_week", "Deze week"),
    ("d_grp_earlier", "Eerder"),
];

const CL_PL: Table = &[
    ("d_chat_search", "Szukaj czatów"),
    ("d_grp_pinned", "Przypięte"),
    ("d_grp_today", "Dzisiaj"),
    ("d_grp_yesterday", "Wczoraj"),
    ("d_grp_week", "Ten tydzień"),
    ("d_grp_earlier", "Wcześniej"),
];

const CL_PT: Table = &[
    ("d_chat_search", "Pesquisar conversas"),
    ("d_grp_pinned", "Fixadas"),
    ("d_grp_today", "Hoje"),
    ("d_grp_yesterday", "Ontem"),
    ("d_grp_week", "Esta semana"),
    ("d_grp_earlier", "Anteriores"),
];

const CL_RU: Table = &[
    ("d_chat_search", "Поиск чатов"),
    ("d_grp_pinned", "Закреплённые"),
    ("d_grp_today", "Сегодня"),
    ("d_grp_yesterday", "Вчера"),
    ("d_grp_week", "На этой неделе"),
    ("d_grp_earlier", "Раньше"),
];

const CL_SW: Table = &[
    ("d_chat_search", "Tafuta mazungumzo"),
    ("d_grp_pinned", "Yaliyobandikwa"),
    ("d_grp_today", "Leo"),
    ("d_grp_yesterday", "Jana"),
    ("d_grp_week", "Wiki hii"),
    ("d_grp_earlier", "Awali"),
];

const CL_TR: Table = &[
    ("d_chat_search", "Sohbetlerde ara"),
    ("d_grp_pinned", "Sabitlenenler"),
    ("d_grp_today", "Bugün"),
    ("d_grp_yesterday", "Dün"),
    ("d_grp_week", "Bu hafta"),
    ("d_grp_earlier", "Daha eski"),
];

const CL_UK: Table = &[
    ("d_chat_search", "Пошук чатів"),
    ("d_grp_pinned", "Закріплені"),
    ("d_grp_today", "Сьогодні"),
    ("d_grp_yesterday", "Вчора"),
    ("d_grp_week", "Цього тижня"),
    ("d_grp_earlier", "Раніше"),
];

const CL_UR: Table = &[
    ("d_chat_search", "چیٹس تلاش کریں"),
    ("d_grp_pinned", "پن کی گئیں"),
    ("d_grp_today", "آج"),
    ("d_grp_yesterday", "کل"),
    ("d_grp_week", "اس ہفتے"),
    ("d_grp_earlier", "پہلے کی"),
];

const CL_VI: Table = &[
    ("d_chat_search", "Tìm cuộc trò chuyện"),
    ("d_grp_pinned", "Đã ghim"),
    ("d_grp_today", "Hôm nay"),
    ("d_grp_yesterday", "Hôm qua"),
    ("d_grp_week", "Tuần này"),
    ("d_grp_earlier", "Trước đó"),
];

const CL_ZH: Table = &[
    ("d_chat_search", "搜索聊天"),
    ("d_grp_pinned", "已置顶"),
    ("d_grp_today", "今天"),
    ("d_grp_yesterday", "昨天"),
    ("d_grp_week", "本周"),
    ("d_grp_earlier", "更早"),
];

const TH_AR: Table = &[
    ("d_theme_title", "المظهر"),
    ("d_theme_light", "فاتح"),
    ("d_theme_dark", "داكن"),
];

const TH_BN: Table = &[
    ("d_theme_title", "থিম"),
    ("d_theme_light", "হালকা"),
    ("d_theme_dark", "গাঢ়"),
];

const TH_DE: Table = &[
    ("d_theme_title", "Design"),
    ("d_theme_light", "Hell"),
    ("d_theme_dark", "Dunkel"),
];

const TH_EL: Table = &[
    ("d_theme_title", "Θέμα"),
    ("d_theme_light", "Φωτεινό"),
    ("d_theme_dark", "Σκούρο"),
];

const TH_EN: Table = &[
    ("d_theme_title", "Theme"),
    ("d_theme_light", "Light"),
    ("d_theme_dark", "Dark"),
];

const TH_ES: Table = &[
    ("d_theme_title", "Tema"),
    ("d_theme_light", "Claro"),
    ("d_theme_dark", "Oscuro"),
];

const TH_FA: Table = &[
    ("d_theme_title", "پوسته"),
    ("d_theme_light", "روشن"),
    ("d_theme_dark", "تیره"),
];

const TH_FR: Table = &[
    ("d_theme_title", "Thème"),
    ("d_theme_light", "Clair"),
    ("d_theme_dark", "Sombre"),
];

const TH_HI: Table = &[
    ("d_theme_title", "थीम"),
    ("d_theme_light", "हल्का"),
    ("d_theme_dark", "गहरा"),
];

const TH_ID: Table = &[
    ("d_theme_title", "Tema"),
    ("d_theme_light", "Terang"),
    ("d_theme_dark", "Gelap"),
];

const TH_IT: Table = &[
    ("d_theme_title", "Tema"),
    ("d_theme_light", "Chiaro"),
    ("d_theme_dark", "Scuro"),
];

const TH_JA: Table = &[
    ("d_theme_title", "テーマ"),
    ("d_theme_light", "ライト"),
    ("d_theme_dark", "ダーク"),
];

const TH_KO: Table = &[
    ("d_theme_title", "테마"),
    ("d_theme_light", "라이트"),
    ("d_theme_dark", "다크"),
];

const TH_MS: Table = &[
    ("d_theme_title", "Tema"),
    ("d_theme_light", "Cerah"),
    ("d_theme_dark", "Gelap"),
];

const TH_NL: Table = &[
    ("d_theme_title", "Thema"),
    ("d_theme_light", "Licht"),
    ("d_theme_dark", "Donker"),
];

const TH_PL: Table = &[
    ("d_theme_title", "Motyw"),
    ("d_theme_light", "Jasny"),
    ("d_theme_dark", "Ciemny"),
];

const TH_PT: Table = &[
    ("d_theme_title", "Tema"),
    ("d_theme_light", "Claro"),
    ("d_theme_dark", "Escuro"),
];

const TH_RU: Table = &[
    ("d_theme_title", "Тема"),
    ("d_theme_light", "Светлая"),
    ("d_theme_dark", "Тёмная"),
];

const TH_SW: Table = &[
    ("d_theme_title", "Mandhari"),
    ("d_theme_light", "Nyepesi"),
    ("d_theme_dark", "Nyeusi"),
];

const TH_TR: Table = &[
    ("d_theme_title", "Tema"),
    ("d_theme_light", "Açık"),
    ("d_theme_dark", "Koyu"),
];

const TH_UK: Table = &[
    ("d_theme_title", "Тема"),
    ("d_theme_light", "Світла"),
    ("d_theme_dark", "Темна"),
];

const TH_UR: Table = &[
    ("d_theme_title", "تھیم"),
    ("d_theme_light", "روشن"),
    ("d_theme_dark", "تاریک"),
];

const TH_VI: Table = &[
    ("d_theme_title", "Giao diện"),
    ("d_theme_light", "Sáng"),
    ("d_theme_dark", "Tối"),
];

const TH_ZH: Table = &[
    ("d_theme_title", "主题"),
    ("d_theme_light", "浅色"),
    ("d_theme_dark", "深色"),
];

const TH_TABLES: &[(&str, Table)] = &[
    ("ar", TH_AR),
    ("bn", TH_BN),
    ("de", TH_DE),
    ("el", TH_EL),
    ("en", TH_EN),
    ("es", TH_ES),
    ("fa", TH_FA),
    ("fr", TH_FR),
    ("hi", TH_HI),
    ("id", TH_ID),
    ("it", TH_IT),
    ("ja", TH_JA),
    ("ko", TH_KO),
    ("ms", TH_MS),
    ("nl", TH_NL),
    ("pl", TH_PL),
    ("pt", TH_PT),
    ("ru", TH_RU),
    ("sw", TH_SW),
    ("tr", TH_TR),
    ("uk", TH_UK),
    ("ur", TH_UR),
    ("vi", TH_VI),
    ("zh", TH_ZH),
];

const TN_AR: Table = &[
    ("d_tasks_need_model", "المهام تحتاج إلى نموذج محلي مثبّت. اختر نموذجًا ثم استأنف المهمة."),
];

const TN_BN: Table = &[
    ("d_tasks_need_model", "টাস্কের জন্য একটি ইনস্টল করা লোকাল মডেল দরকার। একটি বেছে নিয়ে আবার চালু করুন।"),
];

const TN_DE: Table = &[
    ("d_tasks_need_model", "Aufgaben brauchen ein installiertes lokales Modell. Wähle eines und setze die Aufgabe fort."),
];

const TN_EL: Table = &[
    ("d_tasks_need_model", "Οι εργασίες χρειάζονται εγκατεστημένο τοπικό μοντέλο. Επίλεξε ένα και συνέχισε την εργασία."),
];

const TN_EN: Table = &[
    ("d_tasks_need_model", "Tasks need an installed local model. Select one, then resume the task."),
];

const TN_ES: Table = &[
    ("d_tasks_need_model", "Las tareas necesitan un modelo local instalado. Elige uno y reanuda la tarea."),
];

const TN_FA: Table = &[
    ("d_tasks_need_model", "وظایف به یک مدل محلی نصب‌شده نیاز دارند. یکی را انتخاب کنید و وظیفه را ادامه دهید."),
];

const TN_FR: Table = &[
    ("d_tasks_need_model", "Les tâches ont besoin d'un modèle local installé. Choisissez-en un, puis reprenez la tâche."),
];

const TN_HI: Table = &[
    ("d_tasks_need_model", "कार्यों के लिए इंस्टॉल किया हुआ लोकल मॉडल चाहिए। एक चुनें, फिर कार्य फिर से शुरू करें।"),
];

const TN_ID: Table = &[
    ("d_tasks_need_model", "Tugas memerlukan model lokal yang terpasang. Pilih satu, lalu lanjutkan tugas."),
];

const TN_IT: Table = &[
    ("d_tasks_need_model", "Le attività richiedono un modello locale installato. Sceglierne uno, poi riprendere l'attività."),
];

const TN_JA: Table = &[
    ("d_tasks_need_model", "タスクにはインストール済みのローカルモデルが必要です。モデルを選んでタスクを再開してください。"),
];

const TN_KO: Table = &[
    ("d_tasks_need_model", "작업에는 설치된 로컬 모델이 필요합니다. 모델을 선택한 뒤 작업을 다시 시작하세요."),
];

const TN_MS: Table = &[
    ("d_tasks_need_model", "Tugasan memerlukan model tempatan yang dipasang. Pilih satu, kemudian sambung tugasan."),
];

const TN_NL: Table = &[
    ("d_tasks_need_model", "Taken hebben een geïnstalleerd lokaal model nodig. Kies er een en hervat de taak."),
];

const TN_PL: Table = &[
    ("d_tasks_need_model", "Zadania wymagają zainstalowanego modelu lokalnego. Wybierz model i wznów zadanie."),
];

const TN_PT: Table = &[
    ("d_tasks_need_model", "As tarefas precisam de um modelo local instalado. Escolha um e retome a tarefa."),
];

const TN_RU: Table = &[
    ("d_tasks_need_model", "Для задач нужна установленная локальная модель. Выберите её и возобновите задачу."),
];

const TN_SW: Table = &[
    ("d_tasks_need_model", "Kazi zinahitaji modeli ya ndani iliyosakinishwa. Chagua moja, kisha endelea na kazi."),
];

const TN_TR: Table = &[
    ("d_tasks_need_model", "Görevler için yüklü bir yerel model gerekir. Birini seçin, sonra görevi sürdürün."),
];

const TN_UK: Table = &[
    ("d_tasks_need_model", "Для завдань потрібна встановлена локальна модель. Виберіть її й відновіть завдання."),
];

const TN_UR: Table = &[
    ("d_tasks_need_model", "ٹاسکس کے لیے انسٹال شدہ مقامی ماڈل درکار ہے۔ ایک منتخب کریں، پھر ٹاسک دوبارہ شروع کریں۔"),
];

const TN_VI: Table = &[
    ("d_tasks_need_model", "Tác vụ cần một mô hình cục bộ đã cài. Hãy chọn một mô hình rồi tiếp tục tác vụ."),
];

const TN_ZH: Table = &[
    ("d_tasks_need_model", "任务需要已安装的本地模型。请先选择一个，然后继续任务。"),
];

const TN_TABLES: &[(&str, Table)] = &[
    ("ar", TN_AR),
    ("bn", TN_BN),
    ("de", TN_DE),
    ("el", TN_EL),
    ("en", TN_EN),
    ("es", TN_ES),
    ("fa", TN_FA),
    ("fr", TN_FR),
    ("hi", TN_HI),
    ("id", TN_ID),
    ("it", TN_IT),
    ("ja", TN_JA),
    ("ko", TN_KO),
    ("ms", TN_MS),
    ("nl", TN_NL),
    ("pl", TN_PL),
    ("pt", TN_PT),
    ("ru", TN_RU),
    ("sw", TN_SW),
    ("tr", TN_TR),
    ("uk", TN_UK),
    ("ur", TN_UR),
    ("vi", TN_VI),
    ("zh", TN_ZH),
];

const ST_AR: Table = &[
    ("d_buy_title", "دفعت يدويًا؟ أرسل طلبك"),
    ("d_device_id", "معرّف جهازك"),
    ("d_copy_id", "نسخ"),
    ("d_method", "طريقة الدفع"),
    ("d_m_other", "أخرى"),
    ("d_sent_from", "أُرسل من (رقم أو حساب)"),
    ("d_contact_opt", "وسيلة التواصل (اختياري)"),
    ("d_note_opt", "ملاحظة (اختياري)"),
    ("d_submit_order", "دفعت، أرسل الطلب"),
    ("d_order_confirm", "سيُرسل هذا معرّف جهازك والإضافة وبيانات الدفع أعلاه إلى خادم آرا. لا يُخصم أي مبلغ هنا. اضغط مرة أخرى للتأكيد."),
    ("d_order_send_now", "تأكيد وإرسال"),
    ("d_check_status", "تحقق من حالة الطلب"),
    ("d_order_review", "قيد المراجعة. المالك يتحقق من دفعتك. تحقق من حالة الطلب لاحقًا."),
    ("d_order_approved", "تمت الموافقة. تم تفعيل الكود على هذا الجهاز."),
    ("d_order_rejected", "لم تتم الموافقة على الطلب."),
    ("d_order_sending", "جارٍ إرسال الطلب..."),
    ("d_order_err", "تعذر إكمال الطلب. حاول لاحقًا."),
];

const ST_BN: Table = &[
    ("d_buy_title", "হাতে পেমেন্ট করেছেন? অর্ডার পাঠান"),
    ("d_device_id", "আপনার ডিভাইসের আইডি"),
    ("d_copy_id", "কপি"),
    ("d_method", "পেমেন্টের পদ্ধতি"),
    ("d_m_other", "অন্যান্য"),
    ("d_sent_from", "যেখান থেকে পাঠানো (নম্বর বা অ্যাকাউন্ট)"),
    ("d_contact_opt", "যোগাযোগ (ঐচ্ছিক)"),
    ("d_note_opt", "নোট (ঐচ্ছিক)"),
    ("d_submit_order", "আমি পেমেন্ট করেছি, অর্ডার পাঠান"),
    ("d_order_confirm", "এটি আপনার ডিভাইসের আইডি, অ্যাড-অন এবং উপরের পেমেন্টের তথ্য ARA সার্ভারে পাঠায়। এখানে কিছু কাটা হয় না। নিশ্চিত করতে আবার চাপুন।"),
    ("d_order_send_now", "নিশ্চিত করে পাঠান"),
    ("d_check_status", "অর্ডারের অবস্থা দেখুন"),
    ("d_order_review", "পর্যালোচনায় আছে। মালিক আপনার পেমেন্ট যাচাই করছেন। পরে আবার অবস্থা দেখুন।"),
    ("d_order_approved", "অনুমোদিত। আপনার কোড এই ডিভাইসে চালু হয়েছে।"),
    ("d_order_rejected", "অর্ডার অনুমোদিত হয়নি।"),
    ("d_order_sending", "অর্ডার পাঠানো হচ্ছে..."),
    ("d_order_err", "অর্ডার সম্পূর্ণ করা যায়নি। পরে আবার চেষ্টা করুন।"),
];

const ST_DE: Table = &[
    ("d_buy_title", "Manuell bezahlt? Bestellung senden"),
    ("d_device_id", "Deine Geräte-ID"),
    ("d_copy_id", "Kopieren"),
    ("d_method", "Zahlungsart"),
    ("d_m_other", "Andere"),
    ("d_sent_from", "Gesendet von (Nummer oder Konto)"),
    ("d_contact_opt", "Kontakt (optional)"),
    ("d_note_opt", "Notiz (optional)"),
    ("d_submit_order", "Ich habe bezahlt, Bestellung senden"),
    ("d_order_confirm", "Das sendet deine Geräte-ID, das Add-on und die Zahlungsangaben oben an den ARA-Server. Hier wird nichts abgebucht. Zum Bestätigen noch einmal drücken."),
    ("d_order_send_now", "Bestätigen und senden"),
    ("d_check_status", "Bestellstatus prüfen"),
    ("d_order_review", "In Prüfung. Der Inhaber prüft deine Zahlung. Prüfe den Bestellstatus später erneut."),
    ("d_order_approved", "Genehmigt. Dein Code wurde auf diesem Gerät aktiviert."),
    ("d_order_rejected", "Die Bestellung wurde nicht genehmigt."),
    ("d_order_sending", "Bestellung wird gesendet ..."),
    ("d_order_err", "Die Bestellung konnte nicht abgeschlossen werden. Versuche es später erneut."),
];

const ST_EL: Table = &[
    ("d_buy_title", "Πληρώσατε χειροκίνητα; Στείλτε την παραγγελία"),
    ("d_device_id", "Το αναγνωριστικό της συσκευής σας"),
    ("d_copy_id", "Αντιγραφή"),
    ("d_method", "Τρόπος πληρωμής"),
    ("d_m_other", "Άλλο"),
    ("d_sent_from", "Στάλθηκε από (αριθμός ή λογαριασμός)"),
    ("d_contact_opt", "Επικοινωνία (προαιρετικό)"),
    ("d_note_opt", "Σημείωση (προαιρετικό)"),
    ("d_submit_order", "Πλήρωσα, στείλε την παραγγελία"),
    ("d_order_confirm", "Αυτό στέλνει το αναγνωριστικό της συσκευής, το πρόσθετο και τα στοιχεία πληρωμής παραπάνω στον διακομιστή ARA. Δεν χρεώνεται τίποτα εδώ. Πατήστε ξανά για επιβεβαίωση."),
    ("d_order_send_now", "Επιβεβαίωση και αποστολή"),
    ("d_check_status", "Έλεγχος κατάστασης παραγγελίας"),
    ("d_order_review", "Υπό έλεγχο. Ο ιδιοκτήτης ελέγχει την πληρωμή σας. Ελέγξτε ξανά την κατάσταση αργότερα."),
    ("d_order_approved", "Εγκρίθηκε. Ο κωδικός σας ενεργοποιήθηκε σε αυτήν τη συσκευή."),
    ("d_order_rejected", "Η παραγγελία δεν εγκρίθηκε."),
    ("d_order_sending", "Αποστολή παραγγελίας..."),
    ("d_order_err", "Η παραγγελία δεν ολοκληρώθηκε. Δοκιμάστε ξανά αργότερα."),
];

const ST_EN: Table = &[
    ("d_buy_title", "Paid manually? Send your order"),
    ("d_device_id", "Your device ID"),
    ("d_copy_id", "Copy"),
    ("d_method", "Payment method"),
    ("d_m_other", "Other"),
    ("d_sent_from", "Sent from (number or account)"),
    ("d_contact_opt", "Contact (optional)"),
    ("d_note_opt", "Note (optional)"),
    ("d_submit_order", "I paid, send order"),
    ("d_order_confirm", "This sends your device ID, the add-on and the payment details above to the ARA server. Nothing is charged here. Press again to confirm."),
    ("d_order_send_now", "Confirm and send"),
    ("d_check_status", "Check order status"),
    ("d_order_review", "Under review. The owner is checking your payment. Check the order status again later."),
    ("d_order_approved", "Approved. Your code was activated on this device."),
    ("d_order_rejected", "The order was not approved."),
    ("d_order_sending", "Sending the order..."),
    ("d_order_err", "The order could not be completed. Try again later."),
];

const ST_ES: Table = &[
    ("d_buy_title", "¿Pagaste manualmente? Envía tu pedido"),
    ("d_device_id", "ID de tu dispositivo"),
    ("d_copy_id", "Copiar"),
    ("d_method", "Método de pago"),
    ("d_m_other", "Otro"),
    ("d_sent_from", "Enviado desde (número o cuenta)"),
    ("d_contact_opt", "Contacto (opcional)"),
    ("d_note_opt", "Nota (opcional)"),
    ("d_submit_order", "Ya pagué, enviar pedido"),
    ("d_order_confirm", "Esto envía el ID de tu dispositivo, el complemento y los datos de pago de arriba al servidor de ARA. Aquí no se cobra nada. Pulsa de nuevo para confirmar."),
    ("d_order_send_now", "Confirmar y enviar"),
    ("d_check_status", "Consultar estado del pedido"),
    ("d_order_review", "En revisión. El propietario está comprobando tu pago. Consulta el estado más tarde."),
    ("d_order_approved", "Aprobado. Tu código se activó en este dispositivo."),
    ("d_order_rejected", "El pedido no fue aprobado."),
    ("d_order_sending", "Enviando el pedido..."),
    ("d_order_err", "No se pudo completar el pedido. Inténtalo más tarde."),
];

const ST_FA: Table = &[
    ("d_buy_title", "پرداخت دستی کرده‌اید؟ سفارش را بفرستید"),
    ("d_device_id", "شناسه دستگاه شما"),
    ("d_copy_id", "کپی"),
    ("d_method", "روش پرداخت"),
    ("d_m_other", "دیگر"),
    ("d_sent_from", "ارسال‌شده از (شماره یا حساب)"),
    ("d_contact_opt", "تماس (اختیاری)"),
    ("d_note_opt", "یادداشت (اختیاری)"),
    ("d_submit_order", "پرداخت کردم، سفارش را بفرست"),
    ("d_order_confirm", "این کار شناسه دستگاه، افزونه و اطلاعات پرداخت بالا را به سرور ARA می‌فرستد. اینجا چیزی کسر نمی‌شود. برای تأیید دوباره بزنید."),
    ("d_order_send_now", "تأیید و ارسال"),
    ("d_check_status", "بررسی وضعیت سفارش"),
    ("d_order_review", "در حال بررسی. مالک پرداخت شما را بررسی می‌کند. بعداً وضعیت را دوباره بررسی کنید."),
    ("d_order_approved", "تأیید شد. کد شما روی این دستگاه فعال شد."),
    ("d_order_rejected", "سفارش تأیید نشد."),
    ("d_order_sending", "در حال ارسال سفارش..."),
    ("d_order_err", "سفارش کامل نشد. بعداً دوباره تلاش کنید."),
];

const ST_FR: Table = &[
    ("d_buy_title", "Payé manuellement ? Envoyez votre commande"),
    ("d_device_id", "Identifiant de votre appareil"),
    ("d_copy_id", "Copier"),
    ("d_method", "Mode de paiement"),
    ("d_m_other", "Autre"),
    ("d_sent_from", "Envoyé depuis (numéro ou compte)"),
    ("d_contact_opt", "Contact (facultatif)"),
    ("d_note_opt", "Note (facultatif)"),
    ("d_submit_order", "J'ai payé, envoyer la commande"),
    ("d_order_confirm", "Cela envoie l'identifiant de votre appareil, le module et les détails de paiement ci-dessus au serveur ARA. Rien n'est débité ici. Appuyez de nouveau pour confirmer."),
    ("d_order_send_now", "Confirmer et envoyer"),
    ("d_check_status", "Vérifier l'état de la commande"),
    ("d_order_review", "En cours de vérification. Le propriétaire vérifie votre paiement. Revérifiez l'état plus tard."),
    ("d_order_approved", "Approuvée. Votre code a été activé sur cet appareil."),
    ("d_order_rejected", "La commande n'a pas été approuvée."),
    ("d_order_sending", "Envoi de la commande..."),
    ("d_order_err", "La commande n'a pas pu être terminée. Réessayez plus tard."),
];

const ST_HI: Table = &[
    ("d_buy_title", "मैन्युअल भुगतान किया? ऑर्डर भेजें"),
    ("d_device_id", "आपके डिवाइस की आईडी"),
    ("d_copy_id", "कॉपी करें"),
    ("d_method", "भुगतान का तरीका"),
    ("d_m_other", "अन्य"),
    ("d_sent_from", "कहाँ से भेजा (नंबर या खाता)"),
    ("d_contact_opt", "संपर्क (वैकल्पिक)"),
    ("d_note_opt", "नोट (वैकल्पिक)"),
    ("d_submit_order", "मैंने भुगतान किया, ऑर्डर भेजें"),
    ("d_order_confirm", "यह आपके डिवाइस की आईडी, ऐड-ऑन और ऊपर की भुगतान जानकारी ARA सर्वर को भेजता है। यहाँ कुछ चार्ज नहीं होता। पुष्टि के लिए फिर दबाएँ।"),
    ("d_order_send_now", "पुष्टि करें और भेजें"),
    ("d_check_status", "ऑर्डर की स्थिति देखें"),
    ("d_order_review", "समीक्षा में। मालिक आपका भुगतान जाँच रहा है। स्थिति बाद में फिर देखें।"),
    ("d_order_approved", "स्वीकृत। आपका कोड इस डिवाइस पर सक्रिय हो गया।"),
    ("d_order_rejected", "ऑर्डर स्वीकृत नहीं हुआ।"),
    ("d_order_sending", "ऑर्डर भेजा जा रहा है..."),
    ("d_order_err", "ऑर्डर पूरा नहीं हो सका। बाद में फिर कोशिश करें।"),
];

const ST_ID: Table = &[
    ("d_buy_title", "Bayar manual? Kirim pesanan"),
    ("d_device_id", "ID perangkat Anda"),
    ("d_copy_id", "Salin"),
    ("d_method", "Metode pembayaran"),
    ("d_m_other", "Lainnya"),
    ("d_sent_from", "Dikirim dari (nomor atau akun)"),
    ("d_contact_opt", "Kontak (opsional)"),
    ("d_note_opt", "Catatan (opsional)"),
    ("d_submit_order", "Saya sudah bayar, kirim pesanan"),
    ("d_order_confirm", "Ini mengirim ID perangkat, add-on, dan rincian pembayaran di atas ke server ARA. Tidak ada biaya yang dipotong di sini. Tekan lagi untuk konfirmasi."),
    ("d_order_send_now", "Konfirmasi dan kirim"),
    ("d_check_status", "Periksa status pesanan"),
    ("d_order_review", "Sedang ditinjau. Pemilik sedang memeriksa pembayaran Anda. Periksa status lagi nanti."),
    ("d_order_approved", "Disetujui. Kode Anda diaktifkan di perangkat ini."),
    ("d_order_rejected", "Pesanan tidak disetujui."),
    ("d_order_sending", "Mengirim pesanan..."),
    ("d_order_err", "Pesanan tidak dapat diselesaikan. Coba lagi nanti."),
];

const ST_IT: Table = &[
    ("d_buy_title", "Pagato manualmente? Invia l'ordine"),
    ("d_device_id", "ID del tuo dispositivo"),
    ("d_copy_id", "Copia"),
    ("d_method", "Metodo di pagamento"),
    ("d_m_other", "Altro"),
    ("d_sent_from", "Inviato da (numero o account)"),
    ("d_contact_opt", "Contatto (facoltativo)"),
    ("d_note_opt", "Nota (facoltativa)"),
    ("d_submit_order", "Ho pagato, invia l'ordine"),
    ("d_order_confirm", "Questo invia l'ID del dispositivo, il componente e i dati di pagamento qui sopra al server ARA. Qui non viene addebitato nulla. Premi di nuovo per confermare."),
    ("d_order_send_now", "Conferma e invia"),
    ("d_check_status", "Controlla lo stato dell'ordine"),
    ("d_order_review", "In revisione. Il proprietario sta controllando il pagamento. Ricontrolla lo stato più tardi."),
    ("d_order_approved", "Approvato. Il codice è stato attivato su questo dispositivo."),
    ("d_order_rejected", "L'ordine non è stato approvato."),
    ("d_order_sending", "Invio dell'ordine..."),
    ("d_order_err", "Impossibile completare l'ordine. Riprova più tardi."),
];

const ST_JA: Table = &[
    ("d_buy_title", "手動で支払いましたか？注文を送信"),
    ("d_device_id", "お使いのデバイス ID"),
    ("d_copy_id", "コピー"),
    ("d_method", "支払い方法"),
    ("d_m_other", "その他"),
    ("d_sent_from", "送金元（番号またはアカウント）"),
    ("d_contact_opt", "連絡先（任意）"),
    ("d_note_opt", "メモ（任意）"),
    ("d_submit_order", "支払い済み、注文を送信"),
    ("d_order_confirm", "デバイス ID、アドオン、上記の支払い情報を ARA サーバーに送信します。ここでは請求されません。確定するにはもう一度押してください。"),
    ("d_order_send_now", "確認して送信"),
    ("d_check_status", "注文状況を確認"),
    ("d_order_review", "確認中です。所有者が支払いを確認しています。後でもう一度状況を確認してください。"),
    ("d_order_approved", "承認されました。コードがこのデバイスで有効になりました。"),
    ("d_order_rejected", "注文は承認されませんでした。"),
    ("d_order_sending", "注文を送信中..."),
    ("d_order_err", "注文を完了できませんでした。後でもう一度お試しください。"),
];

const ST_KO: Table = &[
    ("d_buy_title", "수동으로 결제했나요? 주문 보내기"),
    ("d_device_id", "내 기기 ID"),
    ("d_copy_id", "복사"),
    ("d_method", "결제 수단"),
    ("d_m_other", "기타"),
    ("d_sent_from", "보낸 곳(번호 또는 계정)"),
    ("d_contact_opt", "연락처(선택)"),
    ("d_note_opt", "메모(선택)"),
    ("d_submit_order", "결제했어요, 주문 보내기"),
    ("d_order_confirm", "기기 ID, 애드온, 위의 결제 정보를 ARA 서버로 보냅니다. 여기서는 결제되지 않습니다. 확인하려면 다시 누르세요."),
    ("d_order_send_now", "확인하고 보내기"),
    ("d_check_status", "주문 상태 확인"),
    ("d_order_review", "검토 중입니다. 소유자가 결제를 확인하고 있습니다. 나중에 다시 상태를 확인하세요."),
    ("d_order_approved", "승인되었습니다. 코드가 이 기기에서 활성화되었습니다."),
    ("d_order_rejected", "주문이 승인되지 않았습니다."),
    ("d_order_sending", "주문을 보내는 중..."),
    ("d_order_err", "주문을 완료하지 못했습니다. 나중에 다시 시도하세요."),
];

const ST_MS: Table = &[
    ("d_buy_title", "Bayar secara manual? Hantar pesanan"),
    ("d_device_id", "ID peranti anda"),
    ("d_copy_id", "Salin"),
    ("d_method", "Kaedah pembayaran"),
    ("d_m_other", "Lain-lain"),
    ("d_sent_from", "Dihantar dari (nombor atau akaun)"),
    ("d_contact_opt", "Hubungan (pilihan)"),
    ("d_note_opt", "Nota (pilihan)"),
    ("d_submit_order", "Saya sudah bayar, hantar pesanan"),
    ("d_order_confirm", "Ini menghantar ID peranti, tambahan dan butiran pembayaran di atas ke pelayan ARA. Tiada bayaran dikenakan di sini. Tekan lagi untuk mengesahkan."),
    ("d_order_send_now", "Sahkan dan hantar"),
    ("d_check_status", "Semak status pesanan"),
    ("d_order_review", "Dalam semakan. Pemilik sedang menyemak pembayaran anda. Semak status semula nanti."),
    ("d_order_approved", "Diluluskan. Kod anda telah diaktifkan pada peranti ini."),
    ("d_order_rejected", "Pesanan tidak diluluskan."),
    ("d_order_sending", "Menghantar pesanan..."),
    ("d_order_err", "Pesanan tidak dapat diselesaikan. Cuba lagi nanti."),
];

const ST_NL: Table = &[
    ("d_buy_title", "Handmatig betaald? Stuur je bestelling"),
    ("d_device_id", "Je apparaat-ID"),
    ("d_copy_id", "Kopiëren"),
    ("d_method", "Betaalmethode"),
    ("d_m_other", "Anders"),
    ("d_sent_from", "Verzonden vanaf (nummer of account)"),
    ("d_contact_opt", "Contact (optioneel)"),
    ("d_note_opt", "Notitie (optioneel)"),
    ("d_submit_order", "Ik heb betaald, bestelling versturen"),
    ("d_order_confirm", "Dit stuurt je apparaat-ID, de add-on en de betaalgegevens hierboven naar de ARA-server. Hier wordt niets afgeschreven. Druk nogmaals om te bevestigen."),
    ("d_order_send_now", "Bevestigen en versturen"),
    ("d_check_status", "Bestelstatus controleren"),
    ("d_order_review", "In beoordeling. De eigenaar controleert je betaling. Controleer de status later opnieuw."),
    ("d_order_approved", "Goedgekeurd. Je code is op dit apparaat geactiveerd."),
    ("d_order_rejected", "De bestelling is niet goedgekeurd."),
    ("d_order_sending", "Bestelling wordt verstuurd..."),
    ("d_order_err", "De bestelling kon niet worden voltooid. Probeer het later opnieuw."),
];

const ST_PL: Table = &[
    ("d_buy_title", "Zapłacono ręcznie? Wyślij zamówienie"),
    ("d_device_id", "Identyfikator urządzenia"),
    ("d_copy_id", "Kopiuj"),
    ("d_method", "Metoda płatności"),
    ("d_m_other", "Inna"),
    ("d_sent_from", "Wysłano z (numer lub konto)"),
    ("d_contact_opt", "Kontakt (opcjonalnie)"),
    ("d_note_opt", "Notatka (opcjonalnie)"),
    ("d_submit_order", "Zapłaciłem, wyślij zamówienie"),
    ("d_order_confirm", "To wyśle identyfikator urządzenia, dodatek i dane płatności powyżej na serwer ARA. Nic nie jest tu pobierane. Naciśnij ponownie, aby potwierdzić."),
    ("d_order_send_now", "Potwierdź i wyślij"),
    ("d_check_status", "Sprawdź status zamówienia"),
    ("d_order_review", "W trakcie weryfikacji. Właściciel sprawdza płatność. Sprawdź status później."),
    ("d_order_approved", "Zatwierdzono. Kod aktywowano na tym urządzeniu."),
    ("d_order_rejected", "Zamówienie nie zostało zatwierdzone."),
    ("d_order_sending", "Wysyłanie zamówienia..."),
    ("d_order_err", "Nie udało się zakończyć zamówienia. Spróbuj później."),
];

const ST_PT: Table = &[
    ("d_buy_title", "Pagou manualmente? Envie o pedido"),
    ("d_device_id", "ID do seu dispositivo"),
    ("d_copy_id", "Copiar"),
    ("d_method", "Forma de pagamento"),
    ("d_m_other", "Outra"),
    ("d_sent_from", "Enviado de (número ou conta)"),
    ("d_contact_opt", "Contacto (opcional)"),
    ("d_note_opt", "Nota (opcional)"),
    ("d_submit_order", "Paguei, enviar pedido"),
    ("d_order_confirm", "Isto envia o ID do dispositivo, o complemento e os dados de pagamento acima para o servidor ARA. Nada é cobrado aqui. Prima de novo para confirmar."),
    ("d_order_send_now", "Confirmar e enviar"),
    ("d_check_status", "Verificar estado do pedido"),
    ("d_order_review", "Em análise. O proprietário está a verificar o pagamento. Verifique o estado mais tarde."),
    ("d_order_approved", "Aprovado. O código foi ativado neste dispositivo."),
    ("d_order_rejected", "O pedido não foi aprovado."),
    ("d_order_sending", "A enviar o pedido..."),
    ("d_order_err", "Não foi possível concluir o pedido. Tente mais tarde."),
];

const ST_RU: Table = &[
    ("d_buy_title", "Оплатили вручную? Отправьте заказ"),
    ("d_device_id", "ID вашего устройства"),
    ("d_copy_id", "Копировать"),
    ("d_method", "Способ оплаты"),
    ("d_m_other", "Другое"),
    ("d_sent_from", "Отправлено с (номер или счёт)"),
    ("d_contact_opt", "Контакт (необязательно)"),
    ("d_note_opt", "Заметка (необязательно)"),
    ("d_submit_order", "Я оплатил, отправить заказ"),
    ("d_order_confirm", "Это отправит ID устройства, дополнение и данные об оплате выше на сервер ARA. Здесь ничего не списывается. Нажмите ещё раз для подтверждения."),
    ("d_order_send_now", "Подтвердить и отправить"),
    ("d_check_status", "Проверить статус заказа"),
    ("d_order_review", "На проверке. Владелец проверяет вашу оплату. Проверьте статус позже."),
    ("d_order_approved", "Одобрено. Код активирован на этом устройстве."),
    ("d_order_rejected", "Заказ не одобрен."),
    ("d_order_sending", "Отправка заказа..."),
    ("d_order_err", "Не удалось завершить заказ. Попробуйте позже."),
];

const ST_SW: Table = &[
    ("d_buy_title", "Umelipa kwa mkono? Tuma oda yako"),
    ("d_device_id", "Kitambulisho cha kifaa chako"),
    ("d_copy_id", "Nakili"),
    ("d_method", "Njia ya malipo"),
    ("d_m_other", "Nyingine"),
    ("d_sent_from", "Imetumwa kutoka (nambari au akaunti)"),
    ("d_contact_opt", "Mawasiliano (hiari)"),
    ("d_note_opt", "Maelezo (hiari)"),
    ("d_submit_order", "Nimelipa, tuma oda"),
    ("d_order_confirm", "Hii inatuma kitambulisho cha kifaa, nyongeza na maelezo ya malipo hapo juu kwa seva ya ARA. Hakuna kinachotozwa hapa. Bonyeza tena kuthibitisha."),
    ("d_order_send_now", "Thibitisha na utume"),
    ("d_check_status", "Angalia hali ya oda"),
    ("d_order_review", "Inakaguliwa. Mmiliki anakagua malipo yako. Angalia hali tena baadaye."),
    ("d_order_approved", "Imeidhinishwa. Msimbo wako umewashwa kwenye kifaa hiki."),
    ("d_order_rejected", "Oda haikuidhinishwa."),
    ("d_order_sending", "Inatuma oda..."),
    ("d_order_err", "Oda haikukamilika. Jaribu tena baadaye."),
];

const ST_TR: Table = &[
    ("d_buy_title", "Elle mi ödediniz? Siparişi gönderin"),
    ("d_device_id", "Cihaz kimliğiniz"),
    ("d_copy_id", "Kopyala"),
    ("d_method", "Ödeme yöntemi"),
    ("d_m_other", "Diğer"),
    ("d_sent_from", "Gönderilen yer (numara veya hesap)"),
    ("d_contact_opt", "İletişim (isteğe bağlı)"),
    ("d_note_opt", "Not (isteğe bağlı)"),
    ("d_submit_order", "Ödedim, siparişi gönder"),
    ("d_order_confirm", "Bu işlem cihaz kimliğinizi, eklentiyi ve yukarıdaki ödeme bilgilerini ARA sunucusuna gönderir. Burada ücret alınmaz. Onaylamak için tekrar basın."),
    ("d_order_send_now", "Onayla ve gönder"),
    ("d_check_status", "Sipariş durumunu kontrol et"),
    ("d_order_review", "İnceleniyor. Sahibi ödemenizi kontrol ediyor. Durumu daha sonra tekrar kontrol edin."),
    ("d_order_approved", "Onaylandı. Kodunuz bu cihazda etkinleştirildi."),
    ("d_order_rejected", "Sipariş onaylanmadı."),
    ("d_order_sending", "Sipariş gönderiliyor..."),
    ("d_order_err", "Sipariş tamamlanamadı. Daha sonra tekrar deneyin."),
];

const ST_UK: Table = &[
    ("d_buy_title", "Оплатили вручну? Надішліть замовлення"),
    ("d_device_id", "ID вашого пристрою"),
    ("d_copy_id", "Копіювати"),
    ("d_method", "Спосіб оплати"),
    ("d_m_other", "Інше"),
    ("d_sent_from", "Надіслано з (номер або рахунок)"),
    ("d_contact_opt", "Контакт (необов'язково)"),
    ("d_note_opt", "Примітка (необов'язково)"),
    ("d_submit_order", "Я оплатив, надіслати замовлення"),
    ("d_order_confirm", "Це надішле ID пристрою, доповнення та дані про оплату вище на сервер ARA. Тут нічого не списується. Натисніть ще раз для підтвердження."),
    ("d_order_send_now", "Підтвердити й надіслати"),
    ("d_check_status", "Перевірити статус замовлення"),
    ("d_order_review", "На перевірці. Власник перевіряє вашу оплату. Перевірте статус пізніше."),
    ("d_order_approved", "Схвалено. Код активовано на цьому пристрої."),
    ("d_order_rejected", "Замовлення не схвалено."),
    ("d_order_sending", "Надсилання замовлення..."),
    ("d_order_err", "Не вдалося завершити замовлення. Спробуйте пізніше."),
];

const ST_UR: Table = &[
    ("d_buy_title", "دستی ادائیگی کی؟ آرڈر بھیجیں"),
    ("d_device_id", "آپ کے آلے کی شناخت"),
    ("d_copy_id", "کاپی"),
    ("d_method", "ادائیگی کا طریقہ"),
    ("d_m_other", "دیگر"),
    ("d_sent_from", "کہاں سے بھیجا (نمبر یا اکاؤنٹ)"),
    ("d_contact_opt", "رابطہ (اختیاری)"),
    ("d_note_opt", "نوٹ (اختیاری)"),
    ("d_submit_order", "میں نے ادائیگی کر دی، آرڈر بھیجیں"),
    ("d_order_confirm", "یہ آپ کے آلے کی شناخت، ایڈ آن اور اوپر کی ادائیگی کی تفصیل ARA سرور کو بھیجتا ہے۔ یہاں کچھ نہیں کٹتا۔ تصدیق کے لیے دوبارہ دبائیں۔"),
    ("d_order_send_now", "تصدیق کریں اور بھیجیں"),
    ("d_check_status", "آرڈر کی حالت دیکھیں"),
    ("d_order_review", "زیرِ جائزہ۔ مالک آپ کی ادائیگی چیک کر رہا ہے۔ حالت بعد میں دوبارہ دیکھیں۔"),
    ("d_order_approved", "منظور۔ آپ کا کوڈ اس آلے پر فعال ہو گیا۔"),
    ("d_order_rejected", "آرڈر منظور نہیں ہوا۔"),
    ("d_order_sending", "آرڈر بھیجا جا رہا ہے..."),
    ("d_order_err", "آرڈر مکمل نہ ہو سکا۔ بعد میں دوبارہ کوشش کریں۔"),
];

const ST_VI: Table = &[
    ("d_buy_title", "Đã thanh toán thủ công? Gửi đơn hàng"),
    ("d_device_id", "ID thiết bị của bạn"),
    ("d_copy_id", "Sao chép"),
    ("d_method", "Phương thức thanh toán"),
    ("d_m_other", "Khác"),
    ("d_sent_from", "Gửi từ (số hoặc tài khoản)"),
    ("d_contact_opt", "Liên hệ (tùy chọn)"),
    ("d_note_opt", "Ghi chú (tùy chọn)"),
    ("d_submit_order", "Tôi đã thanh toán, gửi đơn"),
    ("d_order_confirm", "Thao tác này gửi ID thiết bị, tiện ích và thông tin thanh toán ở trên đến máy chủ ARA. Không có khoản nào bị trừ ở đây. Nhấn lần nữa để xác nhận."),
    ("d_order_send_now", "Xác nhận và gửi"),
    ("d_check_status", "Kiểm tra trạng thái đơn"),
    ("d_order_review", "Đang xem xét. Chủ sở hữu đang kiểm tra khoản thanh toán. Hãy kiểm tra lại sau."),
    ("d_order_approved", "Đã duyệt. Mã của bạn đã được kích hoạt trên thiết bị này."),
    ("d_order_rejected", "Đơn hàng không được duyệt."),
    ("d_order_sending", "Đang gửi đơn hàng..."),
    ("d_order_err", "Không thể hoàn tất đơn hàng. Hãy thử lại sau."),
];

const ST_ZH: Table = &[
    ("d_buy_title", "已手动付款？发送订单"),
    ("d_device_id", "你的设备 ID"),
    ("d_copy_id", "复制"),
    ("d_method", "付款方式"),
    ("d_m_other", "其他"),
    ("d_sent_from", "付款来源（号码或账户）"),
    ("d_contact_opt", "联系方式（可选）"),
    ("d_note_opt", "备注（可选）"),
    ("d_submit_order", "我已付款，发送订单"),
    ("d_order_confirm", "这会把你的设备 ID、附加组件和上方的付款信息发送到 ARA 服务器。这里不会扣款。再按一次确认。"),
    ("d_order_send_now", "确认并发送"),
    ("d_check_status", "查看订单状态"),
    ("d_order_review", "审核中。所有者正在核对你的付款。请稍后再查看订单状态。"),
    ("d_order_approved", "已批准。你的代码已在此设备上激活。"),
    ("d_order_rejected", "订单未获批准。"),
    ("d_order_sending", "正在发送订单..."),
    ("d_order_err", "订单无法完成。请稍后再试。"),
];

const ST_TABLES: &[(&str, Table)] = &[
    ("ar", ST_AR),
    ("bn", ST_BN),
    ("de", ST_DE),
    ("el", ST_EL),
    ("en", ST_EN),
    ("es", ST_ES),
    ("fa", ST_FA),
    ("fr", ST_FR),
    ("hi", ST_HI),
    ("id", ST_ID),
    ("it", ST_IT),
    ("ja", ST_JA),
    ("ko", ST_KO),
    ("ms", ST_MS),
    ("nl", ST_NL),
    ("pl", ST_PL),
    ("pt", ST_PT),
    ("ru", ST_RU),
    ("sw", ST_SW),
    ("tr", ST_TR),
    ("uk", ST_UK),
    ("ur", ST_UR),
    ("vi", ST_VI),
    ("zh", ST_ZH),
];

const CU_AR: Table = &[
    ("d_currency_label", "العملة"),
    ("d_currency_auto", "تلقائي (من منطقة ويندوز)"),
];

const CU_BN: Table = &[
    ("d_currency_label", "মুদ্রা"),
    ("d_currency_auto", "স্বয়ংক্রিয় (Windows অঞ্চল অনুযায়ী)"),
];

const CU_DE: Table = &[
    ("d_currency_label", "Währung"),
    ("d_currency_auto", "Automatisch (aus der Windows-Region)"),
];

const CU_EL: Table = &[
    ("d_currency_label", "Νόμισμα"),
    ("d_currency_auto", "Αυτόματα (από την περιοχή των Windows)"),
];

const CU_EN: Table = &[
    ("d_currency_label", "Currency"),
    ("d_currency_auto", "Automatic (from the Windows region)"),
];

const CU_ES: Table = &[
    ("d_currency_label", "Moneda"),
    ("d_currency_auto", "Automática (según la región de Windows)"),
];

const CU_FA: Table = &[
    ("d_currency_label", "واحد پول"),
    ("d_currency_auto", "خودکار (از منطقه ویندوز)"),
];

const CU_FR: Table = &[
    ("d_currency_label", "Devise"),
    ("d_currency_auto", "Automatique (selon la région Windows)"),
];

const CU_HI: Table = &[
    ("d_currency_label", "मुद्रा"),
    ("d_currency_auto", "स्वचालित (Windows क्षेत्र से)"),
];

const CU_ID: Table = &[
    ("d_currency_label", "Mata uang"),
    ("d_currency_auto", "Otomatis (dari wilayah Windows)"),
];

const CU_IT: Table = &[
    ("d_currency_label", "Valuta"),
    ("d_currency_auto", "Automatica (dall'area geografica di Windows)"),
];

const CU_JA: Table = &[
    ("d_currency_label", "通貨"),
    ("d_currency_auto", "自動（Windows の地域から）"),
];

const CU_KO: Table = &[
    ("d_currency_label", "통화"),
    ("d_currency_auto", "자동(Windows 지역 기준)"),
];

const CU_MS: Table = &[
    ("d_currency_label", "Mata wang"),
    ("d_currency_auto", "Automatik (daripada rantau Windows)"),
];

const CU_NL: Table = &[
    ("d_currency_label", "Valuta"),
    ("d_currency_auto", "Automatisch (uit de Windows-regio)"),
];

const CU_PL: Table = &[
    ("d_currency_label", "Waluta"),
    ("d_currency_auto", "Automatycznie (z regionu Windows)"),
];

const CU_PT: Table = &[
    ("d_currency_label", "Moeda"),
    ("d_currency_auto", "Automática (da região do Windows)"),
];

const CU_RU: Table = &[
    ("d_currency_label", "Валюта"),
    ("d_currency_auto", "Автоматически (по региону Windows)"),
];

const CU_SW: Table = &[
    ("d_currency_label", "Sarafu"),
    ("d_currency_auto", "Kiotomatiki (kutoka eneo la Windows)"),
];

const CU_TR: Table = &[
    ("d_currency_label", "Para birimi"),
    ("d_currency_auto", "Otomatik (Windows bölgesinden)"),
];

const CU_UK: Table = &[
    ("d_currency_label", "Валюта"),
    ("d_currency_auto", "Автоматично (за регіоном Windows)"),
];

const CU_UR: Table = &[
    ("d_currency_label", "کرنسی"),
    ("d_currency_auto", "خودکار (ونڈوز ریجن سے)"),
];

const CU_VI: Table = &[
    ("d_currency_label", "Tiền tệ"),
    ("d_currency_auto", "Tự động (theo khu vực Windows)"),
];

const CU_ZH: Table = &[
    ("d_currency_label", "货币"),
    ("d_currency_auto", "自动（根据 Windows 地区）"),
];

const CU_TABLES: &[(&str, Table)] = &[
    ("ar", CU_AR),
    ("bn", CU_BN),
    ("de", CU_DE),
    ("el", CU_EL),
    ("en", CU_EN),
    ("es", CU_ES),
    ("fa", CU_FA),
    ("fr", CU_FR),
    ("hi", CU_HI),
    ("id", CU_ID),
    ("it", CU_IT),
    ("ja", CU_JA),
    ("ko", CU_KO),
    ("ms", CU_MS),
    ("nl", CU_NL),
    ("pl", CU_PL),
    ("pt", CU_PT),
    ("ru", CU_RU),
    ("sw", CU_SW),
    ("tr", CU_TR),
    ("uk", CU_UK),
    ("ur", CU_UR),
    ("vi", CU_VI),
    ("zh", CU_ZH),
];

const EX_AR: Table = &[
    ("d_store_until", "مملوك حتى"),
    ("d_store_expired", "انتهى في"),
    ("d_store_code_expired", "انتهت صلاحية هذا الكود. اطلب كودًا جديدًا."),
];

const EX_BN: Table = &[
    ("d_store_until", "মেয়াদ শেষ"),
    ("d_store_expired", "মেয়াদ শেষ হয়েছে"),
    ("d_store_code_expired", "এই কোডের মেয়াদ ইতিমধ্যে শেষ। নতুন অর্ডার করুন।"),
];

const EX_DE: Table = &[
    ("d_store_until", "Gültig bis"),
    ("d_store_expired", "Abgelaufen am"),
    ("d_store_code_expired", "Dieser Code ist bereits abgelaufen. Bestelle einen neuen."),
];

const EX_EL: Table = &[
    ("d_store_until", "Ισχύει έως"),
    ("d_store_expired", "Έληξε στις"),
    ("d_store_code_expired", "Αυτός ο κωδικός έχει ήδη λήξει. Παραγγείλτε νέο."),
];

const EX_EN: Table = &[
    ("d_store_until", "Owned until"),
    ("d_store_expired", "Expired on"),
    ("d_store_code_expired", "This code has already expired. Order a new one."),
];

const EX_ES: Table = &[
    ("d_store_until", "Válido hasta"),
    ("d_store_expired", "Caducó el"),
    ("d_store_code_expired", "Este código ya caducó. Pide uno nuevo."),
];

const EX_FA: Table = &[
    ("d_store_until", "معتبر تا"),
    ("d_store_expired", "منقضی شد در"),
    ("d_store_code_expired", "این کد قبلاً منقضی شده است. کد جدید سفارش دهید."),
];

const EX_FR: Table = &[
    ("d_store_until", "Valable jusqu'au"),
    ("d_store_expired", "Expiré le"),
    ("d_store_code_expired", "Ce code a déjà expiré. Commandez-en un nouveau."),
];

const EX_HI: Table = &[
    ("d_store_until", "इस तारीख तक मान्य"),
    ("d_store_expired", "समाप्त हुआ"),
    ("d_store_code_expired", "यह कोड पहले ही समाप्त हो चुका है। नया ऑर्डर करें।"),
];

const EX_ID: Table = &[
    ("d_store_until", "Berlaku sampai"),
    ("d_store_expired", "Kedaluwarsa pada"),
    ("d_store_code_expired", "Kode ini sudah kedaluwarsa. Pesan kode baru."),
];

const EX_IT: Table = &[
    ("d_store_until", "Valido fino al"),
    ("d_store_expired", "Scaduto il"),
    ("d_store_code_expired", "Questo codice è già scaduto. Ordinane uno nuovo."),
];

const EX_JA: Table = &[
    ("d_store_until", "有効期限"),
    ("d_store_expired", "期限切れ:"),
    ("d_store_code_expired", "このコードは既に期限切れです。新しく注文してください。"),
];

const EX_KO: Table = &[
    ("d_store_until", "만료일"),
    ("d_store_expired", "만료일:"),
    ("d_store_code_expired", "이 코드는 이미 만료되었습니다. 새로 주문하세요."),
];

const EX_MS: Table = &[
    ("d_store_until", "Sah sehingga"),
    ("d_store_expired", "Tamat tempoh pada"),
    ("d_store_code_expired", "Kod ini sudah tamat tempoh. Buat pesanan baru."),
];

const EX_NL: Table = &[
    ("d_store_until", "Geldig tot"),
    ("d_store_expired", "Verlopen op"),
    ("d_store_code_expired", "Deze code is al verlopen. Bestel een nieuwe."),
];

const EX_PL: Table = &[
    ("d_store_until", "Ważne do"),
    ("d_store_expired", "Wygasło"),
    ("d_store_code_expired", "Ten kod już wygasł. Zamów nowy."),
];

const EX_PT: Table = &[
    ("d_store_until", "Válido até"),
    ("d_store_expired", "Expirou em"),
    ("d_store_code_expired", "Este código já expirou. Peça um novo."),
];

const EX_RU: Table = &[
    ("d_store_until", "Действует до"),
    ("d_store_expired", "Истекло"),
    ("d_store_code_expired", "Срок действия этого кода уже истёк. Закажите новый."),
];

const EX_SW: Table = &[
    ("d_store_until", "Inatumika hadi"),
    ("d_store_expired", "Ilikwisha tarehe"),
    ("d_store_code_expired", "Msimbo huu umeisha muda. Agiza mpya."),
];

const EX_TR: Table = &[
    ("d_store_until", "Geçerlilik sonu"),
    ("d_store_expired", "Süresi doldu:"),
    ("d_store_code_expired", "Bu kodun süresi zaten dolmuş. Yenisini sipariş edin."),
];

const EX_UK: Table = &[
    ("d_store_until", "Діє до"),
    ("d_store_expired", "Закінчилося"),
    ("d_store_code_expired", "Термін дії цього коду вже минув. Замовте новий."),
];

const EX_UR: Table = &[
    ("d_store_until", "میعاد تک"),
    ("d_store_expired", "میعاد ختم ہوئی"),
    ("d_store_code_expired", "اس کوڈ کی میعاد پہلے ہی ختم ہو چکی ہے۔ نیا آرڈر کریں۔"),
];

const EX_VI: Table = &[
    ("d_store_until", "Có hiệu lực đến"),
    ("d_store_expired", "Đã hết hạn vào"),
    ("d_store_code_expired", "Mã này đã hết hạn. Hãy đặt mã mới."),
];

const EX_ZH: Table = &[
    ("d_store_until", "有效期至"),
    ("d_store_expired", "已于以下日期到期"),
    ("d_store_code_expired", "此代码已过期。请重新订购。"),
];

const EX_TABLES: &[(&str, Table)] = &[
    ("ar", EX_AR),
    ("bn", EX_BN),
    ("de", EX_DE),
    ("el", EX_EL),
    ("en", EX_EN),
    ("es", EX_ES),
    ("fa", EX_FA),
    ("fr", EX_FR),
    ("hi", EX_HI),
    ("id", EX_ID),
    ("it", EX_IT),
    ("ja", EX_JA),
    ("ko", EX_KO),
    ("ms", EX_MS),
    ("nl", EX_NL),
    ("pl", EX_PL),
    ("pt", EX_PT),
    ("ru", EX_RU),
    ("sw", EX_SW),
    ("tr", EX_TR),
    ("uk", EX_UK),
    ("ur", EX_UR),
    ("vi", EX_VI),
    ("zh", EX_ZH),
];

const PC_AR: Table = &[
    ("d_clip_chip", "اسأل عمّا نسخته"),
    ("d_clip_heading", "النص المنسوخ:"),
    ("d_clip_empty", "لا يوجد ما يُضاف: الحافظة لا تحتوي نصًا."),
    ("d_clip_cut", "النص طويل: تم تجاهل آخر {n} حرفًا."),
    ("d_clip_hidden", "تم إخفاء {n} جزء يشبه الأسرار."),
];

const PC_BN: Table = &[
    ("d_clip_chip", "কপি করা বিষয়ে জিজ্ঞাসা করুন"),
    ("d_clip_heading", "কপি করা লেখা:"),
    ("d_clip_empty", "যোগ করার কিছু নেই: ক্লিপবোর্ডে লেখা নেই।"),
    ("d_clip_cut", "দীর্ঘ লেখা: শেষের {n}টি অক্ষর বাদ দেওয়া হয়েছে।"),
    ("d_clip_hidden", "গোপন তথ্যের মতো {n}টি অংশ লুকানো হয়েছে।"),
];

const PC_DE: Table = &[
    ("d_clip_chip", "Frag zur Kopie"),
    ("d_clip_heading", "Kopierter Text:"),
    ("d_clip_empty", "Nichts hinzuzufügen: Die Zwischenablage enthält keinen Text."),
    ("d_clip_cut", "Langer Text: die letzten {n} Zeichen wurden weggelassen."),
    ("d_clip_hidden", "{n} geheimnisähnliche Teile wurden ausgeblendet."),
];

const PC_EL: Table = &[
    ("d_clip_chip", "Ρώτα για ό,τι αντέγραψα"),
    ("d_clip_heading", "Αντιγραμμένο κείμενο:"),
    ("d_clip_empty", "Δεν υπάρχει τίποτα να προστεθεί: το πρόχειρο δεν έχει κείμενο."),
    ("d_clip_cut", "Μεγάλο κείμενο: οι τελευταίοι {n} χαρακτήρες παραλείφθηκαν."),
    ("d_clip_hidden", "Αποκρύφθηκαν {n} τμήματα που μοιάζουν με μυστικά."),
];

const PC_EN: Table = &[
    ("d_clip_chip", "Ask about my copy"),
    ("d_clip_heading", "Copied text:"),
    ("d_clip_empty", "Nothing to add: the clipboard has no text."),
    ("d_clip_cut", "Long text: the last {n} characters were left out."),
    ("d_clip_hidden", "{n} secret-looking part(s) were hidden."),
];

const PC_ES: Table = &[
    ("d_clip_chip", "Preguntar sobre lo copiado"),
    ("d_clip_heading", "Texto copiado:"),
    ("d_clip_empty", "Nada que añadir: el portapapeles no tiene texto."),
    ("d_clip_cut", "Texto largo: se omitieron los últimos {n} caracteres."),
    ("d_clip_hidden", "Se ocultaron {n} parte(s) que parecen secretos."),
];

const PC_FA: Table = &[
    ("d_clip_chip", "درباره کپی‌شده بپرس"),
    ("d_clip_heading", "متن کپی‌شده:"),
    ("d_clip_empty", "چیزی برای افزودن نیست: کلیپ‌بورد متن ندارد."),
    ("d_clip_cut", "متن طولانی: {n} نویسه آخر کنار گذاشته شد."),
    ("d_clip_hidden", "{n} بخش شبیه رمز پنهان شد."),
];

const PC_FR: Table = &[
    ("d_clip_chip", "Questionner ma copie"),
    ("d_clip_heading", "Texte copié :"),
    ("d_clip_empty", "Rien à ajouter : le presse-papiers ne contient pas de texte."),
    ("d_clip_cut", "Texte long : les {n} derniers caractères ont été omis."),
    ("d_clip_hidden", "{n} élément(s) ressemblant à un secret masqué(s)."),
];

const PC_HI: Table = &[
    ("d_clip_chip", "कॉपी की गई चीज़ के बारे में पूछें"),
    ("d_clip_heading", "कॉपी किया गया पाठ:"),
    ("d_clip_empty", "जोड़ने को कुछ नहीं: क्लिपबोर्ड में पाठ नहीं है।"),
    ("d_clip_cut", "लंबा पाठ: अंतिम {n} अक्षर छोड़ दिए गए।"),
    ("d_clip_hidden", "{n} गोपनीय जैसे भाग छिपाए गए।"),
];

const PC_ID: Table = &[
    ("d_clip_chip", "Tanya soal salinan saya"),
    ("d_clip_heading", "Teks yang disalin:"),
    ("d_clip_empty", "Tidak ada yang ditambahkan: papan klip tidak berisi teks."),
    ("d_clip_cut", "Teks panjang: {n} karakter terakhir dilewati."),
    ("d_clip_hidden", "{n} bagian yang mirip rahasia disembunyikan."),
];

const PC_IT: Table = &[
    ("d_clip_chip", "Chiedi della copia"),
    ("d_clip_heading", "Testo copiato:"),
    ("d_clip_empty", "Niente da aggiungere: gli appunti non contengono testo."),
    ("d_clip_cut", "Testo lungo: gli ultimi {n} caratteri sono stati omessi."),
    ("d_clip_hidden", "{n} parte/i simili a segreti nascoste."),
];

const PC_JA: Table = &[
    ("d_clip_chip", "コピーした内容について聞く"),
    ("d_clip_heading", "コピーしたテキスト:"),
    ("d_clip_empty", "追加するものがありません。クリップボードにテキストがありません。"),
    ("d_clip_cut", "長いテキスト: 最後の {n} 文字を省きました。"),
    ("d_clip_hidden", "機密に見える部分を {n} 件隠しました。"),
];

const PC_KO: Table = &[
    ("d_clip_chip", "복사한 내용 물어보기"),
    ("d_clip_heading", "복사한 텍스트:"),
    ("d_clip_empty", "추가할 내용이 없습니다. 클립보드에 텍스트가 없습니다."),
    ("d_clip_cut", "긴 텍스트: 마지막 {n}자는 제외했습니다."),
    ("d_clip_hidden", "비밀로 보이는 부분 {n}개를 숨겼습니다."),
];

const PC_MS: Table = &[
    ("d_clip_chip", "Tanya tentang salinan saya"),
    ("d_clip_heading", "Teks yang disalin:"),
    ("d_clip_empty", "Tiada apa untuk ditambah: papan keratan tiada teks."),
    ("d_clip_cut", "Teks panjang: {n} aksara terakhir ditinggalkan."),
    ("d_clip_hidden", "{n} bahagian yang menyerupai rahsia disembunyikan."),
];

const PC_NL: Table = &[
    ("d_clip_chip", "Vraag over mijn kopie"),
    ("d_clip_heading", "Gekopieerde tekst:"),
    ("d_clip_empty", "Niets toe te voegen: het klembord bevat geen tekst."),
    ("d_clip_cut", "Lange tekst: de laatste {n} tekens zijn weggelaten."),
    ("d_clip_hidden", "{n} geheimachtige deel(en) verborgen."),
];

const PC_PL: Table = &[
    ("d_clip_chip", "Zapytaj o skopiowane"),
    ("d_clip_heading", "Skopiowany tekst:"),
    ("d_clip_empty", "Brak czego dodać: schowek nie zawiera tekstu."),
    ("d_clip_cut", "Długi tekst: pominięto ostatnie {n} znaków."),
    ("d_clip_hidden", "Ukryto fragmenty podobne do sekretów: {n}."),
];

const PC_PT: Table = &[
    ("d_clip_chip", "Perguntar sobre a cópia"),
    ("d_clip_heading", "Texto copiado:"),
    ("d_clip_empty", "Nada a adicionar: a área de transferência não tem texto."),
    ("d_clip_cut", "Texto longo: os últimos {n} caracteres foram omitidos."),
    ("d_clip_hidden", "{n} parte(s) parecida(s) com segredos foram ocultadas."),
];

const PC_RU: Table = &[
    ("d_clip_chip", "Спросить о скопированном"),
    ("d_clip_heading", "Скопированный текст:"),
    ("d_clip_empty", "Нечего добавить: в буфере нет текста."),
    ("d_clip_cut", "Длинный текст: последние {n} симв. пропущены."),
    ("d_clip_hidden", "Скрыто частей, похожих на секреты: {n}."),
];

const PC_SW: Table = &[
    ("d_clip_chip", "Uliza kuhusu nilichonakili"),
    ("d_clip_heading", "Maandishi yaliyonakiliwa:"),
    ("d_clip_empty", "Hakuna cha kuongeza: ubao wa kunakili hauna maandishi."),
    ("d_clip_cut", "Maandishi marefu: herufi {n} za mwisho ziliachwa."),
    ("d_clip_hidden", "Sehemu {n} zinazofanana na siri zimefichwa."),
];

const PC_TR: Table = &[
    ("d_clip_chip", "Kopyaladığım hakkında sor"),
    ("d_clip_heading", "Kopyalanan metin:"),
    ("d_clip_empty", "Eklenecek bir şey yok: panoda metin yok."),
    ("d_clip_cut", "Uzun metin: son {n} karakter dışarıda bırakıldı."),
    ("d_clip_hidden", "Gizli bilgiye benzeyen {n} bölüm gizlendi."),
];

const PC_UK: Table = &[
    ("d_clip_chip", "Запитати про скопійоване"),
    ("d_clip_heading", "Скопійований текст:"),
    ("d_clip_empty", "Нічого додати: у буфері немає тексту."),
    ("d_clip_cut", "Довгий текст: останні {n} символів пропущено."),
    ("d_clip_hidden", "Приховано частин, схожих на секрети: {n}."),
];

const PC_UR: Table = &[
    ("d_clip_chip", "کاپی کی گئی چیز کے بارے میں پوچھیں"),
    ("d_clip_heading", "کاپی شدہ متن:"),
    ("d_clip_empty", "شامل کرنے کو کچھ نہیں: کلپ بورڈ میں متن نہیں ہے۔"),
    ("d_clip_cut", "لمبا متن: آخری {n} حروف چھوڑ دیے گئے۔"),
    ("d_clip_hidden", "رازوں جیسے {n} حصے چھپا دیے گئے۔"),
];

const PC_VI: Table = &[
    ("d_clip_chip", "Hỏi về nội dung đã sao chép"),
    ("d_clip_heading", "Văn bản đã sao chép:"),
    ("d_clip_empty", "Không có gì để thêm: bộ nhớ tạm không có văn bản."),
    ("d_clip_cut", "Văn bản dài: {n} ký tự cuối đã bị bỏ qua."),
    ("d_clip_hidden", "Đã ẩn {n} phần giống bí mật."),
];

const PC_ZH: Table = &[
    ("d_clip_chip", "询问我复制的内容"),
    ("d_clip_heading", "复制的文本："),
    ("d_clip_empty", "没有可添加的内容：剪贴板中没有文本。"),
    ("d_clip_cut", "文本过长：最后 {n} 个字符已省略。"),
    ("d_clip_hidden", "已隐藏 {n} 处疑似机密的内容。"),
];

const AB_AR: Table = &[
    ("d_about_title", "حول"),
    ("d_about_tagline", "مساعدك العربي أولاً، يعمل بدون إنترنت"),
    ("d_about_version", "الإصدار {v}"),
    ("d_about_privacy", "محادثاتك تبقى على هذا الكمبيوتر. تُستخدم الشبكة فقط لتنزيل النماذج والإضافات التي تختارها، ولميزات السحابة التي تشغّلها بنفسك."),
    ("d_about_ceos", "المؤسسون المشاركون (Co-CEOs)"),
    ("d_about_ceo1", "إبراهيم زين"),
    ("d_about_ceo2", "علاء محمود"),
    ("d_about_licenses", "التراخيص مفتوحة المصدر"),
];

const AB_BN: Table = &[
    ("d_about_title", "সম্পর্কে"),
    ("d_about_tagline", "আপনার অফলাইন, আরবি-প্রথম সহকারী"),
    ("d_about_version", "সংস্করণ {v}"),
    ("d_about_privacy", "আপনার চ্যাট এই কম্পিউটারেই থাকে। নেটওয়ার্ক শুধু আপনার বেছে নেওয়া মডেল ও অ্যাড-অন ডাউনলোডে এবং আপনার চালু করা ক্লাউড ফিচারে ব্যবহার হয়।"),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "ওপেন সোর্স লাইসেন্স"),
];

const AB_DE: Table = &[
    ("d_about_title", "Über"),
    ("d_about_tagline", "Dein Offline-Assistent mit Arabisch zuerst"),
    ("d_about_version", "Version {v}"),
    ("d_about_privacy", "Deine Chats bleiben auf diesem Computer. Das Netzwerk wird nur für Modelle und Add-ons genutzt, die du wählst, und für Cloud-Funktionen, die du selbst einschaltest."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Open-Source-Lizenzen"),
];

const AB_EL: Table = &[
    ("d_about_title", "Σχετικά"),
    ("d_about_tagline", "Ο εκτός σύνδεσης βοηθός σας, με προτεραιότητα στα αραβικά"),
    ("d_about_version", "Έκδοση {v}"),
    ("d_about_privacy", "Οι συνομιλίες σου μένουν σε αυτόν τον υπολογιστή. Το δίκτυο χρησιμοποιείται μόνο για μοντέλα και πρόσθετα που επιλέγεις και για λειτουργίες cloud που ενεργοποιείς εσύ."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Άδειες ανοιχτού κώδικα"),
];

const AB_EN: Table = &[
    ("d_about_title", "About"),
    ("d_about_tagline", "Your offline, Arabic-first assistant"),
    ("d_about_version", "Version {v}"),
    ("d_about_privacy", "Your chats stay on this computer. The network is used only to download models and add-ons you choose, and for cloud features you switch on yourself."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Open-source licenses"),
];

const AB_ES: Table = &[
    ("d_about_title", "Acerca de"),
    ("d_about_tagline", "Tu asistente sin conexión, con el árabe primero"),
    ("d_about_version", "Versión {v}"),
    ("d_about_privacy", "Tus chats se quedan en este ordenador. La red solo se usa para descargar los modelos y complementos que eliges y para las funciones en la nube que activas tú."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Licencias de código abierto"),
];

const AB_FA: Table = &[
    ("d_about_title", "درباره"),
    ("d_about_tagline", "دستیار آفلاین شما، با اولویت عربی"),
    ("d_about_version", "نسخه {v}"),
    ("d_about_privacy", "گفتگوهای تو روی همین رایانه می‌ماند. شبکه فقط برای دانلود مدل‌ها و افزونه‌هایی که انتخاب می‌کنی و برای قابلیت‌های ابری که خودت روشن می‌کنی استفاده می‌شود."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "مجوزهای متن‌باز"),
];

const AB_FR: Table = &[
    ("d_about_title", "À propos"),
    ("d_about_tagline", "Votre assistant hors ligne, l\'arabe d\'abord"),
    ("d_about_version", "Version {v}"),
    ("d_about_privacy", "Vos discussions restent sur cet ordinateur. Le réseau sert uniquement à télécharger les modèles et modules que vous choisissez, et aux fonctions cloud que vous activez vous-même."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Licences open source"),
];

const AB_HI: Table = &[
    ("d_about_title", "परिचय"),
    ("d_about_tagline", "आपका ऑफ़लाइन सहायक, अरबी पहले"),
    ("d_about_version", "संस्करण {v}"),
    ("d_about_privacy", "आपकी चैट इसी कंप्यूटर पर रहती हैं। नेटवर्क सिर्फ़ आपके चुने मॉडल और ऐड-ऑन डाउनलोड करने और आपके चालू किए क्लाउड फ़ीचर के लिए इस्तेमाल होता है।"),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "ओपन-सोर्स लाइसेंस"),
];

const AB_ID: Table = &[
    ("d_about_title", "Tentang"),
    ("d_about_tagline", "Asisten offline Anda, mengutamakan bahasa Arab"),
    ("d_about_version", "Versi {v}"),
    ("d_about_privacy", "Obrolanmu tetap di komputer ini. Jaringan hanya dipakai untuk mengunduh model dan add-on pilihanmu, serta fitur cloud yang kamu aktifkan sendiri."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Lisensi sumber terbuka"),
];

const AB_IT: Table = &[
    ("d_about_title", "Informazioni"),
    ("d_about_tagline", "Il tuo assistente offline, prima di tutto in arabo"),
    ("d_about_version", "Versione {v}"),
    ("d_about_privacy", "Le tue chat restano su questo computer. La rete serve solo per scaricare i modelli e i componenti che scegli e per le funzioni cloud che attivi tu."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Licenze open source"),
];

const AB_JA: Table = &[
    ("d_about_title", "このアプリについて"),
    ("d_about_tagline", "アラビア語を第一に考えた、オフラインのアシスタント"),
    ("d_about_version", "バージョン {v}"),
    ("d_about_privacy", "チャットはこのパソコンに残ります。ネットワークは、あなたが選んだモデルやアドオンのダウンロードと、あなたがオンにしたクラウド機能にのみ使われます。"),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "オープンソースライセンス"),
];

const AB_KO: Table = &[
    ("d_about_title", "정보"),
    ("d_about_tagline", "아랍어를 우선하는 오프라인 어시스턴트"),
    ("d_about_version", "버전 {v}"),
    ("d_about_privacy", "대화는 이 컴퓨터에 남습니다. 네트워크는 직접 고른 모델과 애드온을 내려받을 때와 직접 켠 클라우드 기능에만 쓰입니다."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "오픈소스 라이선스"),
];

const AB_MS: Table = &[
    ("d_about_title", "Tentang"),
    ("d_about_tagline", "Pembantu luar talian anda, mengutamakan bahasa Arab"),
    ("d_about_version", "Versi {v}"),
    ("d_about_privacy", "Sembangmu kekal pada komputer ini. Rangkaian hanya digunakan untuk memuat turun model dan add-on pilihanmu, dan untuk ciri awan yang kamu hidupkan sendiri."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Lesen sumber terbuka"),
];

const AB_NL: Table = &[
    ("d_about_title", "Over"),
    ("d_about_tagline", "Je offline assistent, eerst Arabisch"),
    ("d_about_version", "Versie {v}"),
    ("d_about_privacy", "Je chats blijven op deze computer. Het netwerk wordt alleen gebruikt om modellen en add-ons te downloaden die je kiest, en voor cloudfuncties die je zelf aanzet."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Open-sourcelicenties"),
];

const AB_PL: Table = &[
    ("d_about_title", "O aplikacji"),
    ("d_about_tagline", "Twój asystent offline, najpierw po arabsku"),
    ("d_about_version", "Wersja {v}"),
    ("d_about_privacy", "Twoje rozmowy zostają na tym komputerze. Sieć służy tylko do pobierania wybranych przez Ciebie modeli i dodatków oraz funkcji w chmurze, które sam włączysz."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Licencje open source"),
];

const AB_PT: Table = &[
    ("d_about_title", "Sobre"),
    ("d_about_tagline", "O seu assistente offline, com o árabe em primeiro lugar"),
    ("d_about_version", "Versão {v}"),
    ("d_about_privacy", "Suas conversas ficam neste computador. A rede só é usada para baixar os modelos e complementos que você escolhe e para os recursos na nuvem que você ativa."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Licenças de código aberto"),
];

const AB_RU: Table = &[
    ("d_about_title", "О программе"),
    ("d_about_tagline", "Ваш офлайн-ассистент с упором на арабский"),
    ("d_about_version", "Версия {v}"),
    ("d_about_privacy", "Твои чаты остаются на этом компьютере. Сеть используется только для загрузки выбранных тобой моделей и дополнений и для облачных функций, которые ты включаешь сам."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Лицензии с открытым кодом"),
];

const AB_SW: Table = &[
    ("d_about_title", "Kuhusu"),
    ("d_about_tagline", "Msaidizi wako wa nje ya mtandao, Kiarabu kwanza"),
    ("d_about_version", "Toleo {v}"),
    ("d_about_privacy", "Mazungumzo yako yanabaki kwenye kompyuta hii. Mtandao hutumika tu kupakua miundo na viongezi unavyochagua, na kwa huduma za wingu unazowasha mwenyewe."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Leseni za chanzo huria"),
];

const AB_TR: Table = &[
    ("d_about_title", "Hakkında"),
    ("d_about_tagline", "Çevrimdışı, önce Arapça asistanınız"),
    ("d_about_version", "Sürüm {v}"),
    ("d_about_privacy", "Sohbetlerin bu bilgisayarda kalır. Ağ yalnızca seçtiğin modelleri ve eklentileri indirmek ve kendi açtığın bulut özellikleri için kullanılır."),
    ("d_about_ceos", "Eş CEO’lar"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Açık kaynak lisansları"),
];

const AB_UK: Table = &[
    ("d_about_title", "Про програму"),
    ("d_about_tagline", "Ваш офлайн-асистент з пріоритетом арабської"),
    ("d_about_version", "Версія {v}"),
    ("d_about_privacy", "Твої чати лишаються на цьому комп'ютері. Мережа використовується лише для завантаження обраних тобою моделей і додатків та хмарних функцій, які ти вмикаєш сам."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Ліцензії відкритого коду"),
];

const AB_UR: Table = &[
    ("d_about_title", "تعارف"),
    ("d_about_tagline", "آپ کا آف لائن، عربی کو ترجیح دینے والا معاون"),
    ("d_about_version", "ورژن {v}"),
    ("d_about_privacy", "آپ کی چیٹس اسی کمپیوٹر پر رہتی ہیں۔ نیٹ ورک صرف آپ کے چنے ہوئے ماڈلز اور ایڈ آنز ڈاؤن لوڈ کرنے اور آپ کے آن کیے ہوئے کلاؤڈ فیچرز کے لیے استعمال ہوتا ہے۔"),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "اوپن سورس لائسنس"),
];

const AB_VI: Table = &[
    ("d_about_title", "Giới thiệu"),
    ("d_about_tagline", "Trợ lý ngoại tuyến của bạn, ưu tiên tiếng Ả Rập"),
    ("d_about_version", "Phiên bản {v}"),
    ("d_about_privacy", "Cuộc trò chuyện của bạn nằm trên máy tính này. Mạng chỉ dùng để tải mô hình và tiện ích bạn chọn, và cho tính năng đám mây do chính bạn bật."),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "Giấy phép mã nguồn mở"),
];

const AB_ZH: Table = &[
    ("d_about_title", "关于"),
    ("d_about_tagline", "你的离线阿拉伯语优先助手"),
    ("d_about_version", "版本 {v}"),
    ("d_about_privacy", "你的聊天保存在这台电脑上。网络只用于下载你选择的模型和扩展，以及你自己开启的云功能。"),
    ("d_about_ceos", "Co-CEOs"),
    ("d_about_ceo1", "Ibrahim Zein"),
    ("d_about_ceo2", "Alaa Mahmoud"),
    ("d_about_licenses", "开源许可"),
];

const AB_TABLES: &[(&str, Table)] = &[
    ("ar", AB_AR),
    ("bn", AB_BN),
    ("de", AB_DE),
    ("el", AB_EL),
    ("en", AB_EN),
    ("es", AB_ES),
    ("fa", AB_FA),
    ("fr", AB_FR),
    ("hi", AB_HI),
    ("id", AB_ID),
    ("it", AB_IT),
    ("ja", AB_JA),
    ("ko", AB_KO),
    ("ms", AB_MS),
    ("nl", AB_NL),
    ("pl", AB_PL),
    ("pt", AB_PT),
    ("ru", AB_RU),
    ("sw", AB_SW),
    ("tr", AB_TR),
    ("uk", AB_UK),
    ("ur", AB_UR),
    ("vi", AB_VI),
    ("zh", AB_ZH),
];

const PC_TABLES: &[(&str, Table)] = &[
    ("ar", PC_AR),
    ("bn", PC_BN),
    ("de", PC_DE),
    ("el", PC_EL),
    ("en", PC_EN),
    ("es", PC_ES),
    ("fa", PC_FA),
    ("fr", PC_FR),
    ("hi", PC_HI),
    ("id", PC_ID),
    ("it", PC_IT),
    ("ja", PC_JA),
    ("ko", PC_KO),
    ("ms", PC_MS),
    ("nl", PC_NL),
    ("pl", PC_PL),
    ("pt", PC_PT),
    ("ru", PC_RU),
    ("sw", PC_SW),
    ("tr", PC_TR),
    ("uk", PC_UK),
    ("ur", PC_UR),
    ("vi", PC_VI),
    ("zh", PC_ZH),
];

const CL_TABLES: &[(&str, Table)] = &[
    ("ar", CL_AR),
    ("bn", CL_BN),
    ("de", CL_DE),
    ("el", CL_EL),
    ("en", CL_EN),
    ("es", CL_ES),
    ("fa", CL_FA),
    ("fr", CL_FR),
    ("hi", CL_HI),
    ("id", CL_ID),
    ("it", CL_IT),
    ("ja", CL_JA),
    ("ko", CL_KO),
    ("ms", CL_MS),
    ("nl", CL_NL),
    ("pl", CL_PL),
    ("pt", CL_PT),
    ("ru", CL_RU),
    ("sw", CL_SW),
    ("tr", CL_TR),
    ("uk", CL_UK),
    ("ur", CL_UR),
    ("vi", CL_VI),
    ("zh", CL_ZH),
];

pub fn get(lang: &str, key: &str) -> Option<&'static str> {
    let look = |tables: &[(&str, Table)]| {
        tables
            .iter()
            .find(|(l, _)| *l == lang)
            .and_then(|(_, t)| t.iter().find(|(k, _)| *k == key).map(|(_, v)| *v))
    };
    look(TABLES)
        .or_else(|| look(HUB_TABLES))
        .or_else(|| look(STORE_TABLES))
        .or_else(|| look(ACC_TABLES))
        .or_else(|| look(SMH_TABLES))
        .or_else(|| look(EV_TABLES))
        .or_else(|| look(VOICE_TABLES))
        .or_else(|| look(TERM_TABLES))
        .or_else(|| look(TOOLS_TABLES))
        .or_else(|| look(SK_TABLES))
        .or_else(|| look(CL_TABLES))
        .or_else(|| look(TH_TABLES))
        .or_else(|| look(TN_TABLES))
        .or_else(|| look(ST_TABLES))
        .or_else(|| look(CU_TABLES))
        .or_else(|| look(EX_TABLES))
        .or_else(|| look(PC_TABLES))
        .or_else(|| look(AB_TABLES))
}

/// Every key this module is expected to cover.
pub const KEYS: &[&str] = &[
    "d_skills_intro",
    "d_tools_title",
    "d_tool_calc",
    "d_tool_units",
    "d_tool_date",
    "d_tool_text",
    "d_tool_expr",
    "d_tool_value",
    "d_tool_date_field",
    "d_tool_text_field",
    "d_tool_from_unit",
    "d_tool_to_unit",
    "d_tool_date_hint",
    "d_tool_run",
    "d_msg_archive",
    "d_msg_unarchive",
    "d_show_archived",
    "d_chat_search",
    "d_grp_pinned",
    "d_grp_today",
    "d_grp_yesterday",
    "d_grp_week",
    "d_grp_earlier",
    "d_theme_title",
    "d_theme_light",
    "d_theme_dark",
    "d_tasks_need_model",
    "d_currency_label",
    "d_currency_auto",
    "d_about_title",
    "d_about_tagline",
    "d_about_version",
    "d_about_privacy",
    "d_about_ceos",
    "d_about_ceo1",
    "d_about_ceo2",
    "d_about_licenses",
    "d_clip_chip",
    "d_clip_heading",
    "d_clip_empty",
    "d_clip_cut",
    "d_clip_hidden",
    "d_store_until",
    "d_store_expired",
    "d_store_code_expired",
    "d_buy_title",
    "d_device_id",
    "d_copy_id",
    "d_method",
    "d_m_other",
    "d_sent_from",
    "d_contact_opt",
    "d_note_opt",
    "d_submit_order",
    "d_order_confirm",
    "d_order_send_now",
    "d_check_status",
    "d_order_review",
    "d_order_approved",
    "d_order_rejected",
    "d_order_sending",
    "d_order_err",
    "d_voice_speak",
    "d_msg_copied",
    "d_msg_edit",
    "d_msg_regenerate",
    "d_voice_capped",
    "d_voice_pack_missing",
    "d_voice_recording",
    "d_voice_input_missing",
    "d_term_no_undo",
    "d_term_confirm_title",
    "d_term_title",
    "d_term_note",
    "d_term_run",
    "d_term_hint",
    "d_voice_packs",
    "d_voice_packs_note",
    "d_voice_install",
    "d_voice_installed",
    "d_voice_failed",
    "d_voice_title",
    "d_voice_note",
    "d_voice_read",
    "d_voice_stop",
    "d_voice_reading",
    "d_voice_unsupported",
    "d_voice_nothing",
    "d_ev_title",
    "d_ev_note",
    "d_ev_battery_low",
    "d_ev_power_connected",
    "d_ev_power_disconnected",
    "d_ev_network_available",
    "d_ev_network_lost",
    "d_ev_confirm",
    "d_ev_enabled",
    "d_sh_lock",
    "d_sh_unlock",
    "d_sh_title",
    "d_sh_note",
    "d_sh_url",
    "d_sh_token",
    "d_sh_http",
    "d_sh_connect",
    "d_sh_connected_count",
    "d_sh_connected_to",
    "d_sh_disconnect",
    "d_sh_refresh",
    "d_sh_turn_on",
    "d_sh_turn_off",
    "d_sh_confirm_on",
    "d_sh_confirm_off",
    "d_sh_confirm",
    "d_sh_cancelled",
    "d_sh_done",
    "d_acc_title",
    "d_acc_note",
    "d_acc_github_token",
    "d_acc_telegram_token",
    "d_acc_chat_id",
    "d_acc_connect",
    "d_acc_disconnect",
    "d_acc_allow",
    "d_acc_cancel",
    "d_acc_consent",
    "d_acc_connected_as",
    "d_acc_cancelled",
    "d_acc_disconnected",
    "d_store_soon",
    "d_store_title",
    "d_store_note",
    "d_store_refresh",
    "d_store_activate",
    "d_store_code",
    "d_store_addon",
    "d_store_owned",
    "d_store_empty",
    "d_store_activated",
    "d_hub_title",
    "d_hub_note",
    "d_hub_name",
    "d_hub_url",
    "d_hub_model",
    "d_hub_key",
    "d_hub_add",
    "d_hub_allow",
    "d_hub_remove",
    "d_hub_saved",
    "backup_passphrase_title",
    "export_done",
    "mission_goal_hint",
    "mission_max_steps",
    "mission_schedule_repeat_daily",
    "online_consent_accept",
    "online_consent_cancel",
    "online_consent_title",
    "privacy_log_empty",
    "privacy_log_title",
    "security_checks_run",
    "security_no_findings",
    "security_score",
    "skills_title",
    "strict_offline_title",
    "wipe_done_restart",
    "d_security_note",
    "d_strict_note",
    "d_backup_note",
    "d_backup_path",
    "d_wipe_body",
    "d_privacy_note",
    "d_restore_confirm",
    "d_delete_scope",
    "d_restore_done",
    "d_tasks_note",
    "d_create_task",
    "d_pause",
    "d_resume",
    "d_max_minutes",
    "d_delay_minutes",
    "d_scheduled_title",
    "d_in_minutes",
    "d_retry_nothing",
    "d_stopping",
    "d_empty",
    "d_online_banner",
    "d_consent_body",
    "d_consent_body_local",
    "d_online_banner_local",
    "d_encrypted",
    "d_chat_default",
    "d_download_model",
    "d_cloud_model",
    "d_cancelled",
    "d_strict",
    "d_error",
    "d_not_installed",
    "d_dl_start",
    "d_dl_progress",
    "d_dl_done",
    "d_dl_fail",
    "d_stopped",
    "d_auto_note",
];
