use crate::domain::{Error, PowerSource};
use crate::presentation::{Automation, Badge, UpdateState};

pub const PLAN_UNAVAILABLE: &str = "Plan indisponible";
pub const OBSERVATION_UNAVAILABLE: &str = "Lecture indisponible";
pub const FOLLOWED: &str = "Suivi";
pub const NOT_FOLLOWED: &str = "Non suivi";
pub const PRIORITY: &str =
    "Si plusieurs logiciels suivis sont ouverts, le premier de la liste décide du plan.";
pub const MANUAL_OVERRIDE_REASON: &str =
    "Un autre réglage a été observé. Votre choix est conservé pour ce cycle.";
pub const BLOCKED_REASON: &str =
    "L’automatisation est suspendue. Vérifiez le plan observé puis réessayez.";
pub const PAUSED_REASON: &str = "Reprenez pour surveiller les logiciels.";
pub const SETUP_REASON: &str =
    "Ajoutez un logiciel, confirmez le plan de retour, puis activez l’automatisation.";
pub const RETURN_PENDING: &str = "Retour protégé en attente";

pub fn automation(automation: Automation) -> &'static str {
    match automation {
        Automation::Active => "Automatisation active",
        Automation::Waiting => "Automatisation en attente",
        Automation::Paused => "Automatisation en pause",
        Automation::Suspended => "Automatisation suspendue",
        Automation::Disabled => "Automatisation désactivée",
        Automation::Stopped => "Automatisation arrêtée",
    }
}

pub const ACTIVE_PLAN: &str = "Plan actif dans Windows";
pub const ADD_SOFTWARE: &str = "Ajouter un logiciel";
pub const ADD_KEYS: [&str; 2] = ["Ctrl", "N"];
pub const PAUSE_KEYS: [&str; 3] = ["Ctrl", "Alt", "P"];
pub const UNDO_KEYS: [&str; 2] = ["Ctrl", "Z"];
pub const DEMO_TITLE: &str = "Démonstration";
pub const DEMO_BADGE: &str = "Démo";
pub const DEMO_TEXT: &str =
    "Les logiciels et les changements de plan sont simulés. Aucun réglage Windows n’est modifié.";
pub const DEMO_START: &str = "Lancer les logiciels simulés";
pub const DEMO_STOP: &str = "Arrêter les logiciels simulés";
pub const ASSOCIATED_SOFTWARE: &str = "Logiciels associés";
pub const FOLLOW: &str = "Suivre";
pub const MOVE_UP: &str = "Monter";
pub const MOVE_DOWN: &str = "Descendre";
pub const EDIT: &str = "Modifier";
pub const DELETE: &str = "Supprimer";

pub fn edit_title(label: &str) -> String {
    format!("Modifier {label}")
}
pub const BROWSE: &str = "Parcourir…";
pub const RUNNING_APPS: &str = "Applications ouvertes";
pub const FILTER_RUNNING: &str = "Filtrer les applications ouvertes";
pub const RUNNING_LOADING: &str = "Recherche des applications ouvertes…";
pub const NO_RUNNING: &str = "Aucune application ouverte.";
pub const NO_RUNNING_MATCH: &str = "Aucune application ouverte ne correspond à ce filtre.";
pub const SOURCES: &str = "Où chercher le logiciel";
pub const INSTALLED_GAMES: &str = "Jeux installés";
pub const FILTER_GAMES: &str = "Filtrer les jeux";
pub const GAMES_LOADING: &str = "Recherche des jeux installés…";
pub const NO_GAME_MATCH: &str = "Aucun jeu ne correspond à ce filtre.";
pub const NO_GAME: &str = "Aucun jeu trouvé";
pub const NO_GAME_TEXT: &str = "PowerPlanSync a cherché dans Steam, Epic Games, GOG, EA app, \
     Ubisoft Connect et Battle.net. Si votre jeu n’y est pas, choisissez son fichier. Vous pouvez \
     aussi l’ouvrir, puis le choisir dans les applications ouvertes.";
