//! Compile-time translation table (English / German / French).
//!
//! Every user-visible string lives here behind a stable key. `t` returns the
//! literal for the active language; `tf` fills `{}` placeholders in order.
//! Unknown keys fall back to the key itself so a typo is visible in the UI
//! instead of silently rendering an empty label.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    De,
    Fr,
}

/// Selectable languages, in the order the picker shows them.
pub const LANGS: [Lang; 3] = [Lang::En, Lang::De, Lang::Fr];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
            Lang::Fr => "fr",
        }
    }

    /// Anything unrecognised falls back to English.
    pub fn from_code(code: &str) -> Lang {
        match code {
            "de" => Lang::De,
            "fr" => Lang::Fr,
            _ => Lang::En,
        }
    }

    /// Endonym - a language is easiest to find written in itself.
    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
        }
    }
}

/// Keys are always literals, so an unknown one can be handed straight back
/// without allocating - a missing translation shows up as its own key.
pub fn t(lang: Lang, key: &'static str) -> &'static str {
    let (en, de, fr) = entry(key);
    match lang {
        Lang::En => en,
        Lang::De => de,
        Lang::Fr => fr,
    }
}

/// Substitutes `args` into the `{}` placeholders of `key`'s translation.
///
/// Substitution never re-scans inserted text, so an argument that itself
/// contains `{}` (a file name, say) cannot swallow the next placeholder.
pub fn tf(lang: Lang, key: &'static str, args: &[&str]) -> String {
    let template = t(lang, key);
    let mut out = String::with_capacity(template.len() + 32);
    let mut rest = template;
    let mut next = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        match args.get(next) {
            Some(a) => out.push_str(a),
            None => out.push_str("{}"),
        }
        next += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

#[rustfmt::skip]
fn entry(key: &'static str) -> (&'static str, &'static str, &'static str) {
    match key {
        // ---------------- shared ----------------
        "common.language" => ("Language", "Sprache", "Langue"),
        "common.on" => ("on", "an", "activé"),
        "common.off" => ("off", "aus", "désactivé"),
        "common.choose" => ("Choose", "Auswählen", "Parcourir"),
        "common.clear" => ("Clear", "Leeren", "Effacer"),
        "common.stop" => ("⏹ Stop", "⏹ Stopp", "⏹ Arrêter"),
        "common.live_log" => ("Live log", "Live-Log", "Journal en direct"),
        "common.error" => ("Error: {}", "Fehler: {}", "Erreur : {}"),

        // ---------------- navigation ----------------
        "nav.download" => ("Download", "Download", "Téléchargement"),
        "nav.convert" => ("Convert", "Konvertieren", "Convertir"),
        "nav.setup" => ("Setup", "Einrichtung", "Installation"),
        "nav.info" => ("Info", "Info", "Infos"),

        // ---------------- footer ----------------
        "footer.hw" => ("HW: {}", "HW: {}", "Matériel : {}"),
        "footer.impersonate" => ("Impersonate: {}", "Impersonate: {}", "Impersonate : {}"),
        "footer.js" => ("JS: {}", "JS: {}", "JS : {}"),

        // ---------------- download tab ----------------
        "dl.subtitle" => (
            "Videos & audio from YouTube, Bilibili, Douyin, TikTok, Instagram, X and 1700+ sites",
            "Videos & Audio von YouTube, Bilibili, Douyin, TikTok, Instagram, X und über 1700 weiteren Seiten",
            "Vidéos et audio depuis YouTube, Bilibili, Douyin, TikTok, Instagram, X et plus de 1700 sites",
        ),
        "site.bilibili" => (
            "Up to 1080p without a login; for 4K and members' videos pick your browser under Cookies.",
            "Bis 1080p ohne Anmeldung; für 4K und Mitglieder-Videos unter Cookies deinen Browser wählen.",
            "Jusqu'en 1080p sans connexion ; pour la 4K et les vidéos réservées, choisissez votre navigateur sous Cookies.",
        ),
        "site.douyin" => (
            "Works without cookies. Share texts from the app can be pasted as they are.",
            "Funktioniert ohne Cookies. Teilen-Texte aus der App können direkt eingefügt werden.",
            "Fonctionne sans cookies. Les textes de partage de l'application se collent tels quels.",
        ),
        "dl.source_quality" => ("Source & quality", "Quelle & Qualität", "Source et qualité"),
        "dl.url" => ("URL:", "URL:", "URL :"),
        "dl.url_hint" => (
            "YouTube, Bilibili, Douyin, TikTok, X/Twitter, Instagram…",
            "YouTube, Bilibili, Douyin, TikTok, X/Twitter, Instagram…",
            "YouTube, Bilibili, Douyin, TikTok, X/Twitter, Instagram…",
        ),
        "dl.paste" => ("📋 Paste", "📋 Einfügen", "📋 Coller"),
        "dl.quality" => ("Quality", "Qualität", "Qualité"),
        "dl.cookies" => ("Cookies", "Cookies", "Cookies"),
        "dl.conflict" => ("If file exists", "Wenn die Datei existiert", "Si le fichier existe"),
        "dl.cookiefile" => ("cookies.txt:", "cookies.txt:", "cookies.txt :"),
        "dl.advanced" => ("Advanced options", "Erweiterte Optionen", "Options avancées"),
        "dl.impersonate" => ("Impersonate (Anti-Bot)", "Impersonate (Anti-Bot)", "Impersonate (anti-bot)"),
        "dl.sponsorblock" => (
            "SponsorBlock (remove sponsors)",
            "SponsorBlock (Sponsoren entfernen)",
            "SponsorBlock (supprimer les sponsors)",
        ),
        "dl.embed" => (
            "Embed thumbnail, metadata and chapters",
            "Thumbnail, Metadaten und Kapitel einbetten",
            "Intégrer miniature, métadonnées et chapitres",
        ),
        "dl.subs" => ("Download subtitles", "Untertitel herunterladen", "Télécharger les sous-titres"),
        "dl.subs_langs" => ("Languages:", "Sprachen:", "Langues :"),
        "dl.potoken" => (
            "PO token / mweb (for 18+ videos)",
            "PO-Token / mweb (für 18+-Videos)",
            "Jeton PO / mweb (vidéos 18+)",
        ),
        "dl.provider_url" => ("Provider URL:", "Provider-URL:", "URL du fournisseur :"),
        "dl.provider_hint" => (
            "empty = http://127.0.0.1:4416",
            "leer = http://127.0.0.1:4416",
            "vide = http://127.0.0.1:4416",
        ),
        "dl.save_location" => ("Save location", "Speicherort", "Emplacement d'enregistrement"),
        "dl.choose_folder" => ("📁 Choose folder", "📁 Ordner wählen", "📁 Choisir un dossier"),
        "dl.choose_folder_hint" => (
            "Pick the folder downloads are saved to",
            "Ordner wählen, in den Downloads gespeichert werden",
            "Choisir le dossier où enregistrer les téléchargements",
        ),
        "dl.choose_folder_title" => (
            "Choose save folder",
            "Zielordner wählen",
            "Choisir le dossier de destination",
        ),
        "dl.open_folder" => ("↗ Open", "↗ Öffnen", "↗ Ouvrir"),
        "dl.open_folder_hint" => (
            "Open this folder in the file manager",
            "Diesen Ordner im Datei-Explorer öffnen",
            "Ouvrir ce dossier dans l'explorateur de fichiers",
        ),
        "dl.start" => ("⬇ Start download", "⬇ Download starten", "⬇ Démarrer le téléchargement"),

        // ---------------- statuses ----------------
        "status.ready" => ("Ready", "Bereit", "Prêt"),
        "status.downloading" => ("Downloading…", "Lade herunter…", "Téléchargement…"),
        "status.converting" => ("Converting…", "Konvertiere…", "Conversion…"),
        "status.cancelled" => ("Cancelled", "Abgebrochen", "Annulé"),
        "log.ready_downloads" => (
            "  Ready for downloads…",
            "  Bereit für Downloads…",
            "  Prêt pour les téléchargements…",
        ),
        "log.ready_conversion" => (
            "  Ready for conversion…",
            "  Bereit zum Konvertieren…",
            "  Prêt pour la conversion…",
        ),

        // ---------------- toasts ----------------
        "toast.need_url" => (
            "Please enter a URL first.",
            "Bitte zuerst eine URL eingeben.",
            "Veuillez d'abord saisir une URL.",
        ),
        "toast.bad_url" => (
            "URL must start with http:// or https://.",
            "Die URL muss mit http:// oder https:// beginnen.",
            "L'URL doit commencer par http:// ou https://.",
        ),
        "toast.need_folder" => (
            "Please choose a save folder.",
            "Bitte einen Zielordner wählen.",
            "Veuillez choisir un dossier de destination.",
        ),
        "toast.no_ytdlp" => (
            "yt-dlp not available – please run Setup.",
            "yt-dlp nicht verfügbar – bitte die Einrichtung ausführen.",
            "yt-dlp indisponible – veuillez lancer l'installation.",
        ),
        "toast.no_cookiefile" => (
            "cookies.txt not found.",
            "cookies.txt nicht gefunden.",
            "cookies.txt introuvable.",
        ),
        "toast.mkdir_failed" => (
            "Could not create folder: {}",
            "Ordner konnte nicht erstellt werden: {}",
            "Impossible de créer le dossier : {}",
        ),
        "toast.need_io" => (
            "Please choose input and output files.",
            "Bitte Eingabe- und Ausgabedatei wählen.",
            "Veuillez choisir les fichiers d'entrée et de sortie.",
        ),
        "toast.no_input" => (
            "Input file does not exist.",
            "Die Eingabedatei existiert nicht.",
            "Le fichier d'entrée n'existe pas.",
        ),
        "toast.same_io" => (
            "Input and output must not be identical.",
            "Eingabe und Ausgabe dürfen nicht identisch sein.",
            "L'entrée et la sortie ne doivent pas être identiques.",
        ),
        "toast.no_ffmpeg" => (
            "FFmpeg not available – please run Setup.",
            "FFmpeg nicht verfügbar – bitte die Einrichtung ausführen.",
            "FFmpeg indisponible – veuillez lancer l'installation.",
        ),
        "toast.mkdir_out_failed" => (
            "Could not create target folder: {}",
            "Zielordner konnte nicht erstellt werden: {}",
            "Impossible de créer le dossier de destination : {}",
        ),

        // ---------------- convert tab ----------------
        "cv.subtitle" => (
            "FFmpeg conversion with live progress",
            "FFmpeg-Konvertierung mit Live-Fortschritt",
            "Conversion FFmpeg avec progression en direct",
        ),
        "cv.input" => ("Input:", "Eingabe:", "Entrée :"),
        "cv.browse" => ("📂 Browse…", "📂 Durchsuchen…", "📂 Parcourir…"),
        "cv.output" => ("Output:", "Ausgabe:", "Sortie :"),
        "cv.save_as" => ("💾 Save as…", "💾 Speichern unter…", "💾 Enregistrer sous…"),
        "cv.filter_media" => ("Video/Audio", "Video/Audio", "Vidéo/Audio"),
        "cv.filter_all" => ("All files", "Alle Dateien", "Tous les fichiers"),
        "cv.category" => ("Category", "Kategorie", "Catégorie"),
        "cv.codec" => ("Codec", "Codec", "Codec"),
        "cv.hardware" => ("Hardware", "Hardware", "Matériel"),
        "cv.bitrate_mode" => ("Bitrate mode", "Bitraten-Modus", "Mode de débit"),
        "cv.crf" => ("CRF", "CRF", "CRF"),
        "cv.mbps" => ("Mbps", "Mbit/s", "Mbit/s"),
        "cv.preserve_color" => (
            "Preserve color metadata (BT.709 / BT.2020)",
            "Farb-Metadaten erhalten (BT.709 / BT.2020)",
            "Conserver les métadonnées de couleur (BT.709 / BT.2020)",
        ),
        "cv.start" => ("▶ Convert", "▶ Konvertieren", "▶ Convertir"),
        "cv.clear_log" => ("Clear log", "Log leeren", "Effacer le journal"),
        "cv.hint_audio_only" => (
            "Note: audio only – the video track is discarded.",
            "Hinweis: nur Audio – die Videospur wird verworfen.",
            "Remarque : audio seul – la piste vidéo est ignorée.",
        ),
        "cv.hint_cpu" => (
            "Note: this codec runs most stably on CPU.",
            "Hinweis: Dieser Codec läuft auf der CPU am stabilsten.",
            "Remarque : ce codec est le plus stable sur le processeur.",
        ),
        "cv.hint_copy" => (
            "Note: stream copy – no re-encoding.",
            "Hinweis: Stream-Kopie – keine Neukodierung.",
            "Remarque : copie du flux – pas de réencodage.",
        ),
        "cv.hint_av1" => (
            "Note: AV1 – very efficient, but slow on CPU.",
            "Hinweis: AV1 – sehr effizient, aber langsam auf der CPU.",
            "Remarque : AV1 – très efficace, mais lent sur le processeur.",
        ),

        // ---------------- setup tab ----------------
        "setup.subtitle" => (
            "Manage yt-dlp and FFmpeg",
            "yt-dlp und FFmpeg verwalten",
            "Gérer yt-dlp et FFmpeg",
        ),
        "setup.deno" => ("Deno (JS runtime)", "Deno (JS-Laufzeit)", "Deno (moteur JS)"),
        "setup.not_installed" => ("Not installed", "Nicht installiert", "Non installé"),
        "setup.bin_path" => ("Local bin path:", "Lokaler Bin-Pfad:", "Chemin bin local :"),
        "setup.install" => ("⬇ Install binaries", "⬇ Binaries installieren", "⬇ Installer les binaires"),
        "setup.channel" => ("Channel:", "Kanal:", "Canal :"),
        "setup.update_ytdlp" => ("⟳ Update yt-dlp", "⟳ yt-dlp aktualisieren", "⟳ Mettre à jour yt-dlp"),
        "setup.install_deno" => ("Install Deno", "Deno installieren", "Installer Deno"),
        "setup.zoom" => ("Interface size", "Oberflächengröße", "Taille de l'interface"),
        "setup.zoom_hint" => (
            "Also with Ctrl and + / −, Ctrl+0 resets it",
            "Auch mit Strg und + / −, Strg+0 setzt zurück",
            "Aussi avec Ctrl et + / −, Ctrl+0 réinitialise",
        ),
        "tools.pill" => ("⬆ Updates: {}", "⬆ Updates: {}", "⬆ Mises à jour : {}"),
        "tools.pill_unsafe" => ("⚠ Security updates: {}", "⚠ Sicherheitsupdates: {}", "⚠ Mises à jour de sécurité : {}"),
        "tools.toast" => ("Updates available: {}", "Updates verfügbar: {}", "Mises à jour disponibles : {}"),
        "tools.newer" => ("⬆ {} {} is available", "⬆ {} {} ist verfügbar", "⬆ {} {} est disponible"),
        "tools.unsafe" => (
            "⚠ This {} version has known security holes – please update",
            "⚠ Diese {}-Version hat bekannte Sicherheitslücken – bitte aktualisieren",
            "⚠ Cette version de {} a des failles de sécurité connues – veuillez la mettre à jour",
        ),
        "tools.unsafe_newer" => (
            "⚠ This {} version has known security holes – {} is available",
            "⚠ Diese {}-Version hat bekannte Sicherheitslücken – {} ist verfügbar",
            "⚠ Cette version de {} a des failles de sécurité connues – {} est disponible",
        ),
        "tools.checking" => ("Looking for newer versions…", "Suche nach neueren Versionen…", "Recherche de versions plus récentes…"),
        "tools.current" => ("Everything is up to date.", "Alles ist aktuell.", "Tout est à jour."),
        "tools.available" => (
            "Nothing is updated on its own – use the buttons below.",
            "Es wird nichts automatisch aktualisiert – dafür die Knöpfe unten nutzen.",
            "Rien n'est mis à jour automatiquement – utilisez les boutons ci-dessous.",
        ),
        "tools.incomplete" => (
            "Not every version could be checked (offline?).",
            "Nicht alle Versionen konnten geprüft werden (offline?).",
            "Toutes les versions n'ont pas pu être vérifiées (hors ligne ?).",
        ),
        "setup.recheck" => ("⟳ Re-check", "⟳ Neu prüfen", "⟳ Revérifier"),
        "setup.busy_hint" => (
            "An installation is already running – please wait.",
            "Eine Installation läuft bereits – bitte warten.",
            "Une installation est déjà en cours – veuillez patienter.",
        ),
        "setup.installing" => (
            "Installing binaries…",
            "Installiere Binaries…",
            "Installation des binaires…",
        ),
        "setup.dl_ytdlp" => ("Downloading yt-dlp", "Lade yt-dlp herunter", "Téléchargement de yt-dlp"),
        "setup.dl_ffmpeg" => (
            "Downloading FFmpeg…",
            "Lade FFmpeg herunter…",
            "Téléchargement de FFmpeg…",
        ),
        "setup.dl_named" => ("Downloading {}", "Lade {} herunter", "Téléchargement de {}"),
        "setup.install_done" => (
            "Installation completed",
            "Installation abgeschlossen",
            "Installation terminée",
        ),
        "setup.install_error" => (
            "Installation error: {}",
            "Installationsfehler: {}",
            "Erreur d'installation : {}",
        ),
        "setup.install_ok_toast" => (
            "Binaries installed successfully",
            "Binaries erfolgreich installiert",
            "Binaires installés avec succès",
        ),
        "setup.updating_ytdlp" => ("Updating yt-dlp", "Aktualisiere yt-dlp", "Mise à jour de yt-dlp"),
        "setup.updating_ytdlp_status" => (
            "Updating yt-dlp…",
            "Aktualisiere yt-dlp…",
            "Mise à jour de yt-dlp…",
        ),
        "setup.switch_channel" => (
            "Switching yt-dlp to the “{}” channel…",
            "Wechsle yt-dlp auf den Kanal „{}“…",
            "Passage de yt-dlp au canal « {} »…",
        ),
        "setup.ytdlp_updated" => ("yt-dlp updated", "yt-dlp aktualisiert", "yt-dlp mis à jour"),
        "setup.ytdlp_updated_toast" => (
            "yt-dlp updated successfully",
            "yt-dlp erfolgreich aktualisiert",
            "yt-dlp mis à jour avec succès",
        ),
        "setup.update_error" => ("Update error: {}", "Update-Fehler: {}", "Erreur de mise à jour : {}"),
        "setup.dl_deno" => ("Downloading Deno", "Lade Deno herunter", "Téléchargement de Deno"),
        "setup.dl_deno_status" => (
            "Downloading Deno…",
            "Lade Deno herunter…",
            "Téléchargement de Deno…",
        ),
        "setup.deno_installed" => ("Deno installed", "Deno installiert", "Deno installé"),
        "setup.deno_installed_toast" => (
            "Deno (JS runtime) installed",
            "Deno (JS-Laufzeit) installiert",
            "Deno (moteur JS) installé",
        ),
        "setup.deno_error" => (
            "Deno installation error: {}",
            "Deno-Installationsfehler: {}",
            "Erreur d'installation de Deno : {}",
        ),
        "setup.progress_pct" => ("{} … {}% ({} MiB)", "{} … {} % ({} MiB)", "{} … {} % ({} Mio)"),
        "setup.progress_plain" => ("{} … {} MiB", "{} … {} MiB", "{} … {} Mio"),

        // ---------------- info tab ----------------
        "info.subtitle" => (
            "Version {}  ·  Rust / egui port",
            "Version {}  ·  Rust-/egui-Portierung",
            "Version {}  ·  portage Rust / egui",
        ),
        "info.f_download" => ("Download", "Download", "Téléchargement"),
        "info.f_download_d" => (
            "YouTube, TikTok, Instagram, X/Twitter and 1700+ more sites",
            "YouTube, TikTok, Instagram, X/Twitter und über 1700 weitere Seiten",
            "YouTube, TikTok, Instagram, X/Twitter et plus de 1700 autres sites",
        ),
        "info.f_antibot" => ("Anti-Bot", "Anti-Bot", "Anti-bot"),
        "info.f_antibot_d" => (
            "Optional --impersonate (curl_cffi) against 403/Cloudflare",
            "Optionales --impersonate (curl_cffi) gegen 403/Cloudflare",
            "Option --impersonate (curl_cffi) contre les erreurs 403/Cloudflare",
        ),
        "info.f_vegas" => ("Vegas Pro", "Vegas Pro", "Vegas Pro"),
        "info.f_vegas_d" => (
            "H.264/AAC preferred – directly compatible with Vegas Pro 23+",
            "H.264/AAC bevorzugt – direkt kompatibel mit Vegas Pro 23+",
            "H.264/AAC privilégiés – directement compatibles avec Vegas Pro 23+",
        ),
        "info.f_audio" => ("Audio", "Audio", "Audio"),
        "info.f_audio_d" => (
            "MP3 (CBR 320k), WAV/PCM or Opus",
            "MP3 (CBR 320k), WAV/PCM oder Opus",
            "MP3 (CBR 320k), WAV/PCM ou Opus",
        ),
        "info.f_quality" => ("Quality", "Qualität", "Qualité"),
        "info.f_quality_d" => (
            "4K, 1440p, 1080p, 720p, 480p – with AV1 preference",
            "4K, 1440p, 1080p, 720p, 480p – mit AV1-Präferenz",
            "4K, 1440p, 1080p, 720p, 480p – avec préférence AV1",
        ),
        "info.f_sponsorblock" => ("SponsorBlock", "SponsorBlock", "SponsorBlock"),
        "info.f_sponsorblock_d" => (
            "Automatically remove or mark sponsors",
            "Sponsoren automatisch entfernen oder markieren",
            "Supprimer ou marquer automatiquement les sponsors",
        ),
        "info.f_convert" => ("Convert", "Konvertieren", "Conversion"),
        "info.f_convert_d" => (
            "H.264, H.265, AV1 (SVT-AV1), ProRes 422, DNxHR, Vegas Sync Fix, MP3/WAV",
            "H.264, H.265, AV1 (SVT-AV1), ProRes 422, DNxHR, Vegas Sync Fix, MP3/WAV",
            "H.264, H.265, AV1 (SVT-AV1), ProRes 422, DNxHR, Vegas Sync Fix, MP3/WAV",
        ),
        "info.f_hardware" => ("Hardware", "Hardware", "Matériel"),
        "info.f_hardware_d" => (
            "NVIDIA NVENC, AMD AMF, Intel QSV, auto-detect",
            "NVIDIA NVENC, AMD AMF, Intel QSV, Auto-Erkennung",
            "NVIDIA NVENC, AMD AMF, Intel QSV, détection automatique",
        ),
        "info.f_hdr" => ("HDR/Color", "HDR/Farbe", "HDR/Couleur"),
        "info.f_hdr_d" => (
            "Color metadata is preserved during conversion",
            "Farb-Metadaten bleiben bei der Konvertierung erhalten",
            "Les métadonnées de couleur sont conservées lors de la conversion",
        ),
        "info.f_integrity" => ("Integrity", "Integrität", "Intégrité"),
        "info.f_integrity_d" => (
            "yt-dlp binaries verified against signed SHA2-256SUMS",
            "yt-dlp-Binaries werden gegen signierte SHA2-256SUMS geprüft",
            "Binaires yt-dlp vérifiés via les SHA2-256SUMS signés",
        ),

        // ---------------- updates ----------------
        "update.title" => ("Update available", "Update verfügbar", "Mise à jour disponible"),
        "update.body" => (
            "Version {} is available – you are running {}.",
            "Version {} ist verfügbar – du nutzt {}.",
            "La version {} est disponible – vous utilisez la {}.",
        ),
        "update.notes" => ("What's new", "Neuerungen", "Nouveautés"),
        "update.install" => ("Download & install", "Herunterladen & installieren", "Télécharger et installer"),
        "update.open_page" => ("Open release page", "Release-Seite öffnen", "Ouvrir la page de version"),
        "update.later" => ("Later", "Später", "Plus tard"),
        "update.skip" => ("Skip this version", "Diese Version überspringen", "Ignorer cette version"),
        "update.downloading" => ("Downloading update", "Lade Update herunter", "Téléchargement de la mise à jour"),
        "update.installed" => (
            "Update installed – restart to use version {}.",
            "Update installiert – zum Verwenden von Version {} neu starten.",
            "Mise à jour installée – redémarrez pour utiliser la version {}.",
        ),
        "update.restart" => ("Restart now", "Jetzt neu starten", "Redémarrer maintenant"),
        "update.failed" => ("Update failed: {}", "Update fehlgeschlagen: {}", "Échec de la mise à jour : {}"),
        "update.no_asset" => (
            "This release has no verifiable download for your platform – please update manually from the release page.",
            "Dieses Release enthält keinen überprüfbaren Download für deine Plattform – bitte manuell über die Release-Seite aktualisieren.",
            "Cette version ne propose pas de téléchargement vérifiable pour votre plateforme – veuillez mettre à jour manuellement depuis la page de version.",
        ),
        "update.check_now" => ("⟳ Check for updates", "⟳ Nach Updates suchen", "⟳ Rechercher des mises à jour"),
        "update.checking" => ("Checking for updates…", "Suche nach Updates…", "Recherche de mises à jour…"),
        "update.up_to_date" => (
            "You are running the latest version ({}).",
            "Du nutzt die neueste Version ({}).",
            "Vous utilisez la dernière version ({}).",
        ),
        "update.check_failed" => (
            "Update check failed: {}",
            "Update-Suche fehlgeschlagen: {}",
            "Échec de la recherche de mises à jour : {}",
        ),
        "update.auto_check" => (
            "Check for updates on start",
            "Beim Start nach Updates suchen",
            "Rechercher des mises à jour au démarrage",
        ),

        // ---------------- conflict modal ----------------
        "conflict.title" => ("File already exists", "Datei existiert bereits", "Le fichier existe déjà"),
        "conflict.body" => (
            "\"{}\" is already in the target folder.",
            "„{}“ liegt bereits im Zielordner.",
            "« {} » se trouve déjà dans le dossier de destination.",
        ),
        "conflict.hint" => (
            "Save under a different name, overwrite, or skip.",
            "Unter anderem Namen speichern, überschreiben oder überspringen.",
            "Enregistrer sous un autre nom, écraser ou ignorer.",
        ),
        "conflict.save_as_label" => ("Save as:", "Speichern als:", "Enregistrer sous :"),
        "conflict.save_as" => ("Save as", "Speichern als", "Enregistrer sous"),
        "conflict.overwrite" => ("Overwrite", "Überschreiben", "Écraser"),
        "conflict.skip" => ("Skip", "Überspringen", "Ignorer"),
        "conflict.need_name" => (
            "Please enter a file name.",
            "Bitte einen Dateinamen eingeben.",
            "Veuillez saisir un nom de fichier.",
        ),
        "conflict.name_taken" => (
            "A file with this name already exists.",
            "Eine Datei mit diesem Namen existiert bereits.",
            "Un fichier portant ce nom existe déjà.",
        ),

        // ---------------- quality options ----------------
        "quality.best" => ("Best quality (H.264)", "Beste Qualität (H.264)", "Meilleure qualité (H.264)"),
        "quality.best_av1" => (
            "Best quality (AV1 preferred)",
            "Beste Qualität (AV1 bevorzugt)",
            "Meilleure qualité (AV1 préféré)",
        ),
        "quality.2160" => ("4K (2160p)", "4K (2160p)", "4K (2160p)"),
        "quality.1440" => ("1440p", "1440p", "1440p"),
        "quality.1080" => ("1080p", "1080p", "1080p"),
        "quality.720" => ("720p", "720p", "720p"),
        "quality.480" => ("480p", "480p", "480p"),
        "quality.audio_wav" => (
            "Audio only (WAV – Vegas/NLE)",
            "Nur Audio (WAV – Vegas/NLE)",
            "Audio seul (WAV – Vegas/NLE)",
        ),
        "quality.audio" => ("Audio only (MP3 320k)", "Nur Audio (MP3 320k)", "Audio seul (MP3 320k)"),
        "quality.audio_opus" => (
            "Audio only (Opus, small)",
            "Nur Audio (Opus, klein)",
            "Audio seul (Opus, léger)",
        ),

        // ---------------- conflict options ----------------
        "conflictopt.ask" => (
            "Ask me (choose the name)",
            "Nachfragen (Namen wählen)",
            "Me demander (choisir le nom)",
        ),
        "conflictopt.rename" => (
            "Auto-rename – Title (1).mp4",
            "Automatisch umbenennen – Titel (1).mp4",
            "Renommer automatiquement – Titre (1).mp4",
        ),
        "conflictopt.overwrite" => (
            "Overwrite existing file",
            "Vorhandene Datei überschreiben",
            "Écraser le fichier existant",
        ),
        "conflictopt.skip" => (
            "Skip (keep existing file)",
            "Überspringen (vorhandene Datei behalten)",
            "Ignorer (conserver le fichier existant)",
        ),

        // ---------------- cookies options ----------------
        "cookies.none" => ("None (default)", "Keine (Standard)", "Aucun (par défaut)"),
        "cookies.firefox" => (
            "Firefox (recommended on Windows)",
            "Firefox (unter Windows empfohlen)",
            "Firefox (recommandé sous Windows)",
        ),
        "cookies.cookiefile" => (
            "Cookies file (cookies.txt)",
            "Cookies-Datei (cookies.txt)",
            "Fichier de cookies (cookies.txt)",
        ),
        "cookies.chrome" => (
            "Chrome (often blocked/Windows)",
            "Chrome (unter Windows oft blockiert)",
            "Chrome (souvent bloqué sous Windows)",
        ),
        "cookies.edge" => (
            "Edge (often blocked/Windows)",
            "Edge (unter Windows oft blockiert)",
            "Edge (souvent bloqué sous Windows)",
        ),
        "cookies.brave" => (
            "Brave (often blocked/Windows)",
            "Brave (unter Windows oft blockiert)",
            "Brave (souvent bloqué sous Windows)",
        ),
        "cookies.safari" => ("Safari (macOS)", "Safari (macOS)", "Safari (macOS)"),

        // ---------------- category options ----------------
        "cat.standard" => ("Standard", "Standard", "Standard"),
        "cat.editing" => ("Editing", "Bearbeitung", "Montage"),
        "cat.delivery" => ("Delivery", "Auslieferung", "Diffusion"),
        "cat.audio" => ("Audio (MP3 / WAV)", "Audio (MP3 / WAV)", "Audio (MP3 / WAV)"),

        // ---------------- hardware options ----------------
        "hw.auto" => ("Auto", "Automatisch", "Automatique"),
        "hw.nvidia" => ("NVIDIA NVENC", "NVIDIA NVENC", "NVIDIA NVENC"),
        "hw.amd" => ("AMD AMF", "AMD AMF", "AMD AMF"),
        "hw.intel" => ("Intel QSV", "Intel QSV", "Intel QSV"),
        "hw.cpu" => ("CPU", "CPU", "Processeur"),

        // ---------------- bitrate mode options ----------------
        "brmode.crf" => ("CRF / CQ", "CRF / CQ", "CRF / CQ"),
        "brmode.custom" => ("Custom bitrate", "Eigene Bitrate", "Débit personnalisé"),

        // ---------------- channel options ----------------
        "channel.stable" => ("Stable (recommended)", "Stable (empfohlen)", "Stable (recommandé)"),
        "channel.nightly" => (
            "Nightly (latest fixes)",
            "Nightly (neueste Fixes)",
            "Nightly (derniers correctifs)",
        ),
        "channel.master" => ("Master (bleeding edge)", "Master (brandaktuell)", "Master (version de pointe)"),

        // ---------------- codec options ----------------
        "codec.h264" => ("H.264 (compatible)", "H.264 (kompatibel)", "H.264 (compatible)"),
        "codec.h265" => ("H.265 / HEVC", "H.265 / HEVC", "H.265 / HEVC"),
        "codec.av1" => ("AV1 (modern, small)", "AV1 (modern, klein)", "AV1 (moderne, léger)"),
        "codec.vp9" => ("VP9 (Web)", "VP9 (Web)", "VP9 (Web)"),
        "codec.copy" => ("Copy stream", "Stream kopieren", "Copier le flux"),
        "codec.h264_allintra" => ("H.264 All-Intra", "H.264 All-Intra", "H.264 All-Intra"),
        "codec.h264_handbrake" => ("H.264 Editing", "H.264 Bearbeitung", "H.264 montage"),
        "codec.vegas_fix" => ("Vegas Sync Fix", "Vegas Sync Fix", "Vegas Sync Fix"),
        "codec.prores422" => ("ProRes 422", "ProRes 422", "ProRes 422"),
        "codec.prores422hq" => ("ProRes 422 HQ", "ProRes 422 HQ", "ProRes 422 HQ"),
        "codec.dnxhr_hq" => ("DNxHR HQ", "DNxHR HQ", "DNxHR HQ"),
        "codec.youtube" => ("YouTube export (H.264)", "YouTube-Export (H.264)", "Export YouTube (H.264)"),
        "codec.youtube_av1" => ("YouTube export (AV1)", "YouTube-Export (AV1)", "Export YouTube (AV1)"),
        "codec.social" => ("Instagram / TikTok", "Instagram / TikTok", "Instagram / TikTok"),
        "codec.audio_mp3" => ("MP3 (320 kbps)", "MP3 (320 kbit/s)", "MP3 (320 kbit/s)"),
        "codec.audio_wav" => ("WAV (PCM 16-bit)", "WAV (PCM 16 Bit)", "WAV (PCM 16 bits)"),

        // ---------------- download worker ----------------
        "dlw.started" => (
            "=== Download started ===",
            "=== Download gestartet ===",
            "=== Téléchargement démarré ===",
        ),
        "dlw.warn_nojs" => (
            "Warning: no JS runtime (Deno) found – YouTube often only offers 360p without one. Setup tab → “Install Deno”.",
            "Warnung: Keine JS-Laufzeit (Deno) gefunden – ohne sie bietet YouTube oft nur 360p an. Tab „Einrichtung“ → „Deno installieren“.",
            "Avertissement : aucun moteur JS (Deno) détecté – sans lui, YouTube ne propose souvent que du 360p. Onglet Installation → « Installer Deno ».",
        ),
        "dlw.note_nocookies" => (
            "Note: without cookies or a PO token, YouTube may withhold some HD formats.",
            "Hinweis: Ohne Cookies oder PO Token hält YouTube manche HD-Formate zurück.",
            "Remarque : sans cookies ni jeton PO, YouTube peut retenir certains formats HD.",
        ),
        "dlw.warn_ig_old" => (
            "Warning: yt-dlp {} is too old for Instagram (empty media response bug, #17074). Setup tab → “Update yt-dlp”.",
            "Warnung: yt-dlp {} ist zu alt für Instagram (Bug „empty media response“, #17074). Tab „Einrichtung“ → „yt-dlp aktualisieren“.",
            "Avertissement : yt-dlp {} est trop ancien pour Instagram (bogue « empty media response », #17074). Onglet Installation → « Mettre à jour yt-dlp ».",
        ),
        "dlw.note_ig_cookies" => (
            "Note: Instagram often requires login cookies (cookies.txt is the most reliable).",
            "Hinweis: Instagram verlangt oft Login-Cookies (cookies.txt ist am zuverlässigsten).",
            "Remarque : Instagram exige souvent des cookies de connexion (cookies.txt est le plus fiable).",
        ),
        "dlw.warn_ig_impersonate" => (
            "Warning: browser impersonation is unavailable – Instagram usually blocks downloads without it.",
            "Warnung: Browser-Impersonation ist nicht verfügbar – Instagram blockiert Downloads ohne sie meist.",
            "Avertissement : l'impersonation du navigateur est indisponible – sans elle, Instagram bloque généralement les téléchargements.",
        ),
        "dlw.checking_target" => (
            "Checking target file…",
            "Prüfe die Zieldatei…",
            "Vérification du fichier cible…",
        ),
        "dlw.no_target_name" => (
            "Note: could not determine the target file name in advance – if a file with the same name exists, yt-dlp will skip the download.",
            "Hinweis: Der Zieldateiname konnte nicht im Voraus ermittelt werden – existiert bereits eine Datei gleichen Namens, überspringt yt-dlp den Download.",
            "Remarque : impossible de déterminer le nom du fichier cible à l'avance – si un fichier du même nom existe, yt-dlp ignorera le téléchargement.",
        ),
        "dlw.target_file" => ("Target file: {}", "Zieldatei: {}", "Fichier cible : {}"),
        "dlw.resolving" => ("Looking up the video…", "Suche das Video…", "Recherche de la vidéo…"),
        "dlw.douyin_found" => ("Douyin video found: {}", "Douyin-Video gefunden: {}", "Vidéo Douyin trouvée : {}"),
        "dlw.douyin_failed" => (
            "Note: the Douyin share page did not help ({}) – trying yt-dlp directly. If that asks for cookies, pick a browser you have opened douyin.com in.",
            "Hinweis: Die Douyin-Share-Seite half nicht weiter ({}) – versuche es direkt mit yt-dlp. Falls das Cookies verlangt, einen Browser wählen, in dem du douyin.com geöffnet hast.",
            "Remarque : la page de partage Douyin n'a rien donné ({}) – essai direct avec yt-dlp. S'il demande des cookies, choisissez un navigateur où vous avez ouvert douyin.com.",
        ),
        "dlw.info_retry" => (
            "Starting over with freshly fetched links…",
            "Neuer Anlauf mit frisch abgerufenen Links…",
            "Nouvel essai avec des liens fraîchement récupérés…",
        ),
        "dlw.anon_name" => (
            "Saving as \"{}\" – the uploader's name is left out of the file name.",
            "Wird als „{}“ gespeichert – der Name des Uploaders kommt nicht in den Dateinamen.",
            "Enregistré sous « {} » – le nom de l'auteur n'apparaît pas dans le nom du fichier.",
        ),
        "dlw.exists_saving_as" => (
            "\"{}\" already exists – saving as \"{}\".",
            "„{}“ existiert bereits – speichere als „{}“.",
            "« {} » existe déjà – enregistrement sous « {} ».",
        ),
        "dlw.waiting_decision" => (
            "Waiting for your decision…",
            "Warte auf deine Entscheidung…",
            "En attente de votre décision…",
        ),
        "dlw.overwriting" => (
            "Overwriting the existing \"{}\".",
            "Überschreibe die vorhandene Datei „{}“.",
            "Écrasement du fichier existant « {} ».",
        ),
        "dlw.saving_as" => ("Saving as \"{}\".", "Speichere als „{}“.", "Enregistrement sous « {} »."),
        "dlw.cancelled_log" => (
            "\n=== Download cancelled ===",
            "\n=== Download abgebrochen ===",
            "\n=== Téléchargement annulé ===",
        ),
        "dlw.skipped_status" => (
            "Skipped – file already exists",
            "Übersprungen – Datei existiert bereits",
            "Ignoré – le fichier existe déjà",
        ),
        "dlw.skipped_log" => (
            "\n=== Skipped – the existing file was kept ===",
            "\n=== Übersprungen – die vorhandene Datei wurde behalten ===",
            "\n=== Ignoré – le fichier existant a été conservé ===",
        ),
        "dlw.skipped_toast" => (
            "Skipped – the existing file was kept",
            "Übersprungen – die vorhandene Datei wurde behalten",
            "Ignoré – le fichier existant a été conservé",
        ),
        "dlw.nothing_status" => (
            "Nothing downloaded – file already exists",
            "Nichts heruntergeladen – Datei existiert bereits",
            "Rien téléchargé – le fichier existe déjà",
        ),
        "dlw.nothing_log" => (
            "\n=== Nothing downloaded – a file with this name already exists ===",
            "\n=== Nichts heruntergeladen – eine Datei mit diesem Namen existiert bereits ===",
            "\n=== Rien téléchargé – un fichier portant ce nom existe déjà ===",
        ),
        "dlw.nothing_tip" => (
            "Tip: set “If file exists” to “Ask me”, “Auto-rename” or “Overwrite” to download it anyway.",
            "Tipp: Stelle „Wenn die Datei existiert“ auf „Nachfragen“, „Automatisch umbenennen“ oder „Überschreiben“, um trotzdem herunterzuladen.",
            "Astuce : réglez « Si le fichier existe » sur « Me demander », « Renommer automatiquement » ou « Écraser » pour le télécharger quand même.",
        ),
        "dlw.completed" => ("Download completed", "Download abgeschlossen", "Téléchargement terminé"),
        "dlw.success_log" => (
            "\n=== Download successful ===",
            "\n=== Download erfolgreich ===",
            "\n=== Téléchargement réussi ===",
        ),
        "dlw.success_toast" => ("Download successful", "Download erfolgreich", "Téléchargement réussi"),
        "dlw.failed" => ("Download failed", "Download fehlgeschlagen", "Échec du téléchargement"),
        "dlw.failed_log" => (
            "\n=== Download failed (code {}) ===",
            "\n=== Download fehlgeschlagen (Code {}) ===",
            "\n=== Échec du téléchargement (code {}) ===",
        ),
        "dlw.tip_instagram" => (
            "Tip: known Instagram \"empty media response\" bug (yt-dlp #17074), fixed in {}. Update yt-dlp in the Setup tab.",
            "Tipp: Bekannter Instagram-Bug „empty media response“ (yt-dlp #17074), behoben in {}. yt-dlp im Tab „Einrichtung“ aktualisieren.",
            "Astuce : bogue Instagram connu « empty media response » (yt-dlp #17074), corrigé dans {}. Mettez yt-dlp à jour dans l'onglet Installation.",
        ),
        "dlw.tip_formats" => (
            "Tip: the site withheld formats or wants a login. Set cookies (cookies.txt), install Deno, or update yt-dlp.",
            "Tipp: Die Seite hat Formate zurückgehalten oder verlangt einen Login. Cookies setzen (cookies.txt), Deno installieren oder yt-dlp aktualisieren.",
            "Astuce : le site a retenu des formats ou exige une connexion. Définissez des cookies (cookies.txt), installez Deno ou mettez yt-dlp à jour.",
        ),
        "dlw.retrying" => (
            "Transfer was rejected mid-download – retrying without the web player clients (attempt {} of {})…",
            "Übertragung wurde mittendrin abgewiesen – neuer Versuch ohne die Web-Player-Clients (Versuch {} von {})…",
            "Transfert refusé en cours de route – nouvelle tentative sans les clients web (tentative {} sur {})…",
        ),
        "dlw.retrying_net" => (
            "Connection gave out – fetching fresh links (attempt {} of {})…",
            "Verbindung abgebrochen – hole frische Links (Versuch {} von {})…",
            "Connexion interrompue – récupération de nouveaux liens (tentative {} sur {})…",
        ),
        "dlw.retry_status" => ("Retrying…", "Neuer Versuch…", "Nouvelle tentative…"),
        "dlw.tip_403" => (
            "Tip: YouTube rejected the transfer (403). This usually clears up on its own; cookies or a PO token make it rarer.",
            "Tipp: YouTube hat die Übertragung abgewiesen (403). Das legt sich meist von selbst; mit Cookies oder PO Token passiert es seltener.",
            "Astuce : YouTube a refusé le transfert (403). Cela se résout généralement tout seul ; des cookies ou un jeton PO le rendent plus rare.",
        ),
        "dlw.tip_nojs" => (
            "Tip: no JS runtime detected. Setup tab → “Install Deno” (needed for the YouTube n-challenge).",
            "Tipp: Keine JS-Laufzeit erkannt. Tab „Einrichtung“ → „Deno installieren“ (nötig für die YouTube-n-Challenge).",
            "Astuce : aucun moteur JS détecté. Onglet Installation → « Installer Deno » (nécessaire pour le n-challenge YouTube).",
        ),
        "dlw.panic" => (
            "Error: internal download worker panic",
            "Fehler: Interner Absturz des Download-Workers",
            "Erreur : plantage interne du processus de téléchargement",
        ),
        "dlw.progress_status" => (
            "{}%  |  {}  |  ETA {}",
            "{} %  |  {}  |  Restzeit {}",
            "{} %  |  {}  |  Temps restant {}",
        ),
        "dlw.downloading_pct" => (
            "Downloading… {}%",
            "Lade herunter… {} %",
            "Téléchargement… {} %",
        ),

        // ---------------- convert worker ----------------
        "cvw.started" => (
            "=== Conversion started ===",
            "=== Konvertierung gestartet ===",
            "=== Conversion démarrée ===",
        ),
        "cvw.codec_audio" => (
            "Codec:  {} → {} (audio only)",
            "Codec:  {} → {} (nur Audio)",
            "Codec :  {} → {} (audio seul)",
        ),
        "cvw.codec" => ("Codec:  {} → {}", "Codec:  {} → {}", "Codec :  {} → {}"),
        "cvw.hw_auto" => ("HW:     auto → {}", "HW:     auto → {}", "Matériel : auto → {}"),
        "cvw.mode" => ("Mode:   {}", "Modus:  {}", "Mode :  {}"),
        "cvw.mode_custom" => ("Custom {}M", "Eigene {}M", "Personnalisé {}M"),
        "cvw.mode_crf" => ("CRF {}", "CRF {}", "CRF {}"),
        "cvw.source" => ("Source: pix_fmt={}", "Quelle: pix_fmt={}", "Source : pix_fmt={}"),
        "cvw.color" => ("Color:  {}", "Farbe:  {}", "Couleur : {}"),
        "cvw.duration" => ("Duration: {}s", "Dauer: {}s", "Durée : {} s"),
        "cvw.converting_pct" => (
            "Converting… {}%  |  {}  |  {}  |  {} fps  |  ETA {}",
            "Konvertiere… {} %  |  {}  |  {}  |  {} fps  |  Restzeit {}",
            "Conversion… {} %  |  {}  |  {}  |  {} fps  |  Temps restant {}",
        ),
        "cvw.converting_plain" => (
            "Converting …  |  {}  |  {}  |  {} fps",
            "Konvertiere …  |  {}  |  {}  |  {} fps",
            "Conversion …  |  {}  |  {}  |  {} fps",
        ),
        "cvw.cancelled_log" => (
            "\n=== Conversion cancelled ===",
            "\n=== Konvertierung abgebrochen ===",
            "\n=== Conversion annulée ===",
        ),
        "cvw.completed" => ("Conversion completed", "Konvertierung abgeschlossen", "Conversion terminée"),
        "cvw.success_log" => (
            "\n=== Conversion successful ===",
            "\n=== Konvertierung erfolgreich ===",
            "\n=== Conversion réussie ===",
        ),
        "cvw.success_toast" => ("Conversion successful", "Konvertierung erfolgreich", "Conversion réussie"),
        "cvw.failed" => ("Conversion failed", "Konvertierung fehlgeschlagen", "Échec de la conversion"),
        "cvw.failed_log" => (
            "\n=== Conversion failed (code {}) ===",
            "\n=== Konvertierung fehlgeschlagen (Code {}) ===",
            "\n=== Échec de la conversion (code {}) ===",
        ),
        "cvw.panic" => (
            "Error: internal conversion worker panic",
            "Fehler: Interner Absturz des Konvertierungs-Workers",
            "Erreur : plantage interne du processus de conversion",
        ),

        // ---------------- 0.2.0: shared ----------------
        "common.copy" => ("Copy", "Kopieren", "Copier"),
        "common.save" => ("Save", "Speichern", "Enregistrer"),
        "common.remove" => ("Remove", "Entfernen", "Retirer"),
        "common.open_file" => ("Open file", "Datei öffnen", "Ouvrir le fichier"),
        "common.open_folder" => ("Open folder", "Ordner öffnen", "Ouvrir le dossier"),
        "common.log_copied" => ("Log copied to the clipboard", "Log in die Zwischenablage kopiert", "Journal copié dans le presse-papiers"),
        "common.log_saved" => ("Log saved as {}", "Log gespeichert als {}", "Journal enregistré sous {}"),
        "common.log_save_failed" => ("Could not save the log: {}", "Log konnte nicht gespeichert werden: {}", "Impossible d'enregistrer le journal : {}"),
        "common.log_empty" => ("The log is empty", "Das Log ist leer", "Le journal est vide"),
        "common.shortcuts" => (
            "Ctrl+1–5 switch tabs · Ctrl+Enter starts · Esc stops",
            "Strg+1–5 wechselt Tabs · Strg+Enter startet · Esc stoppt",
            "Ctrl+1–5 change d'onglet · Ctrl+Entrée démarre · Échap arrête",
        ),

        // ---------------- 0.2.0: theme ----------------
        "setup.appearance" => ("Appearance", "Darstellung", "Apparence"),
        "theme.dark" => ("Dark", "Dunkel", "Sombre"),
        "theme.light" => ("Light", "Hell", "Clair"),
        "theme.toggle" => (
            "Switch between the dark and the light theme",
            "Zwischen dunklem und hellem Design wechseln",
            "Basculer entre le thème sombre et le thème clair",
        ),

        // ---------------- 0.2.0: download queue ----------------
        "dl.add_queue" => ("➕ Add to queue", "➕ Zur Warteschlange", "➕ Ajouter à la file"),
        "dl.add_queue_hint" => (
            "Queue this URL and clear the field, so the next one can be pasted right away.",
            "Diese URL vormerken und das Feld leeren, damit die nächste sofort eingefügt werden kann.",
            "Mettre cette URL en file et vider le champ pour pouvoir coller la suivante.",
        ),
        "dl.queue_title" => ("Queue", "Warteschlange", "File d'attente"),
        "dl.queue_empty" => (
            "Nothing queued – Start simply downloads the URL above.",
            "Nichts vorgemerkt – Start lädt einfach die URL oben.",
            "File vide – Démarrer télécharge simplement l'URL ci-dessus.",
        ),
        "dl.queue_clear" => ("Clear queue", "Warteschlange leeren", "Vider la file"),
        "dl.queue_clear_done" => ("Remove finished", "Fertige entfernen", "Retirer les terminés"),
        "dl.queue_added" => ("Queued – {} waiting", "Vorgemerkt – {} warten", "En file – {} en attente"),
        "dl.queue_dupe" => (
            "That URL is already in the queue",
            "Diese URL steht schon in der Warteschlange",
            "Cette URL est déjà dans la file",
        ),
        "dl.start_queue" => ("▶ Start queue ({})", "▶ Warteschlange starten ({})", "▶ Lancer la file ({})"),
        "dl.queue_running" => ("Queue: {} of {}", "Warteschlange: {} von {}", "File : {} sur {}"),
        "dl.queue_done" => (
            "Queue finished – {} done, {} failed",
            "Warteschlange fertig – {} erledigt, {} fehlgeschlagen",
            "File terminée – {} réussis, {} échoués",
        ),
        "qs.pending" => ("waiting", "wartet", "en attente"),
        "qs.running" => ("running", "läuft", "en cours"),
        "qs.done" => ("done", "fertig", "terminé"),
        "qs.failed" => ("failed", "fehlgeschlagen", "échoué"),
        "qs.skipped" => ("skipped", "übersprungen", "ignoré"),

        // ---------------- 0.2.0: playlists and rate limit ----------------
        "dl.playlist" => ("Download the whole playlist", "Ganze Playlist laden", "Télécharger toute la playlist"),
        "dl.playlist_hint" => (
            "Every entry of a playlist or channel URL, saved into a folder named after the list.",
            "Alle Einträge einer Playlist- oder Kanal-URL, gespeichert in einem Ordner mit dem Namen der Liste.",
            "Toutes les entrées d'une playlist ou d'une chaîne, dans un dossier portant le nom de la liste.",
        ),
        "dl.playlist_items" => ("Items", "Einträge", "Éléments"),
        "dl.playlist_items_hint" => ("e.g. 1-10 or 3,5,7", "z. B. 1-10 oder 3,5,7", "p. ex. 1-10 ou 3,5,7"),
        "dl.rate_limit" => ("Speed limit", "Tempolimit", "Limite de débit"),
        "dl.rate_limit_hint" => (
            "e.g. 2M – empty for full speed",
            "z. B. 2M – leer für volles Tempo",
            "p. ex. 2M – vide pour la vitesse maximale",
        ),
        "toast.bad_rate" => (
            "The speed limit has to look like 2M or 500K.",
            "Das Tempolimit muss wie 2M oder 500K aussehen.",
            "La limite de débit doit ressembler à 2M ou 500K.",
        ),
        "dlw.playlist_mode" => (
            "Playlist mode: every entry is saved into a folder of its own.",
            "Playlist-Modus: Jeder Eintrag wird in einen eigenen Ordner gespeichert.",
            "Mode playlist : chaque entrée est enregistrée dans son propre dossier.",
        ),

        // ---------------- 0.2.6: hardening ----------------
        "dlw.ytdlp_unsafe" => (
            "yt-dlp {} is too old to download safely: releases before {} let a website choose any file extension, including .exe. Please update yt-dlp in the Setup tab.",
            "yt-dlp {} ist zu alt für sichere Downloads: Versionen vor {} lassen eine Webseite jede Dateiendung wählen, auch .exe. Bitte yt-dlp im Tab „Einrichtung“ aktualisieren.",
            "yt-dlp {} est trop ancien pour télécharger en sécurité : les versions antérieures à {} laissent un site choisir n'importe quelle extension, y compris .exe. Veuillez mettre à jour yt-dlp dans l'onglet Installation.",
        ),

        // ---------------- 0.2.5: whole channel ----------------
        "dl.channel" => ("Whole channel", "Ganzer Kanal", "Chaîne entière"),
        "dl.channel_hint" => (
            "Enter a channel (@name or its URL) and every upload is downloaded in the best quality, one folder per channel. Already downloaded videos are remembered in downloaded.txt, so starting again only fetches new ones.",
            "Kanal eingeben (@Name oder Kanal-URL) – alle Videos werden in bester Qualität geladen, ein Ordner pro Kanal. Bereits geladene Videos merkt sich downloaded.txt, ein erneuter Start lädt also nur neue.",
            "Saisissez une chaîne (@nom ou son URL) : toutes les vidéos sont téléchargées en meilleure qualité, un dossier par chaîne. Les vidéos déjà téléchargées sont notées dans downloaded.txt, un nouveau lancement ne récupère donc que les nouvelles.",
        ),
        "dl.channel_url_hint" => (
            "@channelname or channel URL",
            "@Kanalname oder Kanal-URL",
            "@nomdelachaîne ou URL de la chaîne",
        ),
        "dl.channel_quality" => (
            "Best available (MKV) – set by channel mode",
            "Beste verfügbare (MKV) – durch Kanal-Modus festgelegt",
            "Meilleure disponible (MKV) – fixée par le mode chaîne",
        ),
        "dl.channel_detail" => ("Whole channel (best, MKV)", "Ganzer Kanal (beste, MKV)", "Chaîne entière (meilleure, MKV)"),
        "toast.bad_channel" => (
            "Please enter a channel: @name, name or channel URL.",
            "Bitte einen Kanal eingeben: @Name, Name oder Kanal-URL.",
            "Veuillez saisir une chaîne : @nom, nom ou URL de la chaîne.",
        ),
        "dlw.channel_mode" => (
            "Channel mode: every upload in the best quality, one folder per channel. Archive: {}",
            "Kanal-Modus: alle Videos in bester Qualität, ein Ordner pro Kanal. Archiv: {}",
            "Mode chaîne : toutes les vidéos en meilleure qualité, un dossier par chaîne. Archive : {}",
        ),
        "dlw.channel_partial" => (
            "Some videos of the channel could not be downloaded (e.g. members-only, private or an upcoming premiere) – see the log above. Everything else is saved; starting again only tries what is still missing.",
            "Einige Videos des Kanals konnten nicht geladen werden (z. B. nur für Mitglieder, privat oder eine kommende Premiere) – siehe Log oben. Alles andere ist gespeichert; ein erneuter Start versucht nur, was noch fehlt.",
            "Certaines vidéos de la chaîne n'ont pas pu être téléchargées (p. ex. réservées aux membres, privées ou une première à venir) – voir le journal ci-dessus. Tout le reste est enregistré ; un nouveau lancement ne tente que ce qui manque encore.",
        ),

        // ---------------- 0.2.0: convert trim and media info ----------------
        "cv.trim" => ("Trim", "Zuschneiden", "Découper"),
        "cv.trim_start" => ("From", "Von", "De"),
        "cv.trim_end" => ("To", "Bis", "À"),
        "cv.trim_hint" => (
            "1:30 or 90 – leave both empty to convert the whole file",
            "1:30 oder 90 – beide leer lassen für die ganze Datei",
            "1:30 ou 90 – laissez les deux vides pour tout le fichier",
        ),
        "cv.trim_bad" => (
            "Use timestamps like 1:30 or 0:01:30, and let the end come after the start.",
            "Zeitangaben wie 1:30 oder 0:01:30 verwenden – das Ende muss nach dem Anfang liegen.",
            "Utilisez des horodatages comme 1:30 ou 0:01:30, la fin devant suivre le début.",
        ),
        "cv.trim_end_of_file" => ("the end", "Ende", "la fin"),
        "cv.trim_active" => ("Keeps {} of the source", "Behält {} der Quelle", "Conserve {} de la source"),
        "cv.info" => ("Source file", "Quelldatei", "Fichier source"),
        "cv.info_probing" => ("Reading the file…", "Datei wird gelesen…", "Lecture du fichier…"),
        "cv.info_none" => (
            "FFprobe found no media streams in this file.",
            "FFprobe hat in dieser Datei keine Medienspuren gefunden.",
            "FFprobe n'a trouvé aucun flux média dans ce fichier.",
        ),
        "cv.info_length" => ("Length", "Länge", "Durée"),
        "cv.info_video" => ("Video", "Video", "Vidéo"),
        "cv.info_audio" => ("Audio", "Audio", "Audio"),
        "cv.info_size" => ("Size", "Größe", "Taille"),
        "cv.estimate" => ("Estimated result: about {}", "Geschätztes Ergebnis: etwa {}", "Résultat estimé : environ {}"),
        "cv.open_output" => ("Open output folder", "Zielordner öffnen", "Ouvrir le dossier de sortie"),
        "cvw.trim" => ("Section: {} to {}", "Abschnitt: {} bis {}", "Section : {} à {}"),

        // ---------------- 0.2.0: history ----------------
        "nav.history" => ("History", "Verlauf", "Historique"),
        "hist.subtitle" => (
            "Everything this app finished, newest first",
            "Alles, was diese App abgeschlossen hat – das Neueste zuerst",
            "Tout ce que l'application a terminé, du plus récent au plus ancien",
        ),
        "hist.empty" => (
            "Nothing here yet – finished downloads and conversions land in this list.",
            "Noch nichts da – abgeschlossene Downloads und Konvertierungen landen in dieser Liste.",
            "Rien pour l'instant – les téléchargements et conversions terminés arrivent dans cette liste.",
        ),
        "hist.clear" => ("Clear history", "Verlauf leeren", "Effacer l'historique"),
        "hist.missing" => ("file no longer there", "Datei nicht mehr vorhanden", "fichier introuvable"),
        "hist.copy_path" => ("Copy path", "Pfad kopieren", "Copier le chemin"),
        "hist.copy_url" => ("Copy URL", "URL kopieren", "Copier l'URL"),
        "hist.reuse" => ("Load URL", "URL laden", "Charger l'URL"),
        "hist.reused" => (
            "URL loaded into the Download tab",
            "URL in den Download-Tab übernommen",
            "URL chargée dans l'onglet Téléchargement",
        ),
        "hist.copied" => ("Copied to the clipboard", "In die Zwischenablage kopiert", "Copié dans le presse-papiers"),
        "hist.count" => ("{} of {} entries", "{} von {} Einträgen", "{} entrées sur {}"),
        "when.now" => ("just now", "gerade eben", "maintenant"),
        "when.minutes" => ("{} min ago", "vor {} Min.", "il y a {} min"),
        "when.hours" => ("{} h ago", "vor {} Std.", "il y a {} h"),
        "when.days" => ("{} d ago", "vor {} Tagen", "il y a {} j"),
        "histf.all" => ("All", "Alle", "Tout"),
        "histf.download" => ("Downloads", "Downloads", "Téléchargements"),
        "histf.convert" => ("Conversions", "Konvertierungen", "Conversions"),

        // ---------------- 0.2.0: info tab additions ----------------
        "info.f_queue" => ("Queue", "Warteschlange", "File d'attente"),
        "info.f_queue_d" => (
            "Line up as many links as you like and let them run one after another",
            "Beliebig viele Links vormerken und nacheinander abarbeiten lassen",
            "Mettez autant de liens que vous voulez en file et laissez-les s'enchaîner",
        ),
        "info.f_playlist" => ("Playlists", "Playlists", "Playlists"),
        "info.f_playlist_d" => (
            "Whole playlists or channels, optionally only a range of them",
            "Ganze Playlists oder Kanäle, auf Wunsch nur ein Ausschnitt",
            "Playlists ou chaînes entières, éventuellement une plage seulement",
        ),
        "info.f_trim" => ("Trim", "Zuschneiden", "Découpe"),
        "info.f_trim_d" => (
            "Convert only the section between two timestamps",
            "Nur den Abschnitt zwischen zwei Zeitmarken konvertieren",
            "Convertir uniquement la section entre deux horodatages",
        ),
        "info.f_history" => ("History", "Verlauf", "Historique"),
        "info.f_history_d" => (
            "Find every finished file again, open it or reuse its link",
            "Jede fertige Datei wiederfinden, öffnen oder ihren Link erneut nutzen",
            "Retrouvez chaque fichier terminé, ouvrez-le ou réutilisez son lien",
        ),

        // Unknown key: surface it rather than rendering nothing.
        _ => (key, key, key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts;

    #[test]
    fn unknown_key_falls_back_to_itself() {
        assert_eq!(t(Lang::De, "no.such.key"), "no.such.key");
    }

    #[test]
    fn placeholders_are_filled_in_order() {
        assert_eq!(
            tf(Lang::En, "dlw.exists_saving_as", &["a.mp4", "a (1).mp4"]),
            "\"a.mp4\" already exists – saving as \"a (1).mp4\"."
        );
    }

    #[test]
    fn argument_containing_a_placeholder_is_not_rescanned() {
        // A file literally named "{}" must not swallow the second slot.
        assert_eq!(
            tf(Lang::En, "dlw.exists_saving_as", &["{}", "b.mp4"]),
            "\"{}\" already exists – saving as \"b.mp4\"."
        );
    }

    #[test]
    fn missing_arguments_leave_the_placeholder_visible() {
        assert_eq!(tf(Lang::En, "cvw.mode_crf", &[]), "CRF {}");
    }

    /// Every dropdown label is a key; a typo would otherwise silently render
    /// as the raw key in the UI.
    #[test]
    fn every_option_table_key_is_translated() {
        let mut tables: Vec<&[(&'static str, &'static str)]> = vec![
            consts::QUALITY_OPTIONS,
            consts::CONFLICT_OPTIONS,
            consts::COOKIES_OPTIONS,
            consts::CATEGORY_OPTIONS,
            consts::HW_OPTIONS,
            consts::BITRATE_MODE_OPTIONS,
            consts::CHANNEL_OPTIONS,
            consts::THEME_OPTIONS,
            consts::HISTORY_FILTER_OPTIONS,
        ];
        for (category, _) in consts::CATEGORY_OPTIONS {
            tables.push(consts::codec_options(category));
        }

        for table in tables {
            for (value, key) in table {
                for lang in LANGS {
                    assert_ne!(
                        t(lang, key),
                        *key,
                        "missing {:?} translation for option '{value}' (key '{key}')",
                        lang
                    );
                }
            }
        }
    }
}
