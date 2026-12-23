# US2 : matrice des protections (T027)

État au 22 décembre 2026, sur la machine de référence de [us1.md](us1.md). Chaque ligne reprend
le tableau « Vérifier les protections » de [quickstart.md](../quickstart.md). Une preuve
automatisée passe par un adaptateur simulé ; un essai réel change le plan Windows avec
l'exécutable témoin. Les essais réels ont été exécutés un par un et le plan initial du PC
a été relu identique après chacun : Haute performance le 31 octobre, Utilisation normale le
22 décembre.

| Scénario | Preuve automatisée | Essai réel | Statut |
| --- | --- | --- | --- |
| Deux règles actives | `ordered_rules_recompute_immediately_for_explicit_edits` | `two-rules-priority` : seconde règle, première, seconde après la grâce, retour, sans plan intermédiaire | Vérifié |
| Plan changé manuellement en jeu | `revoked_record_never_restores_even_when_original_guid_returns`, `protected_exit_preserves_external_plan` | `manual-external-override` : le plan choisi reste après la fermeture du témoin | Vérifié |
| Reprendre pendant cette suspension | `resume_after_manual_override_starts_new_cycle` | **Reprendre l'automatisation** dans la fenêtre : le plan du logiciel revient, puis le retour à la fermeture | Vérifié |
| Pause puis relance | `pause_survives_restart_and_failed_return_requires_retry`, `reload_keeps_a_pause_found_in_the_file` | **Mettre en pause** pendant un cycle : retour immédiat. Relancée témoin ouvert, l'application reste en pause et le plan ne change pas ; **Reprendre** applique le plan | Vérifié |
| Changer le retour pendant un cycle | `changing_only_return_does_not_shorten_natural_exit_grace`, `already_active_still_returns_to_explicit_frozen_plan` | Retour changé dans **Réglages** témoin ouvert : le premier cycle revient à l'ancien, le suivant au nouveau | Vérifié |
| Plan cible ou retour manquant | `blocked_power_failure_only_retries_after_user_command`, `a_vanished_return_plan_is_not_called_the_missing_normal_plan`, `a_cycle_never_starts_without_an_installed_return_plan` | GUID absent de Windows, comme cible puis comme retour : plan inchangé et erreur visible. Le retour absent a révélé un défaut, corrigé (#101) | Vérifié |
| Lecture de processus indéterminée | `uncertainty_keeps_known_instance_then_blocks_at_ten_seconds`, `reused_pid_with_new_creation_does_not_keep_old_software_alive` | — | Automatisé seulement |
| Journal non inscriptible | `prepare_failure_forbids_power_write_and_periodic_retries` | Un dossier occupe la place de `recovery.json` : plan inchangé et erreur visible | Vérifié |
| Coupure à chaque phase du journal | `recovery_matrix_respects_every_record_phase`, `failed_confirmation_keeps_prepared_record_for_restart`, `finalization_failure_recovers_without_repeating_acquisition` | `crash-restart-recovery` : arrêt forcé de l'application pendant un cycle, retour au plan d'avant le cycle au relancement | Vérifié pour la coupure après confirmation |
| Journal corrompu ou version future | `future_and_invalid_files_are_preserved`, `interrupted_temporary_file_preserves_last_valid_configuration` | `recovery.json` illisible, puis `config.json` en version 99 : plan inchangé, erreur visible, fichiers identiques octet pour octet | Vérifié |
| Batterie non autorisée | `battery_wait_says_no_plan_will_change` (présentation) | **Non exécutable** : la machine de référence est un PC fixe sans batterie | Ouvert |
| Veille et reprise | `suspend_keeps_cycle_and_resume_observes_current_processes`, `resume_broadcast_requests_a_fresh_snapshot` | **Non exécuté** : mettre le PC en veille interrompt la session d'essai sans personne pour le réveiller | Ouvert |
| Changement de session | `global_probe_refuses_a_second_controller_and_recovers_after_release`, `screen_lock_does_not_mark_the_session_inactive`, `a_lock_held_or_denied_reads_as_another_session_in_control` | **Non exécuté** : exige un second compte standard ouvert en même temps | Ouvert |
| Quitter avec retour refusé | `quit_after_failed_initial_write_leaves_the_original_plan`, `a_failed_return_while_quitting_keeps_the_active_plan_in_view` | Un dossier occupe la place de `recovery.json` : le message propose ses choix, puis **Réessayer** rétablit le plan ([essai](prototype-results.md#paquet-et-corrections-du-23-décembre-2026-t044-t080-t103)) | Vérifié |

Les journaux et mesures des essais réels sont dans
[behaviors/20261031-162909-fa4c40fa/](behaviors/20261031-162909-fa4c40fa/),
[behaviors/20261222-191505-bc53bc7c/](behaviors/20261222-191505-bc53bc7c/) et
[behaviors/20261223-013510-c83a76d9/](behaviors/20261223-013510-c83a76d9/).

## Essais réels du 22 décembre 2026

Mode réel, données isolées, `demo_target` suivi avec Haute performance et retour vers Utilisation
normale. Le plan est lu par `powercfg` de 3 à 6 s après chaque action ; la fenêtre est lue et pilotée
par UI Automation. Deux défauts ont été trouvés et corrigés (#101) :

- avec un plan de retour absent de Windows, l'application appliquait le plan du logiciel sans rien
  signaler, puis ne pouvait plus en revenir. Aucun cycle ne commence plus sans retour installé ;
- avec un journal illisible, le statut disait « une autre session gère les plans ». Il dit
  « contrôle indisponible ».

Avant ce correctif, le même essai a montré **Quitter** avec un retour impossible : l'application reste
ouverte, garde son journal et propose **Réessayer**, **Ouvrir les options d'alimentation** et **Quitter
quand même**. Un refus de Windows lui-même reste vérifié par l'adaptateur simulé.

T027 reste ouverte. Batterie, veille et changement de session demandent un ordinateur portable
ou une personne présente devant le PC. Les deux lignes « Automatisé seulement » passent par un
adaptateur simulé, comme le guide l'admet pour les erreurs difficiles à reproduire.
