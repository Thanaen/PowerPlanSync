//! Un autre fichier d'un jeu suivi s'est ouvert (D20, FR-030) : seulement signalé, jamais transmis
//! au moteur qui décide des plans.

use serde::{Deserialize, Serialize};

use crate::domain::{AppRule, ExecutablePath, PlanId, RuleId};

/// Un programme intermédiaire se ferme avant ce délai.
const OPEN_FOR_MS: u64 = 10_000;

/// Le message « autre fichier » de la page **Logiciels**.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtherFileDisplay {
    /// À rendre avec la réponse : un message remplacé entre-temps n'est pas celui qui a été lu.
    pub id: u32,
    pub label: String,
    /// Noms des fichiers, sans leur dossier.
    pub followed: String,
    pub opened: String,
    /// Faux si un cycle a commencé ou si le plan a changé depuis l'ouverture de l'autre fichier.
    pub plan_unchanged: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OtherFileAnswer {
    /// **Garder** le fichier suivi : l'autre n'est plus signalé.
    Keep,
    /// **Remplacer** le fichier suivi par l'autre.
    Replace,
}

/// Ce qu'une observation dit des fichiers des règles activées, dans l'écriture des règles.
#[derive(Clone, Debug, Default)]
pub struct SeenFiles {
    pub followed: Vec<ExecutablePath>,
    /// Fichiers suivis dont un processus illisible porte le nom : peut-être ouverts.
    pub uncertain: Vec<ExecutablePath>,
    pub others: Vec<ExecutablePath>,
    /// Faux quand la liste des processus n'a pas pu être lue.
    pub complete: bool,
}

/// Le cycle et le plan observés : ils changent dès que le plan a pu changer.
pub type PlanMark = (Option<u64>, Option<PlanId>);

struct Open {
    rule: RuleId,
    file: ExecutablePath,
    since_ms: u64,
    plan_unchanged: bool,
}

struct Reported {
    rule: RuleId,
    file: ExecutablePath,
    display: OtherFileDisplay,
}

#[derive(Default)]
pub struct OtherFiles {
    rules: Vec<AppRule>,
    plan: PlanMark,
    /// Ouverts sans le fichier suivi, sans interruption.
    open: Vec<Open>,
    /// Un par logiciel au plus, du plus ancien au plus récent.
    reported: Vec<Reported>,
    last_id: u32,
}

impl OtherFiles {
    /// Rend vrai si les règles ont changé. Un logiciel modifié, retiré ou qui n'est plus suivi
    /// perd son message ; le déplacer n'y change rien.
    pub fn set_rules(&mut self, rules: &[AppRule]) -> bool {
        if self.rules == rules {
            return false;
        }
        let find = |rules: &[AppRule], id| rules.iter().find(|r| r.id == id).cloned();
        let still_valid = |id: RuleId, file: &ExecutablePath| {
            find(rules, id).is_some_and(|rule| rule.enabled)
                && find(rules, id) == find(&self.rules, id)
                && !is_followed(rules, file)
        };
        self.open.retain(|open| still_valid(open.rule, &open.file));
        self.reported
            .retain(|reported| still_valid(reported.rule, &reported.file));
        self.rules = rules.to_vec();
        true
    }

    /// À appeler après chaque décision du moteur.
    pub fn set_plan(&mut self, plan: PlanMark) {
        if self.plan == plan {
            return;
        }
        self.plan = plan;
        for open in &mut self.open {
            open.plan_unchanged = false;
        }
        for reported in &mut self.reported {
            reported.display.plan_unchanged = false;
        }
    }

    /// Sans observation régulière, la durée d'ouverture n'est plus connue.
    pub fn stop_counting(&mut self) {
        self.open.clear();
    }

    /// `name` rend le nom d'un fichier tel qu'il s'écrit sur le disque.
    pub fn observe(
        &mut self,
        now_ms: u64,
        seen: &SeenFiles,
        name: impl Fn(&ExecutablePath) -> String,
    ) {
        for rule in self.rules.iter().filter(|rule| rule.enabled) {
            let followed_open = seen.followed.contains(&rule.executable);
            if followed_open {
                self.reported.retain(|reported| reported.rule != rule.id);
            }
            if followed_open || !seen.complete || seen.uncertain.contains(&rule.executable) {
                self.open.retain(|open| open.rule != rule.id);
                continue;
            }
            self.open
                .retain(|open| open.rule != rule.id || seen.others.contains(&open.file));
            for file in &rule.alternatives {
                let counted = self
                    .open
                    .iter()
                    .any(|open| open.rule == rule.id && open.file == *file);
                if !counted && seen.others.contains(file) && !is_followed(&self.rules, file) {
                    self.open.push(Open {
                        rule: rule.id,
                        file: file.clone(),
                        since_ms: now_ms,
                        plan_unchanged: true,
                    });
                }
            }
            if self.reported.iter().any(|r| r.rule == rule.id) {
                continue;
            }
            let ready = self.open.iter().find(|open| {
                open.rule == rule.id && now_ms.saturating_sub(open.since_ms) >= OPEN_FOR_MS
            });
            if let Some(open) = ready {
                self.last_id += 1;
                self.reported.push(Reported {
                    rule: rule.id,
                    file: open.file.clone(),
                    display: OtherFileDisplay {
                        id: self.last_id,
                        label: rule.label.clone(),
                        followed: name(&rule.executable),
                        opened: name(&open.file),
                        plan_unchanged: open.plan_unchanged,
                    },
                });
            }
        }
    }