pub const SHOW_RUNNING: &str = "Voir les applications ouvertes";
pub const ALREADY_LISTED: &str = "Déjà dans la liste";
pub const CHOOSE_GAME_FILE: &str = "Choisir le fichier";
pub const OTHER_FILE: &str = "Autre fichier…";
pub const FILE_HELP: &str = "Dans le doute, prenez le premier. Si le jeu ouvre un autre fichier, \
     PowerPlanSync l’indiquera sous la liste des logiciels.";

pub fn other_file_title(game: &str) -> String {
    format!("Un autre fichier {} s’est ouvert", of(game))
}

pub fn other_file_text(followed: &str, opened: &str, plan_unchanged: bool) -> String {
    let plan = if plan_unchanged {
        " Le plan n’a pas changé."
    } else {
        ""
    };
    format!(
        "PowerPlanSync suit {followed}, pas {opened}.{plan} Si le jeu utilise {opened}, suivez ce \
         fichier à la place."
    )
}

pub fn keep_file(name: &str) -> String {
    format!("Garder {}", shortened(name))
}

pub fn replace_with(name: &str) -> String {
    format!("Remplacer par {}", shortened(name))
}

/// Un nom de fichier pour un bouton, qui ne passe pas à la ligne : le milieu d'un nom long saute.
fn shortened(name: &str) -> String {
    const KEPT: usize = 14;
    let letters: Vec<char> = name.chars().collect();
    if letters.len() <= KEPT * 2 {
        return name.into();
    }
    let part = |letters: &[char]| letters.iter().collect::<String>();
    format!(
        "{}…{}",
        part(&letters[..KEPT]),
        part(&letters[letters.len() - KEPT..])
    )
}

pub const CHOOSE_GAME: &str = "Choisissez au moins un jeu.";

/// « Steam · 2 fichiers possibles », tant qu'aucun fichier n'est choisi.
pub fn possible_files(count: usize) -> String {
    match count {
        0 => "aucun fichier trouvé".into(),
        1 => "1 fichier possible".into(),
        _ => format!("{count} fichiers possibles"),
    }
}

pub fn games_chosen(count: usize) -> String {
    match count {
        1 => "1 jeu choisi".into(),
        _ => format!("{count} jeux choisis"),
    }
}

pub fn add_games(count: usize) -> String {
    match count {
        0 => ADD.into(),
        1 => "Ajouter 1 jeu".into(),
        _ => format!("Ajouter {count} jeux"),
    }
}

/// Le nom lu du bouton qui choisit le fichier d'un jeu.
pub fn game_file(game: &str) -> String {
    format!("Fichier {}", of(game))
}

pub fn choose_file_of(game: &str) -> String {
    format!("Choisissez le fichier {}.", of(game))
}

pub const INACCESSIBLE: &str = "Fichier inaccessible · impossible à suivre";
pub const FILE: &str = "Fichier";
pub const SAME_NAME: &str = "Le même nom dans un autre dossier compte comme un autre logiciel.";
pub const FILE_NOT_FOUND: &str = "Fichier introuvable";
pub const NOT_FOUND_BADGE: &str = "Introuvable";
pub const CHOOSE_NEW_FILE: &str = "Choisir le nouveau fichier…";

pub fn file_moved(label: &str) -> String {
    format!(
        "{label} n’est plus à cet emplacement. Choisissez son nouveau fichier\u{a0}; le plan \
         associé est conservé."
    )
}

pub const DISPLAY_NAME: &str = "Nom affiché";
pub const NAME_PLACEHOLDER: &str = "Nom du logiciel";
pub const PLAN_DURING: &str = "Plan pendant l’exécution";
pub const PLAN_GONE: &str = "Ce plan n’existe plus dans Windows. Choisissez-en un autre.";
pub const CHOOSE_FILE: &str = "Choisissez le fichier du logiciel.";
pub const ENTER_NAME: &str = "Saisissez le nom affiché.";
pub const CHOOSE_PLAN: &str = "Choisissez un plan.";
pub const ADD: &str = "Ajouter";
pub const SAVE: &str = "Enregistrer";
pub const CANCEL: &str = "Annuler";
pub const ENTER_KEYS: [&str; 1] = ["Entrée"];
pub const ESCAPE_KEYS: [&str; 1] = ["Échap"];