    /// Le seul message affiché : le plus ancien.
    pub fn display(&self) -> Option<OtherFileDisplay> {
        self.reported.first().map(|r| r.display.clone())
    }

    /// Le logiciel et l'autre fichier du message `id`, s'il est toujours affiché.
    pub fn reported(&self, id: u32) -> Option<(RuleId, ExecutablePath)> {
        let reported = self.reported.first().filter(|r| r.display.id == id)?;
        Some((reported.rule, reported.file.clone()))
    }
}

/// Un fichier qui appartient à une règle, même désactivée, ne peut pas en remplacer un autre.
fn is_followed(rules: &[AppRule], file: &ExecutablePath) -> bool {
    rules.iter().any(|rule| rule.executable == *file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> ExecutablePath {
        ExecutablePath(name.encode_utf16().collect())
    }

    fn rule(id: u64, executable: &str, alternatives: &[&str]) -> AppRule {
        AppRule {
            id: RuleId(id),
            label: format!("Jeu {id}"),
            executable: file(executable),
            plan: PlanId(2),
            enabled: true,
            alternatives: alternatives.iter().map(|name| file(name)).collect(),
        }
    }

    fn files(names: &[&str]) -> Vec<ExecutablePath> {
        names.iter().map(|name| file(name)).collect()
    }

    fn seen(followed: &[&str], others: &[&str]) -> SeenFiles {
        SeenFiles {
            followed: files(followed),
            others: files(others),
            uncertain: vec![],
            complete: true,
        }
    }

    fn watching(rules: &[AppRule]) -> OtherFiles {
        let mut other = OtherFiles::default();
        assert!(other.set_rules(rules));
        other
    }

    fn at(other: &mut OtherFiles, seconds: u64, seen: &SeenFiles) -> Option<(String, String)> {
        other.observe(seconds * 1_000, seen, ExecutablePath::display);
        other.display().map(|d| (d.followed, d.opened))
    }

    fn message(followed: &str, opened: &str) -> Option<(String, String)> {
        Some((followed.into(), opened.into()))
    }

    #[test]
    fn another_file_is_reported_after_ten_seconds_without_the_followed_one() {
        let mut other = watching(&[rule(1, "a", &["b", "c"])]);
        let open = seen(&[], &["b"]);
        assert_eq!(at(&mut other, 5, &open), None);
        assert_eq!(at(&mut other, 14, &open), None);
        assert_eq!(at(&mut other, 15, &open), message("a", "b"));
        let shown = other.display().unwrap();
        assert_eq!(shown.label, "Jeu 1");
        assert!(shown.plan_unchanged);
        // Le message reste après la fermeture de l'autre fichier, et un second n'y change rien.
        assert_eq!(at(&mut other, 16, &seen(&[], &["c"])), message("a", "b"));
        assert_eq!(at(&mut other, 40, &seen(&[], &["c"])), message("a", "b"));
        // Il disparaît quand le fichier suivi s'ouvre.
        assert_eq!(at(&mut other, 41, &seen(&["a"], &["b"])), None);
        assert_eq!(at(&mut other, 60, &seen(&["a"], &["b"])), None);
    }

    #[test]
    fn a_program_that_only_starts_the_game_is_not_reported() {
        let mut other = watching(&[rule(1, "a", &["b", "c"])]);
        assert_eq!(at(&mut other, 0, &seen(&[], &["b"])), None);
        assert_eq!(at(&mut other, 9, &seen(&[], &["b"])), None);
        assert_eq!(at(&mut other, 10, &seen(&["a"], &["b"])), None);
        // Deux programmes courts ne s'additionnent pas, ni deux ouvertures du même.
        assert_eq!(at(&mut other, 20, &seen(&[], &["b"])), None);
        assert_eq!(at(&mut other, 28, &seen(&[], &["c"])), None);
        assert_eq!(at(&mut other, 32, &seen(&[], &["b"])), None);
        assert_eq!(at(&mut other, 41, &seen(&[], &["b"])), None);
        assert_eq!(at(&mut other, 42, &seen(&[], &["b"])), message("a", "b"));
    }

    #[test]
    fn a_file_of_another_rule_or_of_an_unfollowed_one_is_not_reported() {
        let mut off = rule(2, "b", &["c"]);
        off.enabled = false;
        let mut other = watching(&[rule(1, "a", &["b"]), off]);
        let open = seen(&[], &["b", "c"]);
        at(&mut other, 0, &open);
        assert_eq!(at(&mut other, 60, &open), None);
    }

    #[test]
    fn an_uncertain_observation_restarts_the_count_and_keeps_the_message() {
        let mut other = watching(&[rule(1, "a", &["b"])]);
        let open = seen(&[], &["b"]);
        let maybe = SeenFiles {
            uncertain: files(&["a"]),
            ..open.clone()
        };
        let unread = SeenFiles::default();
        at(&mut other, 0, &open);
        assert_eq!(at(&mut other, 9, &maybe), None);
        assert_eq!(at(&mut other, 30, &maybe), None);
        at(&mut other, 31, &open);
        assert_eq!(at(&mut other, 40, &unread), None);
        assert_eq!(at(&mut other, 41, &open), None);
        assert_eq!(at(&mut other, 51, &open), message("a", "b"));
        assert_eq!(at(&mut other, 52, &maybe), message("a", "b"));
        assert_eq!(at(&mut other, 53, &unread), message("a", "b"));
        // Un doute sur un autre logiciel ne retarde pas celui-ci.
        let mut other = watching(&[rule(1, "a", &["b"]), rule(2, "x", &[])]);
        let elsewhere = SeenFiles {
            uncertain: files(&["x"]),
            ..open
        };
        at(&mut other, 0, &elsewhere);
        assert_eq!(at(&mut other, 10, &elsewhere), message("a", "b"));
    }

    #[test]
    fn the_count_stops_with_the_observation() {
        let mut other = watching(&[rule(1, "a", &["b"])]);
        at(&mut other, 0, &seen(&[], &["b"]));
        other.stop_counting();
        assert_eq!(at(&mut other, 60, &seen(&[], &["b"])), None);
        assert_eq!(at(&mut other, 70, &seen(&[], &["b"])), message("a", "b"));
        other.stop_counting();
        assert!(other.display().is_some());
    }

    #[test]
    fn a_plan_change_since_the_opening_is_remembered() {
        let mut other = watching(&[rule(1, "a", &["b"])]);
        let open = seen(&[], &["b"]);
        other.set_plan((None, Some(PlanId(1))));
        at(&mut other, 0, &open);
        other.set_plan((None, Some(PlanId(1))));
        other.set_plan((Some(1), Some(PlanId(1))));
        other.set_plan((None, Some(PlanId(1))));
        at(&mut other, 10, &open);
        assert!(!other.display().unwrap().plan_unchanged);

        let mut other = watching(&[rule(1, "a", &["b"])]);
        at(&mut other, 0, &open);
        at(&mut other, 10, &open);
        assert!(other.display().unwrap().plan_unchanged);
        other.set_plan((None, Some(PlanId(2))));
        assert!(!other.display().unwrap().plan_unchanged);
    }

    #[test]
    fn changing_the_rule_drops_the_message_and_moving_it_does_not() {
        let first = rule(1, "a", &["b"]);
        let second = rule(2, "x", &["y"]);
        let reported = || {
            let mut other = watching(&[first.clone(), second.clone()]);
            at(&mut other, 0, &seen(&[], &["b"]));
            at(&mut other, 10, &seen(&[], &["b"]));
            other
        };
        let mut other = reported();
        assert!(!other.set_rules(&[first.clone(), second.clone()]));
        assert!(other.set_rules(&[second.clone(), first.clone()]));
        assert!(other.display().is_some());

        let edited = |edit: fn(&mut AppRule)| {
            let mut rule = first.clone();
            edit(&mut rule);
            rule
        };
        for rules in [
            vec![second.clone()],
            vec![edited(|rule| rule.enabled = false), second.clone()],
            vec![edited(|rule| rule.label = "Autre".into()), second.clone()],
            vec![edited(|rule| rule.alternatives.clear()), second.clone()],
            vec![first.clone(), rule(2, "b", &[])],
        ] {
            let mut other = reported();
            other.set_rules(&rules);
            assert_eq!(other.display(), None);
        }
    }

    #[test]
    fn one_message_at_a_time_and_an_answer_names_it() {
        let rules = [rule(1, "a", &["b"]), rule(2, "x", &["y"])];
        let mut other = watching(&rules);
        at(&mut other, 0, &seen(&[], &["y"]));
        at(&mut other, 5, &seen(&[], &["y", "b"]));
        assert_eq!(
            at(&mut other, 10, &seen(&[], &["y", "b"])),
            message("x", "y")
        );
        assert_eq!(
            at(&mut other, 15, &seen(&[], &["y", "b"])),
            message("x", "y")
        );
        let first = other.display().unwrap().id;
        assert_eq!(other.reported(first), Some((RuleId(2), file("y"))));
        let mut kept = rules.clone();
        kept[1].keep_instead_of(&file("y"));
        other.set_rules(&kept);
        let next = other.display().unwrap();
        assert_eq!((next.followed.as_str(), next.opened.as_str()), ("a", "b"));
        assert_eq!(other.reported(first), None);
        assert_eq!(other.reported(next.id), Some((RuleId(1), file("b"))));
    }
}