// Schéma du trajet.
pub const ROUTE_NOW: &str = "Maintenant";
pub const ROUTE_NEXT: &str = "Ensuite, s’il est encore ouvert";
pub const ROUTE_ALL_CLOSED: &str = "Quand tous seront fermés";
pub const ROUTE_CLOSED: &str = "Quand il sera fermé";
pub const ROUTE_NEXT_OPENING: &str = "À la prochaine ouverture";
pub const ROUTE_SOFTWARE_PLAN: &str = "Plan du logiciel suivi";
pub const ROUTE_OTHER_PLAN: &str = "Différent du plan de retour";
pub const ROUTE_BEFORE: &str = "Avant";
pub const ROUTE_CHOSEN: &str = "Choisi dans Windows";
pub const ROUTE_NO_RETURN: &str = "Aucun retour prévu";
/// Lu seulement : à l'écran, la croix ferme la voie.
pub const ROUTE_REFUSED: &str = "Changement refusé";

/// Une étape lue : « Maintenant : Battlefield 6, Haute performance. »
pub fn route_step(when: &str, details: &str) -> String {
    if details.is_empty() {
        format!("{when}.")
    } else {
        format!("{when}\u{a0}: {details}.")
    }
}

/// Le nom accessible d'une action de ligne : « Monter Blender ».
pub fn row_action(action: &str, label: &str) -> String {
    format!("{action} {label}")
}

/// Le message qui suit **Supprimer** : « Blender a été retiré de la liste. »
pub fn removed(label: &str) -> String {
    format!("{} a été retiré de la liste.", software_name(label))
}

/// L'annonce d'**Annuler** : « Blender est revenu à sa place. »
pub fn restored(label: &str) -> String {
    format!("{} est revenu à sa place.", software_name(label))
}

/// L'annonce d'un déplacement : « Blender déplacé en position 1 sur 3. », suivie du plan actif
/// quand l'ordre l'a changé.
pub fn moved(label: &str, rank: usize, count: usize, plan: Option<&str>) -> String {
    let line = format!(
        "{} déplacé en position {rank} sur {count}.",
        software_name(label)
    );
    match plan {
        Some(plan) => format!("{line} {ACTIVE_PLAN}\u{a0}: {}.", plan_name(plan)),
        None => line,
    }
}

pub fn status_line(automation: Automation, detail: &str) -> String {
    format!("{} · {detail}", self::automation(automation))
}

pub fn software_open(label: &str) -> String {
    format!("{label} est ouvert")
}

pub fn taking_over(label: &str) -> String {
    format!("{label} prend le relais dans quelques secondes")
}

pub const RETURNING: &str = "retour dans quelques secondes";
pub const APPLYING: &str = "changement de plan en cours";
pub const ON_BATTERY: &str = "sur batterie, aucun plan ne sera changé";
pub const POWER_UNKNOWN: &str = "alimentation inconnue, aucun plan ne sera changé";
pub const NOTHING_OPEN: &str = "aucun logiciel suivi n’est ouvert";
pub const NOTHING_FOLLOWED: &str = "aucun logiciel n’est suivi";
pub const RETURN_PLAN_MISSING: &str = "plan de retour à confirmer";
pub const NO_CHANGE: &str = "aucun plan ne sera changé";
pub const CHOSEN_IN_WINDOWS: &str = "plan choisi dans Windows";
pub const REFUSED: &str = "Windows a refusé le changement de plan";
pub const REFUSED_DETAIL: &str = "changement de plan refusé";

pub fn windows_kept(plan: &str) -> String {
    format!("Windows garde le plan {}", plan_name(plan))
}

pub fn return_failed_detail(active: &str) -> String {
    format!("retour échoué, le plan {} reste actif", plan_name(active))
}

pub const ACTION_NEEDED: &str = "action nécessaire";
pub const RECOVERING: &str = "récupération en cours";
pub const SESSION_INACTIVE: &str = "session Windows inactive";
pub const NO_CONTROL: &str = "contrôle indisponible";
pub const CONTROL_ELSEWHERE: &str = "une autre session gère les plans";
pub const STOPPED: &str = "PowerPlanSync s’arrête";

pub fn badge(badge: Badge) -> &'static str {
    match badge {
        Badge::Applied => "Appliqué",
        Badge::Open => "Ouvert",
        Badge::Suspended => "Suspendu",
        Badge::Refused => "Refusé",
    }
}

pub fn followed(followed: usize, total: usize) -> String {
    match (followed, total) {
        (_, 0) => "Aucun logiciel associé".into(),
        (0 | 1, _) => format!("{followed} logiciel suivi sur {total}"),
        _ => format!("{followed} logiciels suivis sur {total}"),
    }
}

pub fn power_source(source: PowerSource) -> &'static str {
    match source {
        PowerSource::Ac => "Sur secteur",
        PowerSource::Battery => "Sur batterie",
        PowerSource::Unknown => "Alimentation inconnue",
    }
}

/// Un nom de plan dans une liste : l'apostrophe typographique, sans espace insécable pour que le
/// nom puisse passer à la ligne.
pub fn plan_label(name: &str) -> String {
    name.replace('\'', "’")
}

/// Nom de plan cité dans une phrase, insécable.
pub fn plan_name(name: &str) -> String {
    name.replace(' ', "\u{a0}").replace('\'', "’")
}

pub fn rule_accessible_name(rank: usize, label: &str, plan: &str, state: &str) -> String {
    format!(
        "{rank}. {label}, plan {}, {}",
        plan_name(plan),
        state.to_lowercase()
    )
}

pub fn active_during(plan: &str, label: &str) -> String {
    format!("{} pendant {label}", plan_name(plan))
}

pub fn reserved_return(reserved: &str, next: &str) -> String {
    format!(
        "À la fin du cycle en cours, PowerPlanSync reviendra au plan {}, choisi à son début. \
         Le plan {} s’appliquera à partir du prochain cycle.",
        plan_name(reserved),
        plan_name(next)
    )
}

pub fn error_message(error: &Error) -> String {
    match error {
        Error::Power(_) => "Windows n’a pas confirmé le plan demandé. Vérifiez les réglages puis réessayez.".into(),
        Error::Storage(_) => "La configuration ou le journal ne peut pas être lu ou enregistré. Les fichiers sont conservés. Vérifiez le dossier de données puis réessayez.".into(),
        Error::MissingPlan(_) => "Le plan demandé n’est plus disponible. Choisissez un plan installé.".into(),
        Error::MissingReturnPlan(_) => "Le plan de retour n’est plus disponible. Choisissez-en un autre dans Réglages, puis réessayez.".into(),
        Error::LostReturnPlan(_) => "Le plan de retour de ce cycle n’est plus disponible. Choisissez un plan dans Windows, puis réessayez.".into(),
        Error::InvalidConfiguration(message) => message.clone(),
        Error::ObservationUncertain => "Ce logiciel ne peut pas être identifié. L’automatisation est suspendue.".into(),
        Error::ForeignOwner => "Le journal appartient à un autre utilisateur. Aucun plan n’a été modifié.".into(),
        Error::StaleTransaction => "Le journal a changé. L’automatisation est suspendue pour conserver la récupération.".into(),
    }
}

pub const APP_NAME: &str = "PowerPlanSync";
pub const NAVIGATION: &str = "Navigation";
pub const PAGE_SOFTWARE: &str = "Logiciels";
pub const PAGE_SETTINGS: &str = "Réglages";
pub const PAGE_HELP: &str = "Aide et limites";

// Réglages.
pub const AFTER_CLOSING: &str = "Après fermeture";
pub const RETURN_PLAN_HINT: &str = "Appliqué quand le dernier logiciel suivi se ferme, même si un \
autre plan était actif avant son ouverture.";
pub const CONDITIONS: &str = "Conditions";
pub const ALLOW_ON_BATTERY: &str = "Changer de plan sur batterie";
pub const ALLOW_ON_BATTERY_HINT: &str = "Sinon, sur batterie, aucun logiciel ne change le plan et un \
cycle en cours revient au plan\u{a0}de\u{a0}retour.";
pub const START_AT_LOGIN: &str = "Démarrer avec Windows";
pub const START_AT_LOGIN_HINT: &str = "Ouvre PowerPlanSync dans la zone de notification à votre \
connexion. Ne déplacez pas le dossier de PowerPlanSync tant que cette option est activée.";
/// Refus de **Démarrer avec Windows** : la clé Run ne vise que le dossier de données normal.
pub const START_AT_LOGIN_CUSTOM_DATA: &str = "«\u{202f}Démarrer avec Windows\u{202f}» est indisponible \
avec un dossier de données personnalisé. Relancez PowerPlanSync sans --data-dir pour changer cette option.";
pub const START_AT_LOGIN_DEMO: &str =
    "«\u{202f}Démarrer avec Windows\u{202f}» est indisponible en démonstration.";
/// État de l'entrée de démarrage relu au lancement, quand il contredit les réglages.
pub const START_AT_LOGIN_STILL_ENABLED: &str = "Windows lance PowerPlanSync à la connexion alors que \
«\u{202f}Démarrer avec Windows\u{202f}» est désactivé. Activez puis désactivez l’option pour arrêter ce lancement.";
pub const START_AT_LOGIN_NO_LONGER_ENABLED: &str = "Windows ne lance plus PowerPlanSync à la connexion \
alors que «\u{202f}Démarrer avec Windows\u{202f}» est activé. Désactivez puis réactivez l’option pour le rétablir.";
pub const START_AT_LOGIN_CONFLICT: &str = "L’entrée de démarrage de PowerPlanSync dans Windows lance \
un autre emplacement. Elle est conservée et «\u{202f}Démarrer avec Windows\u{202f}» ne la modifie pas.";
pub const START_AT_LOGIN_UNCHECKED: &str =
    "«\u{202f}Démarrer avec Windows\u{202f}» ne peut pas être vérifié dans Windows.";
pub const START_AT_LOGIN_UNCHANGED: &str =
    "«\u{202f}Démarrer avec Windows\u{202f}» n’a pas pu être modifié dans Windows.";
pub const UPDATES: &str = "Mises à jour";
pub const AUTO_UPDATE: &str = "Mettre à jour automatiquement";
const AUTO_UPDATE_HINT: &str = "Cherche chaque jour une nouvelle version sur GitHub. Elle s’installe \
quand cette fenêtre est fermée et qu’aucun logiciel suivi n’est ouvert.";
pub const DATA: &str = "Données";
pub const DATA_FOLDER: &str = "Dossier des données";
pub const DATA_FOLDER_HINT: &str =
    "Logiciels associés, informations de récupération et\u{a0}journal.";
pub const OPEN_FOLDER: &str = "Ouvrir le dossier";

pub const HELP_SUBTITLE: &str = concat!(
    "PowerPlanSync ",
    env!("CARGO_PKG_VERSION"),
    " · données locales, sans compte"
);

/// Sous **Mettre à jour automatiquement**. Désactivé, l'état de la dernière recherche ne dit rien
/// d'utile.
pub fn auto_update_hint(enabled: bool, state: &UpdateState) -> String {
    match state {
        UpdateState::Ready(version) if enabled => format!(
            "La version {version} est prête. Elle s’installera quand cette fenêtre sera fermée et \
qu’aucun logiciel suivi ne sera ouvert."
        ),
        UpdateState::Refused(version) if enabled => format!(
            "La version {version} n’a pas pu s’installer. Vous pouvez la télécharger sur GitHub ou \
attendre la suivante."
        ),
        UpdateState::Unfinished if enabled => {
            "La dernière recherche n’a pas abouti. PowerPlanSync réessaiera demain.".into()
        }
        _ => AUTO_UPDATE_HINT.into(),
    }
}

pub struct HelpSection {
    pub title: &'static str,
    pub body: &'static str,
}

pub const HELP_SECTIONS: [HelpSection; 4] = [
    HelpSection {
        title: "Comment le plan est choisi",
        body: "Quand un logiciel suivi s’ouvre, son plan devient actif. Si plusieurs logiciels \
suivis sont ouverts, le premier de la liste décide du plan. Trois secondes après la fermeture \
complète du dernier logiciel suivi, PowerPlanSync applique le plan de retour. Un cycle va de \
l’ouverture du premier logiciel suivi à cette fermeture.",
    },
    HelpSection {
        title: "Votre choix dans Windows reste prioritaire",
        body: "Si le plan change dans Windows pendant un cycle, PowerPlanSync conserve ce choix \
jusqu’à la fin du cycle et ne revient pas au plan de retour. Choisissez Reprendre \
l’automatisation pour revenir aux plans des logiciels suivis.",
    },
    HelpSection {
        title: "Après un arrêt forcé",
        body: "Un arrêt forcé peut laisser le dernier plan actif. Au lancement suivant, PowerPlanSync \
vérifie le plan actif\u{a0}; si un autre plan a été choisi entre-temps, il est conservé.",
    },
    HelpSection {
        title: "Limites",
        body: "PowerPlanSync choisit parmi les plans déjà installés et les affiche sous leur nom \
dans Windows. Le mode «\u{202f}Recommandé\u{202f}» des Paramètres Windows peut être un réglage \
distinct des plans d’alimentation. Aucun gain d’images par seconde, de température ou de \
consommation n’est promis.",
    },
];
pub const VIEW_LICENSES: &str = "Voir les licences";
pub const QUIT: &str = "Quitter";
pub const COMMANDS: &str = "Commandes";
pub const COMMANDS_KEYS: [&str; 3] = ["Ctrl", "Maj", "P"];

pub const PALETTE: &str = "Palette de commandes";
pub const PALETTE_SEARCH: &str = "Rechercher une commande";
pub const PALETTE_NO_MATCH: &str = "Aucune commande ne correspond.";
pub const PALETTE_SELECT: &str = "Choisir";
pub const PALETTE_RUN: &str = "Lancer";
pub const PALETTE_CLOSE: &str = "Fermer";
pub const PALETTE_SELECT_KEYS: [&str; 2] = ["↑", "↓"];
pub const DOMAIN_AUTOMATION: &str = "Automatisation";
pub const VERB_ADD: &str = "ajouter";
pub const VERB_UNDO: &str = "annuler le retrait";
pub const VERB_OPEN: &str = "ouvrir";
pub const VERB_PAUSE: &str = "mettre en pause";
pub const VERB_RESUME: &str = "reprendre";
pub const VERB_QUIT: &str = "quitter";
pub const SETTINGS_KEYS: [&str; 2] = ["Ctrl", ","];
pub const HELP_KEYS: [&str; 1] = ["F1"];
pub const QUIT_KEYS: [&str; 2] = ["Ctrl", "Q"];

pub fn command(domain: &str, verb: &str) -> String {
    format!("{domain}\u{a0}: {verb}")
}

pub fn command_selected(name: &str, keys: &[&str], position: usize, count: usize) -> String {
    if keys.is_empty() {
        format!("{name}, {position} sur {count}")
    } else {
        format!("{name}, {}, {position} sur {count}", keys.join("+"))
    }
}
pub const MINIMIZE: &str = "Réduire";
pub const MAXIMIZE: &str = "Agrandir";
pub const RESTORE: &str = "Restaurer";
pub const CLOSE: &str = "Fermer";
pub const CONTROL_UNAVAILABLE: &str = "Contrôle indisponible";
pub const CONTROL_HELD: &str = "PowerPlanSync gère déjà les plans depuis une autre session Windows. \
Aucun plan n’a été modifié. Quittez-le dans cette autre session, puis réessayez.";
pub const CONTROL_LOCK_UNREADABLE: &str = "PowerPlanSync ne peut pas vérifier si une autre \
session gère déjà les plans. Aucun plan n’a été modifié. Réessayez dans un instant.";
pub const RETRY: &str = "Réessayer";

pub const SELECT_PLACEHOLDER: &str = "Choisir un plan";

pub const TRAY_OPEN: &str = "Ouvrir PowerPlanSync";
pub const TRAY_PAUSE: &str = "Mettre en pause";
pub const TRAY_RESUME: &str = "Reprendre";
pub const TRAY_QUIT: &str = "Quitter PowerPlanSync";
pub const HIDDEN_TITLE: &str = "PowerPlanSync reste ouvert";
pub const WINDOW_LOST_TITLE: &str = "La fenêtre de PowerPlanSync s’est fermée";
pub const WINDOW_LOST_BODY: &str = "Le suivi continue. Cliquez sur l’icône pour la rouvrir.";
pub const HIDDEN_BODY: &str = "Il continue de fonctionner dans la zone de notification, parfois \
     parmi les icônes masquées (^). Pour l’arrêter, faites un clic droit sur son icône, puis \
     choisissez Quitter PowerPlanSync.";

/// Infobulle de l'icône : le plan actif, puis la ligne d'état.
pub fn tray_tooltip(plan: &str, status: &str) -> String {
    format!("PowerPlanSync · {plan}\n{status}")
}

pub const GETTING_STARTED: &str = "Pour commencer";
pub const NOTHING_BEFORE_ACTIVATION: &str = "rien ne change dans Windows avant l’étape 3";
pub const STEP_ADD_HINT: &str =
    "Choisissez le fichier du logiciel ou une application déjà ouverte, puis son plan.";
pub const CHOOSE_GAMES: &str = "Choisir parmi ces jeux";
pub const CHOOSE_ONLY_GAME: &str = "Choisir ce jeu";
pub const ADD_OTHER_SOFTWARE: &str = "Ajouter un autre logiciel";

pub fn games_found(count: usize) -> String {
    match count {
        1 => "1 jeu trouvé sur ce PC\u{a0}:".into(),
        _ => format!("{count} jeux trouvés sur ce PC\u{a0}:"),
    }
}

/// Les jeux qui ne tiennent pas dans l'étape 1.
pub fn other_games(count: usize) -> Option<String> {
    match count {
        0 => None,
        1 => Some("et 1 autre".into()),
        _ => Some(format!("et {count} autres")),
    }
}

pub const STEP_ADD_FOLLOW: &str =
    "Ajoutez un logiciel, ou activez Suivre sur un logiciel de la liste ci-dessous.";
pub const STEP_ADD_REPLAN: &str =
    "Ajoutez un logiciel, ou choisissez un autre plan pour un logiciel de la liste ci-dessous.";
pub const STEP_ADD_DONE: &str = "Vous pourrez en ajouter d’autres ensuite.";
pub const STEP_RETURN: &str = "Confirmer le plan de retour";
pub const STEP_RETURN_HINT: &str = "Plan appliqué quand le dernier logiciel suivi se ferme. Vérifiez la proposition, puis confirmez.";
pub const STEP_RETURN_MISSING: &str =
    "Le plan Utilisation\u{a0}normale n’existe pas sur ce PC. Choisissez le plan de retour.";
pub const STEP_RETURN_GONE: &str =
    "Le plan de retour choisi n’existe plus dans Windows. Choisissez-en un autre.";
pub const STEP_RETURN_DONE: &str = "Modifiable à tout moment dans Réglages.";
pub const RETURN_PLAN: &str = "Plan de retour";
pub const CONFIRM: &str = "Confirmer";
pub const ACTIVATE: &str = "Activer l’automatisation";
pub const STEP_ACTIVATE_LOCKED: &str = "Disponible après les étapes 1 et 2.";

/// Ce que fera l'étape 3 : le logiciel suivi, ou « un logiciel suivi » s'il y en a plusieurs.
pub fn activate_ready(followed: &[&str]) -> String {
    match followed {
        [label] => format!(
            "PowerPlanSync changera le plan à l’ouverture {}.",
            of(label)
        ),
        _ => "PowerPlanSync changera le plan à l’ouverture d’un logiciel suivi.".into(),
    }
}

/// Le résumé de l'étape 1 faite : le logiciel et son plan, ou leur nombre.
pub fn step_add_summary(followed: &[(&str, &str)]) -> String {
    match followed {
        [(label, plan)] => format!("{label} · {}", plan_name(plan)),
        _ => format!("{} logiciels suivis", followed.len()),
    }
}

/// Le nom lu d'une étape : « Étape 2 sur 3, Confirmer le plan de retour, terminée ».
pub fn step_name(number: usize, title: &str, done: bool) -> String {
    let state = if done { "terminée" } else { "à faire" };
    format!("Étape {number} sur 3, {title}, {state}")
}

/// « de Blender », « d’Elden Ring », insécable : « Battlefield 6. » ne se coupe pas.
fn of(label: &str) -> String {
    let label = label.replace(' ', "\u{a0}");
    let vowel = label
        .chars()
        .next()
        .is_some_and(|first| "aeiouàâäéèêëîïôöùûüœæAEIOUÀÂÄÉÈÊËÎÏÔÖÙÛÜŒÆ".contains(first));
    if vowel {
        format!("d’{label}")
    } else {
        format!("de {label}")
    }
}

pub const SETTINGS_UNREADABLE_DETAIL: &str = "réglages illisibles";
pub const SETTINGS_UNREADABLE: &str = "Les réglages sont illisibles";
pub const SETTINGS_UNREADABLE_TEXT: &str = "PowerPlanSync n’a pas pu lire config.json. Le \
fichier et sa copie de secours sont conservés sans modification. L’automatisation reste arrêtée \
tant que les réglages ne sont pas lisibles.";
pub const SETTINGS_UNREADABLE_HINT: &str = "Aucun plan n’a été changé. La section \
«\u{a0}Réglages illisibles\u{a0}» du guide explique comment restaurer la copie\u{a0}de\u{a0}secours.";
pub const OPEN_DATA_FOLDER: &str = "Ouvrir le dossier des données";
pub const RELOAD_SETTINGS: &str = "Relire les réglages";
pub const OPEN_GUIDE: &str = "Ouvrir le guide";
pub const OPEN_POWER_OPTIONS: &str = "Ouvrir les options d’alimentation";
pub const RESUME_AUTOMATION: &str = "Reprendre l’automatisation";
pub const QUIT_ANYWAY: &str = "Quitter quand même";

pub fn chosen_text(chosen: &str) -> String {
    format!(
        "Le plan {} a été choisi dans Windows pendant le cycle. PowerPlanSync garde ce plan et \
         ne reviendra pas au plan de retour quand le dernier logiciel suivi se fermera.",
        plan_name(chosen)
    )
}

pub fn chosen_hint(plan: &str, label: &str) -> String {
    format!(
        "Reprendre l’automatisation applique de nouveau le plan {}, car {} est ouvert.",
        plan_name(plan),
        software_name(label)
    )
}

pub fn refused_text(plan: &str, label: &str) -> String {
    format!(
        "Le plan {} n’a pas été appliqué pour {}. PowerPlanSync ne réessaiera pas seul. \
         Réessayez, ou vérifiez ce plan dans les options d’alimentation.",
        plan_name(plan),
        software_name(label)
    )
}

pub fn return_failed_title(plan: Option<&str>) -> String {
    match plan {
        Some(plan) => format!("Le retour au plan {} a échoué", plan_name(plan)),
        None => "Le retour au plan de retour a échoué".into(),
    }
}

/// Nom de logiciel cité dans une phrase, insécable : « Battlefield 6. » ne se coupe pas.
fn software_name(label: &str) -> String {
    label.replace(' ', "\u{a0}")
}

pub fn return_failed_text(active: &str) -> String {
    format!(
        "Le plan actif reste {}. Réessayez, ou choisissez un plan dans les options \
         d’alimentation avant de quitter.",
        plan_name(active)
    )
}

pub fn return_failed_hint(active: &str) -> String {
    format!(
        "Quitter quand même laisse le plan {} actif. Au prochain lancement, PowerPlanSync \
         tentera le retour si le plan n’a pas changé.",
        plan_name(active)
    )
}

#[cfg(test)]
mod tests {
    /// Contrat, « Vocabulaire » : les textes affichés utilisent l'apostrophe typographique.
    #[test]
    fn displayed_texts_use_the_typographic_apostrophe() {
        let source = include_str!("strings.rs");
        let texts = source.split("#[cfg(test)]").next().unwrap();
        let straight: Vec<_> = texts
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .filter(|line| {
                let letters: Vec<char> = line.chars().collect();
                letters
                    .windows(3)
                    .any(|w| w[0].is_alphabetic() && w[1] == '\'' && w[2].is_alphabetic())
            })
            .collect();
        assert!(straight.is_empty(), "{straight:#?}");
    }
}
