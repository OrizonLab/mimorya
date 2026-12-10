# CLAUDE.md — règles de développement

Plateforme de collaborateur IA d'entreprise (nom de code provisoire **Mimorya**).
Lire d'abord : `docs/PRODUCT_VISION.md`, `docs/ARCHITECTURE.md`, `docs/SECURITY.md`,
`docs/AGENT_ENGINE.md`, `docs/DATA_MODEL.md`, `docs/DECISIONS.md`, `docs/ROADMAP.md`.
Installer une bêta : `docs/INSTALLATION.md`, puis les essais de `docs/RECETTE_BETA.md`
(ADR-224) ; reprendre après un incident : `docs/RECOVERY_PLAN.md`. Utiliser et administrer
la plateforme : le manuel, `docs/manuel/` (une page par écran du menu et par onglet
d'administration, tenue par `crates/api/tests/manual.rs`, ADR-228) ; un écran ou un onglet
nouveau ou changé met sa page à jour. Écrire un texte que lit une personne (écran, refus,
e-mail, message d'une messagerie) : la charte `docs/REDACTION_INTERFACE.md` (ADR-229),
que vérifient `apps/web/scripts/check-wording.mjs` (dans `pnpm check:web`) et
`crates/api/tests/wording.rs`.

## Langues

- Documentation, libellés d'interface, messages destinés aux utilisateurs et consignes
  données au modèle : **français**.
- Code, identifiants, commentaires, messages de commit : **anglais** (ADR-013).

## Carte du dépôt

Le serveur est un espace de travail Cargo (Rust, édition 2024) ; l'interface est
l'unique paquet Node (ADR-018).

| Chemin              | Rôle                                                                                                                                                                       | Règle                                                             |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `crates/core`       | Domaine pur : autorisation, organigramme, autonomie, contrat d'outil, règles de mémoire, démo                                                                              | Aucune E/S (ni base, ni réseau, ni fichier).                      |
| `crates/db`         | Migrations SQL (sqlx), RLS, dépôts, seed                                                                                                                                   | Tout accès tenant passe par `Database::begin(tenant_id)`.         |
| `crates/agent`      | Fournisseurs LLM, boucle, PEP, budgets, vérification, outils mémoire/compétences                                                                                           | Dépend de ports (`runtime/ports.rs`), jamais de `db`.             |
| `crates/connectors` | Connecteurs (démo, MCP)                                                                                                                                                    | Chaque outil filtre ses données avec `ctx.authz`.                 |
| `crates/extract`    | Lecture des documents déposés (PDF, Word, texte), dans le processus `mimorya-extract`                                                                                      | Lit l'entrée standard, écrit la sortie ; jamais dans l'API.       |
| `crates/api`        | axum : sessions, routes, SSE, orchestration des runs, binaires `mimorya-api`/`-admin`/`-seed`/`-extract`                                                                   | Compose les crates ; aucune règle métier dupliquée.               |
| `apps/web`          | Next.js                                                                                                                                                                    | Parle uniquement à `/api/*` (relayé vers l'API).                  |
| `vendor/`           | Crates gardés par la plateforme avec un correctif : analyseur IMAP d'async-imap, imbrication bornée ; mail-parser, e-mails joints bornés (ADR-205, `MIMORYA.md` de chacun) | Ajouts marqués ; chacun retiré quand une version publiée corrige. |

Repères à l'intérieur des crates :

- `core/src/authz/` (types, moteur, conditions ABAC, organigramme ; une autorisation
  n'élargit que le périmètre de qui détient la permission, ADR-168), `core/src/policy_rules/`
  (ce qu'une politique peut dire, ADR-022 ; ce qu'une autorisation accorde et le délai de
  sa proposition, `grants.rs`, ADR-168), `core/src/tools/`
  (contrat d'outil, outils typés, comptes reliés de la personne servie : `accounts.rs`,
  ADR-117, et son compte à la messagerie standard, ouvert pour un appel, le serveur qui le refuse nommé (`MailServerRole` : IMAP, SMTP ou CalDAV), ADR-205), `core/src/brand/` (marque de l'installation : noms du produit et de l'assistant, accents et contraste WCAG AA contre les fonds de `globals.css`, images aux noms fixes lues de leur contenu, SVG refusé s'il peut exécuter ou joindre quoi que ce soit, ADR-222), `core/src/manual/` (manuel `docs/manuel` embarqué dans le serveur pour l'assistant : pages et leur sujet tiré du sommaire, liens réduits à leur texte, « Références » laissées, produit jamais nommé ; une page ajoutée au manuel s'ajoute à `files.rs`, ADR-241), `core/src/getting_started.rs` (étapes de la mise en route d'une entreprise, chacune prise par qui détient sa permission sur toute l'entreprise, faite selon son état, ADR-237), `core/src/autonomy.rs` (niveaux d'autonomie et risque des outils ; niveaux qu'une entreprise choisit, `OFFERED_LEVELS`, et le sien lu de ses réglages, `company_level`, ADR-240), `core/src/time_saved/` (temps gagné : réponses offertes à « Cette réponse vous a-t-elle fait gagner du temps ? », estimation d'une demande, avis sinon compétence sinon zéro, bornes du temps d'une compétence et du coût horaire, ADR-245), `core/src/value_report/` (bilan : périodes comparées à la précédente dans le fuseau de la plateforme, pas de l'évolution, chiffres tirés des issues, unités de cinq personnes actives au moins, nommées par leur chemin quand deux portent le même nom, « Autres » de cinq ou d'aucune, compétences les plus utilisées, par cinq personnes au moins dans celui de l'entreprise, ADR-246 ; mois dont le rapport mensuel part, le premier jour ouvré du suivant à 8 h, et noms des mois, `monthly.rs`, ADR-247), `core/src/working_days.rs` (jours ouvrés : du lundi au vendredi, hors jours fériés de France métropolitaine, Pâques calculé, ADR-247), `core/src/time_zone.rs` (fuseau de la plateforme : date donnée au modèle,
  jours des outils, début du mois d'un budget mensuel, ADR-207), `core/src/model_supply/` (formules de fourniture du modèle, bornes du plafond, du coefficient et des crédits, montant refacturé, montants en USD lus et écrits, quand la fourniture est épuisée et ce qui en est dit (`limits.rs`), ADR-208, parts du plafond ou du dernier versement qui alertent les administrateurs (`alerts.rs`), ADR-211), `core/src/skill_rules.rs` (ce qu'une compétence peut
  contenir, ADR-052), `core/src/skill_catalog/` (catalogue de compétences par métier : paquet lu de son `pack.json` et de ses fichiers Markdown, vérifié aux règles d'une compétence, paquets intégrés à la plateforme, ADR-233 ; catalogue entier, ceux de la plateforme puis ceux de l'exploitant, sans clé ni nom pris deux fois, `catalog.rs`, ADR-234 ; compétences tenues dont l'accueil suggère la demande, dans l'ordre du catalogue, deux au plus, `SkillCatalog::suggested`, ADR-236), `core/src/account_links/` (comptes que chacun relie :
  application Microsoft 365 ou client Google Workspace déclaré, permissions déléguées,
  identité qui prouve que le compte est le sien, `microsoft365.rs`, `google.rs` ; ce qui
  change d'un fournisseur à l'autre, `LinkKind`, `kind.rs`, ADR-116, ADR-121 ; compte avec lequel chacun autorise un serveur MCP, le sien ou non, `authorized.rs`, ADR-175), `core/src/skill_proposals.rs` (où va une compétence que
  l'agent propose, ADR-100), `core/src/skill_eval_cases.rs` (ce qu'un cas d'évaluation d'une
  compétence contient, ADR-103), `core/src/skill_evaluations.rs` (régression, bilan et
  confirmation à l'activation, ADR-104), `core/src/skill_quality.rs` (critères de qualité
  d'une version, ADR-106), `core/src/identity_providers/` (fournisseurs d'identité : émetteur de
  chaque type, domaines, ce que prouve un jeton ou une assertion SAML, nom d'un compte
  créé, enregistrement DNS qui prouve un domaine (`domain_proof.rs`), ADR-063, ADR-067,
  ADR-068, ADR-069), `core/src/schedule.rs` (heure d'une tâche planifiée, ADR-080), `core/src/retention.rs` (durées de rétention qu'une entreprise règle : sortes, bornes, durées de la plateforme, refus dits en français, ADR-195), `core/src/processing_register/` (registre des traitements d'une entreprise, tiré de ses réglages : traitements, destinataires, leur place et qui les a choisis, durées, mesures, ce qu'elle complète, ADR-217 ; ce que garde un connecteur ou une passerelle désactivés, compté, ADR-220, ADR-242 ; registre de l'exploitant, sous-traitant, tiré de celui de chaque entreprise, et coordonnées de son responsable (`processor.rs`, `controller.rs`), ADR-244, montrées dans le registre de l'entreprise et retirées de ce qu'elle complète, ADR-255), `core/src/account_erasure.rs` (quand un compte peut être effacé, refus dits en français, ADR-189), `core/src/second_factor/` (second facteur des comptes à mot de passe : codes TOTP de la RFC 6238 acceptés une fois, base32 et adresse `otpauth://` donnés à l'application, codes de secours et leur empreinte, ADR-200 ; ce que l'entreprise exige de qui et les permissions qui font un administrateur, `requirement.rs`, ADR-201), `core/src/scim/` (SCIM 2.0 : filtres acceptés, ce qu'un compte envoyé par le fournisseur d'identité peut contenir et ce qui en est gardé, ce qu'un remplacement ou les opérations d'un patch changent, `changes.rs`, ADR-183 ; groupes envoyés par le fournisseur : nom, membres, filtres, remplacement et patch comme Entra ID et Okta les envoient, `group.rs`, `group_changes.rs`, ADR-258),
  `core/src/conversation_summary.rs` (messages d'une conversation repliés dans son
  résumé, et quand, ADR-145 ; passes enchaînées et messages laissés hors de
  l'historique, ADR-149),
  `core/src/knowledge_shares/` (connaissances d'une unité partagées avec une autre :
  unités lues par chacun et sensibilité, ce qu'un partage peut dire, `rules.rs`,
  ADR-143),
  `core/src/documents/` (documents déposés : types reconnus, nom et titre, limites,
  refus, découpage en passages, qui lit et dépose où (`spaces.rs`), ADR-095 ; type et
  confidentialité classés par le service de décision, niveau retenu au seuil, relevé ou
  proposé, et qui règle les étiquettes (`labels.rs`), ADR-213, D4),
  `core/src/attachments/` (fichiers et photos joints à un message : type lu de
  l'extension et confirmé par les premiers octets, taille d'une image lue de son en-tête
  sans la décoder, limites, refus, texte d'un document, part du contexte d'une demande de
  chaque document et de chaque image, le message le plus récent d'abord (`allotment.rs`),
  ADR-262),
  `core/src/demo/` (entreprise fictive par thème), `core/src/gateways/` (passerelles de
  conversation : application Slack déclarée, signature de ses événements, messages
  pris, preuve qu'un utilisateur Slack est la personne d'un compte, ADR-125 ; texte
  écrit dans Slack en son balisage et message lu en texte simple, `mrkdwn.rs`, ADR-127 ;
  boutons de validation et bouton pressé, `interactions.rs`, ADR-129 ; pression d'un
  bouton lue une fois, `press.rs`, question du temps gagné et ses cinq boutons dans un
  message à part, `time_saved.rs`, ADR-251 ; permissions du
  jeton lues, manquantes et en plus, `scopes.rs`, ADR-132 ; bot Telegram : jeton,
  secret du webhook, mise à jour lue, code de liaison, `telegram/`, ADR-133, commandes
  du bot (`command.rs`, communes à Telegram et Teams, ADR-140) et réponse écrite dans
  le HTML de Telegram, ADR-135, boutons de validation et
  bouton pressé (`buttons.rs`, `press.rs`), ADR-136, actions montrées sous un message,
  autant qu'il en tient (`shown.rs`), ADR-136, ADR-137, question du temps gagné et ses
  cinq boutons (`time_saved.rs`), ADR-251 ; motifs Markdown lus par chaque
  service et texte trop long coupé, `markdown.rs` ; actions validées hors de
  l'application, où en est chacune et pourquoi elle attend, `validation.rs`, ADR-129, ADR-136, ADR-147, ADR-252 ; bot Teams : déclaration, jeton du
  Bot Framework vérifié (`token.rs`), activité lue, services Teams de Microsoft, preuve
  d'une personne, texte en Markdown, `teams/`, ADR-138 ; réponse de l'agent écrite dans
  le Markdown de Teams, `teams/markdown.rs`, ADR-140 ; carte des actions à valider, en
  texte simple, et bouton pressé lu, `teams/card.rs`, ADR-141 ; carte de la question du
  temps gagné et ses cinq boutons, `teams/time_saved.rs`, réponse et demande d'un bouton
  du temps gagné lues comme la plateforme les écrit, communes à Telegram et Teams,
  `time_saved.rs`, ADR-251).
- `db/migrations/` (SQL numéroté, source de vérité du schéma),
  `db/src/repositories/` (un fichier par entité ; fichiers joints à un message, non
  envoyés comptés et retirés, leurs octets comptés par entreprise, envoyés avec lui à leur place, relus pour un run, le verdict de la détection gardé :
  `message_attachments.rs`, ceux jamais envoyés supprimés par la rétention, ADR-262 ; connecteurs ajoutés du catalogue d'applications, marqués de leur application : `catalog_connectors.rs`, ADR-248 ; résumé d'une conversation et messages
  qu'il ne couvre pas : `conversation_summaries.rs`, ADR-145, son texte effacé par la rétention jamais replié (`FoldedFrom`), ADR-256 ; la mémoire : `memory.rs`, recherche
  hybride `memory_search.rs`, vecteurs `memory_embeddings.rs`, ADR-074 ; journal d'audit
  chaîné : entrées à sceller, dernière place, sceaux posés, entrées relues dans l'ordre de
  la chaîne, son début une fois ses plus vieilles places supprimées, et leur suppression
  par le processus qui en a vérifié les sceaux : `audit_chain.rs`, ADR-178, ADR-198 ; jetons que d'autres systèmes détiennent de
  l'entreprise, une table par sorte (export du journal vers son SIEM, ADR-181, SCIM,
  ADR-183) : `bearer_tokens.rs` ; comptes tels que SCIM les lit et les crée, et
  l'identifiant que leur donne le fournisseur, et ceux que SCIM voit, seuls membres possibles d'un groupe : `scim_users.rs`, ADR-183 ; groupes reçus par SCIM et leurs membres : `scim_groups.rs`, ADR-258, et le rôle qu'un groupe donne, une habilitation par membre, partie avec lui : `scim_group_roles.rs`, ADR-259, et ses membres lus par l'administration avec les rôles que chacun tient par lui, ADR-260 ; fenêtres des
  limites d'authentification partagées : `rate_limits.rs`, ADR-088 ; issue de chaque demande, écrite par un déclencheur à la fin de son run, et réponse de la personne : `request_outcomes.rs`, ADR-245 ; issues comptées par jour, unité et compétence, personnes d'une demande traitée par unité et par compétence, coût payé par jour, noms : `value_report.rs`, ADR-246, et dernier mois dont le rapport mensuel est parti, par entreprise, entreprises qui l'attendent : `value_report_mailings.rs`, ADR-247 ; escalade de modèle de l'entreprise et ce que ses mécanismes ont dépensé, lu par rôle : `model_escalation.rs`, ADR-207 ; formule de fourniture du modèle, registre des crédits en ajout seul et consommation sur la clé de l'exploitant, écrits par le seul rôle propriétaire : `model_supply.rs`, ADR-208, moteur et usages du service de décision : `decision_settings.rs`, ADR-213, et alertes envoyées aux administrateurs, entreprises que la passe lit : `supply_alerts.rs`, ADR-211 ; rétention appliquée à toutes les entreprises, sessions, mémoires et conversations inactives, ce que les conversations actives tiennent d'avant la durée (ADR-256), et consommation de plus de cinq ans : `retention.rs`, ADR-185, ADR-186, ADR-197, selon les durées de chaque entreprise, lues avec ce que la purge applique : `retention_durations.rs`, ADR-195 ; compte effacé, ses liens comptés sous verrou, et sa suppression : `account_erasure.rs`, ADR-189 ; second facteur d'un compte, secret scellé, dernier pas accepté, refus de suite et codes de secours, et comptes qui en ont un actif : `second_factors.rs`, et connexions qui l'attendent, lues avant toute session, terminées à sa réinitialisation : `login_challenges.rs`, ADR-200, ADR-202 ; second facteur exigé par l'entreprise : `second_factor_settings.rs`, ADR-201 ; réglage de l'entreprise lu et écrit par sa clé dans `tenants.settings`, dont son niveau d'autonomie : `tenant_settings.rs`, ADR-240 ; coordonnées du responsable de chaque entreprise, écrites par l'exploitant pour son registre de sous-traitant : `controller_contacts.rs`, ADR-244 ; avis à l'auteur
  d'une tâche planifiée ou d'une mission dont le run attend sa validation :
  `author_notices.rs`, ADR-082, ADR-091, et d'un déclencheur, ADR-111 ; missions terminées à annoncer :
  `mission_end_notices.rs`, ADR-091 ; documents déposés, leur fichier et leurs passages,
  lus là où le filtre du lecteur atteint : `documents.rs`, ADR-095, et remplacés par une
  nouvelle version de leur fichier : `document_versions.rs`, ADR-150, leur classement
  attendu, leur niveau relevé, leurs propositions et leurs étiquettes réglées :
  `document_labels.rs`, ADR-213, D4 ; passages cherchés
  par les mots et par le sens et lus dans l'ordre : `document_search.rs`, leurs vecteurs :
  `document_embeddings.rs`, ADR-096 ; runs des sous-agents, ouverts sous leur parent :
  `sub_runs.rs`, ADR-098 ; compétences proposées par l'agent : `skill_proposals.rs`,
  ADR-100, et leur annonce aux administrateurs : `skill_proposal_notices.rs`, ADR-102 ;
  cas d'évaluation des compétences : `skill_eval_cases.rs`, ADR-103, compétences de l'entreprise telles que le catalogue les lit, marque d'une compétence ajoutée du catalogue et version du catalogue prise par chacune, et celles, actives, dont l'accueil suggère la demande : `skill_catalog.rs`, ADR-233, ADR-235, ADR-236, et leurs
  évaluations : `skill_evaluations.rs`, ADR-104, ce qu'elles ont coûté jour par jour et
  leur limite : `evaluation_spending.rs`, `evaluation_settings.rs`, ADR-154 ; comptes reliés par chacun et leur
  jeton de renouvellement scellé, pris avec lui quand la plateforme les laisse : `account_links.rs`, ADR-116, ADR-194 ; compte de chacun à la messagerie standard, mot de passe scellé : `mail_accounts.rs`, ADR-205 ; autorisation OAuth d'un
  serveur MCP et ses jetons scellés : `connector_authorizations.rs`, et son renouvellement, réservé par un processus, la raison d'un échec gardée : `connector_renewals.rs`, ADR-171 ; celle que chacun donne pour
  soi : `connector_person_authorizations.rs`, et son renouvellement : `connector_person_renewals.rs`, ADR-174 ; partages de
  connaissances entre unités :
  `knowledge_shares.rs`, ADR-143 ; politiques d'autorisation proposées et décidées :
  `policy_proposals.rs`, ADR-168, et leur annonce aux autres administrateurs :
  `policy_proposal_notices.rs`, ADR-170 ; comptes qui pourraient administrer une
  permission : `administrators.rs` ; passerelles et
  événements pris : `gateways.rs`, identités reliées et conversation Teams où le bot a
  vu chacun en dernier : `gateway_identities.rs`, ADR-125, ADR-142 ; fils Slack des conversations, et conversation privée avec le bot Telegram
  ou personnelle avec le bot Teams, une ouverte à la fois, comptés pour le registre d’une passerelle désactivée (ADR-242) : `gateway_threads.rs`,
  réponses écrites, si la demande prend la question du temps gagné, et la carte Teams
  de cette question, lue pour la demande qu'elle pose : `gateway_replies.rs`, ADR-127,
  ADR-135, ADR-140, ADR-251 ; cartes écrites
  dans Teams, d'une pause ou d'un avis au responsable, et les demandes qu'elles montrent,
  et de même les messages Telegram à boutons : `gateway_cards.rs`, ADR-141, ADR-142,
  ADR-148 ; demandes annoncées au responsable, une fois
  par passerelle : `gateway_approval_notices.rs`, ADR-130, ADR-137, ADR-142 ; codes de liaison
  Telegram :
  `gateway_link_codes.rs`, ADR-133),
  `db/src/notifications.rs` (canaux PostgreSQL des événements des runs, de la file et des
  invalidations, ADR-084, ADR-085), `db/src/sweep_lock.rs` (verrou d'un balayage qui ne
  tourne que dans un processus à la fois, ADR-086), `db/src/seed/` (organisation,
  connecteurs, mémoires, documents, compétences de démonstration), `db/src/testing.rs` (base
  de test copiée d'un modèle migré et peuplé une fois, refait quand ses sources changent,
  `testing/template.rs`, sa clé tirée par `db/build.rs`, ADR-263).
- `agent/src/decision/` (service de décision : questions typées `noul`, `choice` et `score` sur un état borné champ par champ (`question.rs`), réponses vérifiées (`answer.rs`), moteurs Jev de TypeSafe (`jev.rs`, `jev_wire.rs`) et modèle principal en JSON strict (`main_model.rs`), l'un après l'autre dans leur délai, jamais d'erreur mais une issue « échouée », chaque appel compté (`service.rs`), usages, modes et seuils (`usage.rs`), décisions qu'un run peut demander (`run.rs`), données sensibles d'une mémoire ou d'une leçon (`memory_guard.rs`, D3), type et confidentialité d'un document déposé sur son titre et ses trois premières pages (`document_labels.rs`, D4), signaux d'une action qui agit sur l'outil, l'action, ses paramètres et le domaine de la personne (`action_guard.rs`, D5), instructions destinées à l'IA dans le début d'un contenu externe (`injection.rs`, D6), ADR-213),
  `agent/src/llm/<fournisseur>/`, `agent/src/llm/escalation.rs` (ce qu'une entreprise peut
  choisir comme escalade de modèle : modèle de son fournisseur propre, budget mensuel en USD,
  escalades par run, mécanismes livrés, règles du routeur par sorte de run (`escalation/routes.rs`), ADR-207), `agent/src/llm/presets.rs` (niveaux du modèle « Économique », « Équilibré », « Qualité » d'Anthropic, lus des réglages qu'ils reproduisent exactement, sinon « Personnalisé », jamais enregistrés, ADR-230), `agent/src/llm/advisor.rs` (advisor d'Anthropic : paires de modèles qu'Anthropic accepte, table datée, ce qui l'offre et l'outil donné à un run, ADR-207 ; son outil serveur, ses bêtas et ses consultations lues : `llm/anthropic/advisor.rs`), `agent/src/llm/pricing.rs` (prix datés,
  palier de Claude Haiku 5.5 ; prix que l'exploitant donne aux autres modèles, `MIMORYA_MODEL_PRICES`, `operator_prices.rs`, ADR-243), rôle de chaque appel (`ModelRole`, `router.rs`), `agent/src/llm/embedding/` (modèles d'embeddings de la
  mémoire sémantique, ADR-074), `agent/src/runtime/` (boucle, appels modèle, appels
  d'outils, revue de réponse, reprise après un arrêt du service, leçon tirée d'un run
  (`lesson.rs`, ADR-076), résumé des messages anciens d'une conversation
  (`conversation_summary.rs`, ADR-145), point d'étape d'une mission dont le budget est atteint
  (`handoff.rs`, ADR-089), revue d'une réponse candidate (`final_answer.rs`), modèle d'escalade appel par appel, après un échec du contrôle ou quand une compétence chargée le demande, ses bornes et son état dans le point de reprise (`escalation.rs`, ADR-207), modèle de départ décidé par le routeur, règle de l'entreprise ou classement de la demande en JSON strict (`routing.rs`, ADR-207), advisor d'Anthropic décidé au premier appel du run et gardé inchangé, retiré pour de bon à une borne, jamais tant qu'une consultation reste à faire (tour en pause, conseiller appelé à côté d'outils), chaque consultation comptée comme une escalade (`advisor.rs`, ADR-207), fourniture de l'exploitant demandée avant chaque appel, le run arrêté au-delà (`supply.rs`, ADR-208), classement du routeur demandé d'abord au service de décision, son choix compté dans le run (`decided_routing.rs`, ADR-213, D1), compétences listées au départ d'un run choisies par le service de décision, toutes sur un doute (`skill_choice.rs`, ADR-213, D2), garde-fou des actions, port demandé avant qu'une action qui agit parte ou soit mise en validation, qui ne peut qu'ajouter (`action_guard.rs`, `tool_calls/guard.rs`, ADR-213, D5), détection des instructions dans le résultat d'un outil qui rapporte un contenu externe, run devenu suspect et ses actions suivantes en validation (`content_screen.rs`, `tool_calls/screen.rs`, ADR-213, D6), run parti suspect d'un tour ou d'une étape précédente de sa conversation, la raison disant d'où (`earlier_suspect` du point de reprise, ADR-257), fichiers joints à un message donnés au modèle avant les mots de la personne, dans l'enveloppe `<pieces_jointes>`, une image à côté du texte, par son identifiant (`LlmImage`, `llm/types.rs`), son contenu jamais dans un point de reprise, une leçon ne relisant que leurs noms (`attachments.rs`, ADR-262), documents joints à la demande et aux messages qu'elle rejoue lus par la détection des instructions au départ du run, cinq à la fois, sauf ceux dont elle a déjà décidé, ceux des messages rejoués seulement quand elle est active, le run parti suspect s'il en est dit un (`joined_screen.rs`, ADR-262, D6), ports, dont les documents lus par un run
  (`document_store.rs`, ADR-096), sous-agents : profils, consignes, run enfant et
  sa part du budget (`delegation/`), délégations d'une étape en parallèle
  (`tool_calls/delegated.rs`), ADR-098),
  `agent/src/tools/` (registre, PEP,
  `platform/` : mémoire, documents (`document_tools.rs`, ADR-096, leur type et une recherche limitée à un type, ADR-254), compétences et leurs
  propositions (`skill_propose_tool.rs`, ADR-100), délégation (`delegate_tool.rs`,
  ADR-098), manuel de la plateforme, sommaire, page ou section (`manual_tool.rs`,
  ADR-241)),
  `agent/src/testing/` (fonctionnalité `testing`).
- `connectors/src/demo_interventions/` (données, planning, accès, `tools/` un fichier
  par outil), `connectors/src/mcp/` (dont le risque que déclare un serveur de chaque outil, proposé à l'administrateur pour une application du catalogue seulement, `annotations.rs`, ADR-250, son client HTTP, qui lit les réponses des
  serveurs dans leurs bornes, `http/`, ADR-161, et le ping qui suit un appel échoué
  sans réponse du serveur, la session dite perdue s'il n'y répond pas, et sa fin datée,
  `liveness.rs`, ADR-164, ADR-165, et les règles de son autorisation OAuth : refus lu,
  ressource protégée, serveur d'autorisation, portées, la découverte qui les suit,
  la déclaration qu'en garde l'administrateur, dont qui autorise, l'entreprise ou chacun (ADR-174), le départ du navigateur et l'échange du
  code, et le renouvellement des jetons, `oauth/`, ADR-171, et leur révocation, `oauth/revocation.rs`, ADR-172, et le client que la plateforme y enregistre elle-même, `oauth/registration.rs`, ADR-173, et la session retirée
  avant l'échéance du jeton de son autorisation, `expiry.rs`, ADR-171),
  `connectors/src/bin/mcp_demo_docs.rs`, `connectors/src/catalog/` (catalogue d'applications : fiches de `connectors.json`, ce que chacune atteint et comment elle s'autorise, enregistrement de la plateforme, client saisi ou jeton, vérifiées aux règles d'une saisie à la main, ni clé ni préfixe pris deux fois, ADR-248),
  `connectors/src/outbound/` (ce que partagent les serveurs MCP et les API REST d'une
  entreprise : réseau, préfixe, jeton, masquage, échecs, ADR-025, ADR-112 ; mandataire
  de l'exploitant, `proxy.rs`, ADR-162 ; connexion hors HTTP aux serveurs de messagerie d'une entreprise, aux mêmes règles (`tcp.rs`), chiffrée par TLS (`tls.rs`) et passant par le mandataire (`tunnel.rs`), ce qu'elle lit borné (`bounded.rs`), ADR-205),
  `connectors/src/standard_mail/` (messagerie standard déclarée par l'entreprise, une par entreprise, sans secret, et noms de ses outils, `declaration.rs`, son type de connecteur, `connector.rs`, serveurs de messagerie d'une entreprise, IMAP et SMTP, `servers.rs`, compte d'une personne, son mot de passe jamais écrit, `login.rs`, connexion IMAP en TLS implicite, `imap.rs`, et SMTP en TLS implicite ou STARTTLS exigé, `smtp.rs`, STARTTLS dit par la plateforme octet par octet, `starttls.rs`, connexion donnée à lettre, `wire.rs`, littéraux IMAP annoncés au-delà du budget refusés avant toute réservation et réponses illisibles refusées, lues par l'analyseur même d'async-imap, `literals.rs`, et ses outils, `mail_search` et `mail_read`, qui lisent la boîte de la personne servie : sa session IMAP, son compte ouvert pour l'appel (`tools/person.rs`), dossiers examinés et noms des e-mails (`tools/folders.rs`), mots cherchés (`tools/criteria.rs`), e-mails lus par mail-parser (`tools/message.rs`), et `mail_send`, qui envoie depuis elle ce qu'elle valide (`tools/send.rs`), son expéditeur, son texte et son enveloppe (`tools/outgoing.rs`), remis au serveur SMTP, ce qu'on sait d'un échec dit, rien parti ou peut-être parti (`tools/submission.rs`), et `mail_calendar_events`, les rendez-vous de ses agendas (`tools/agenda/`, ce qu'en dit chacun : `tools/agenda/shown.rs`), lus sur l'agenda CalDAV déclaré : requêtes en HTTPS au seul serveur déclaré (`caldav/client.rs`), agendas de la personne (`caldav/agendas.rs`), rendez-vous d'une période (`caldav/report.rs`), réponses lues sans entité (`caldav/xml.rs`), iCalendar lu par la plateforme (`caldav/ical.rs`), début, fin et durée d'un rendez-vous (`caldav/time.rs`), compte vérifié à la liaison (`check_caldav`), et `mail_calendar_event_create`, un rendez-vous validé créé dans l'agenda par défaut de la personne (RFC 6638, `caldav/default.rs`), sinon le premier qu'elle possède (RFC 3744), sinon le premier où le compte peut écrire (`tools/agenda_create.rs`), son principal interrogé une seule fois pour ce qu'il faut en lire (`caldav/principal.rs`) : iCalendar écrit par la plateforme (`caldav/write.rs`), invitations envoyées par le serveur lui-même, organisateur parmi ses adresses, objet déposé sans en écraser un autre (`caldav/create.rs`), ADR-205),
  `connectors/src/rest/` (API REST décrites par l'entreprise : déclaration et ses
  règles, requête, réponse bornée, outil d'une opération, ADR-112 ; opérations lues
  d'une description OpenAPI, `openapi/`, ADR-114), `connectors/src/microsoft365/`
  (application Microsoft 365 d'une entreprise, ADR-116 ; ses outils, e-mails et agenda de
  la personne servie lus par un Graph borné, ADR-117 ; e-mail envoyé et rendez-vous créé
  tels que validés, ADR-119), `connectors/src/google_workspace/` (client OAuth Google
  Workspace d'une entreprise, ADR-121 ; ses outils, Gmail et agenda de la personne servie,
  texte d'un e-mail lu de son MIME (`mime.rs`), ADR-122 ; e-mail envoyé, son message écrit
  par la plateforme (`outgoing.rs`), et rendez-vous créé tels que validés, ADR-123),
  `connectors/src/delegated/` (ce que partagent les outils d'un compte relié : client
  borné du fournisseur, jeton de la personne et refus dits en français, champs gardés,
  ADR-117, ADR-122 ; e-mail et rendez-vous écrits en son nom, ce qu'ils envoient ne
  cachant rien (`compose.rs`, `new_mail.rs`, `new_event.rs`), ADR-119, ADR-123 ; texte d'un e-mail écrit par la plateforme, commun à Gmail et à la messagerie standard (`message_text.rs`), ADR-205),
  `connectors/src/slack/` (API Web de Slack telle que la passerelle d'une entreprise
  l'atteint, ADR-125), `connectors/src/telegram/` (API des bots de Telegram, son jeton
  jamais écrit, ADR-133), `connectors/src/teams/` (Microsoft tel qu'un bot Teams
  l'atteint : jeton d'Entra gardé pour son secret, clés du Bot Framework gardées un
  jour, service Teams d'une activité, ADR-138 ; carte écrite puis réécrite, `cards.rs`,
  ADR-141), `connectors/src/testing/`
  (serveurs simulés des tests : MCP, dont des réponses sans fin (`endless.rs`) et un
  serveur lent qui compte les pings qu'il voit (`slow.rs`), et un serveur protégé par
  OAuth avec son serveur d'autorisation, hostile à volonté, qui enregistre des clients (`oauth/`, ADR-171, ADR-173), fournisseur OpenID Connect quand un test y connecte quelqu'un (`oauth/openid.rs`, ADR-175), ses métadonnées retenues jusqu'à ce que le test les laisse passer (`oauth/metadata_endpoint.rs`), et sa configuration OpenID de même, mandataire
  HTTP qui note où il va (`proxy.rs`), API REST, Microsoft Graph, Gmail et agenda Google,
  Slack, qui signe les événements comme lui, Telegram, Microsoft pour Teams, qui signe
  les activités avec une clé de test, autorité de certificats des tests et serveur qui parle TLS, mandataire joint en TLS, `tls.rs`, serveurs IMAP et SMTP simulés en TLS, en STARTTLS ou en clair, qui notent ce qu'ils entendent sans les mots de passe, et peuvent se taire, répondre sans fin, glisser des réponses en clair ou recopier un mot de passe refusé, retenir sa réponse à un compte, `mail/`, Jev de TypeSafe, qui n'ouvre qu'à sa clé de test et peut se taire, être surchargé ou répondre illisiblement, `jev.rs`, ADR-213, e-mails que le serveur SMTP simulé prend, refuse ou laisse sans réponse, `mail/delivery.rs`, et ce qu'il fait au lieu de répondre à une commande, partir, se taire ou répondre longuement, `mail/instead.rs`, agenda CalDAV simulé en HTTPS, hostile à volonté, `mail/caldav/`, ce qu'il répond (`answers.rs`), rendez-vous qu'on y crée et invitations qu'il envoie ou non (`objects.rs`), servi par un serveur HTTPS des tests, `https.rs`, dossiers d'un serveur IMAP simulé, recherchés et lus, `mail/mailbox.rs`, ADR-205).
- `api/src/plugins/` (contexte de requête, limitation de débit (globale par processus ;
  d'authentification partagée par PostgreSQL, clés en HMAC sous une clé dérivée de la clé maître, `shared_limit.rs`, ADR-088, ADR-152), CSRF (sauf la réception
  des réponses SAML, ADR-068, l'envoi à un déclencheur, ADR-109, les événements de
  Slack, ADR-125, les mises à jour de Telegram, ADR-133, les activités du Bot
  Framework, ADR-138, et les requêtes SCIM, tout leur préfixe, ADR-183), session,
  en-têtes de sécurité, audit des modifications d'administration refusées, sur une ressource introuvable ou envoyant un identifiant inconnu,
  maintenance périodique : runs bloqués, liens expirés, absences terminées, demandes de
  validation échues et relances avant échéance, ADR-061, ADR-062, cartes des avis Teams
  oubliées, ADR-142, propositions de politiques décidées ou expirées, ADR-168, journal d'audit
  scellé, ADR-178 ; rétention appliquée chaque heure, `retention.rs`, sa boucle par lots `retention_batches.rs`, ADR-185, ADR-186, ADR-197, ADR-198, ADR-256 ; indexation de la
  mémoire et des passages des documents en arrière-plan, `memory_indexing.rs`, ADR-074,
  ADR-096 ; classement des documents déposés en arrière-plan, `document_labels.rs`,
  ADR-213, D4 ; tâches planifiées lancées
  chaque minute, `scheduled_tasks.rs`, ADR-080 ; fin des missions annoncée à leur
  auteur, ADR-091, propositions de compétences à leurs administrateurs, ADR-102, et
  autorisations proposées aux autres administrateurs des politiques, ADR-170 ;
  évaluations des compétences jouées, ADR-104 ; baux des runs renouvelés et runs au
  bail expiré repris, `run_leases.rs`, ADR-083 ; événements des autres processus écoutés
  et fragments de texte envoyés, `run_event_relay.rs`, ADR-084 ; runs en file réservés
  par le worker, `run_queue.rs`, ADR-085 ; tâches de fond lancées selon le rôle du
  processus, `MIMORYA_ROLE`, et arrêtées dans l'ordre, dans `app/background.rs` (`Background`), ADR-085 ; réponses écrites
  dans Slack, dans Telegram et dans Teams toutes les trois secondes, et demandes
  annoncées aux responsables, `gateway_replies.rs`, ADR-127, ADR-130, ADR-135, ADR-137,
  ADR-140),
  `api/src/routes/` (un module par ressource, `admin/` ; accueil des conversations, demandes des compétences actives ajoutées du catalogue, `welcome.rs`, ADR-236), `api/src/contract/` (réponses
  et corps de requêtes typés, un fichier par ressource, dont sont générés les types
  TypeScript, ADR-036, ADR-039),
  `api/src/services/admin/` (fourniture du modèle telle que l'entreprise la lit, formule, plafond ou crédit, versements, où vont ses runs, sans le coût réel ni le coefficient (`model_supply.rs`, ADR-210), registre des traitements tiré de ses réglages à chaque lecture, `compliance:read` (`processing_register/`, ADR-217), durées de rétention de l'entreprise, un raccourcissement attendant une semaine, un changement nommant la version lue (`retention.rs`, ADR-195, ADR-196), comptes, ce qu'un compte désactivé perd aussitôt, par l'administration ou par SCIM (`account_access.rs`, ADR-183), son effacement (`account_erasure.rs`, ADR-189), et absence d'un collaborateur empêché
  (`absences.rs`, ADR-078), niveau d'autonomie de l'entreprise, sous `policy:manage`, audité avec le précédent (`autonomy.rs`, ADR-240), temps gagné par une compétence (`skill_time.rs`) et coût horaire moyen (`hourly_cost.rs`), audités avec le précédent, ADR-245, bilan de l'entreprise sous `value:read` et celui de chacun, ses chiffres tirés par le domaine (`services/value_report/`, routes `routes/value_report.rs`, ADR-246), et son rapport mensuel envoyé chaque premier jour ouvré du mois à qui l'a demandé et détient `value:read`, une fois par entreprise, tracé sans l'adresse (`services/value_report/monthly/`, son texte : `mail.rs`, ADR-247), organisation, habilitations, connecteurs : ce que
  l'administration change de chacun (`connector_config.rs`), OAuth déclaré sur un serveur
  MCP (`connector_oauth.rs`, sa configuration gardée : `mcp_config.rs`, ADR-171 ; version de ce qu'un administrateur en voit, déclaration, secret écrit et autorisations (celles des personnes par leur date, jamais par qui), que nomme une déclaration pour ne remplacer que cela : `oauth_version.rs`, ADR-176 ; client saisi ou enregistré par la plateforme : `oauth_client.rs`, ADR-173) et son
  autorisation, départ, retour et jetons scellés (`connector_authorization/`), révoqués chez le serveur quand l'administration les laisse, ceux de l'entreprise et ceux des personnes (`connector_authorization/revocation/`, ADR-172, ADR-174), autorisation d'un serveur par chacun pour soi, son retour à la même adresse, sa liste et son retrait (`connector_authorization/person.rs`, `person_finish.rs`, ce que partagent les deux retours : `returned.rs`, routes `account_connector_authorizations.rs`, ADR-174), identité de qui l'autorise prouvée par le jeton d'identité au retour (`connector_authorization/identity.rs`), option déclarée, serveur lu comme fournisseur OpenID Connect et option changée pendant une déclaration (`connector_identity.rs`, ADR-175), test d'un connecteur, d'un serveur que chacun autorise avec l'autorisation de l'administrateur (`connector_test.rs`, ADR-174), qui l'autorise, l'entreprise ou chacun, changé sur place (`connector_oauth_holder.rs`, ADR-174), seules
  les politiques changées
  tracées (`policy_changes.rs`, ADR-160) et API REST ajoutées
  (`rest_connectors.rs`, ADR-112, opérations lues d'une description OpenAPI, ADR-114),
  partages de connaissances entre unités (`knowledge_shares.rs`, ADR-143), politiques
  d'accès vérifiées avant d'être écrites (`policy_checks.rs`), refus écrits directement
  (`policies.rs`, ADR-022) et autorisations proposées par un administrateur, approuvées par
  un autre (`policy_proposals/`, ADR-168),
  compétences, compétence du catalogue ajoutée active avec ses cas (`skill_catalog.rs`, ADR-233) et sa nouvelle version du catalogue préparée en brouillon, les cas manquants ajoutés (`skill_catalog_updates.rs`, ADR-235), rejet des propositions de l'agent (`skill_proposals.rs`, ADR-100), cas d'évaluation
  (`skill_eval_cases.rs`, ADR-103) et évaluation demandée (`skill_evaluations.rs`,
  ADR-104), sous verrou par entreprise ; application Microsoft 365 déclarée,
  `microsoft365.rs`, ADR-116, et client Google Workspace, `google_workspace.rs`, ADR-121, déclarés, comme la messagerie standard, une fois par entreprise par `link_applications.rs` (`declare_once`) ; messagerie standard déclarée et ses serveurs changés un à un, un compte relié retiré quand un serveur change d'hôte, jamais plus que l'administrateur n'en accepte, `mail_server.rs`, ADR-205 ; connecteurs que l'administration ajoute : lesquels elle supprime, préfixes de leurs outils, `added_connectors.rs` ; application du catalogue ajoutée en un clic, ce qui est saisi vérifié avant tout ajout, son OAuth déclaré comme le dit sa fiche, `connector_catalog.rs`, routes `routes/admin/connector_catalog.rs`, ADR-248), `api/src/services/account.rs` (son propre compte), `api/src/services/installation/` et `api/src/bin/admin/check.rs` (vérification de l'installation, `mimorya-admin check-install` : base et migrations comparées à celles de la version par `system_applied_migrations()`, `db/src/repositories/installation.rs`, clé maître, domaine et certificat, relais SMTP et e-mail d'essai, archive des WAL, workers à l'écoute, marque, modèle de la plateforme appelé sur demande seulement, chaque point dit en français, ADR-223), `api/src/config/brand.rs` et `api/src/services/brand/` (marque de l'installation lue au démarrage, dossier `MIMORYA_BRAND_DIR`, servie sans session par `routes/brand.rs`, ses images sous leur propre politique, ADR-222), `api/src/services/skill_packs/` (paquets de compétences de l'exploitant lus au démarrage du processus qui sert l'API, dossier `MIMORYA_SKILL_PACKS_DIR`, un refus empêchant le démarrage, ADR-234), `api/src/services/operator_applications/` (applications de l'exploitant ajoutées au catalogue d'applications, un fichier `<clé>.json` par application dans le dossier `MIMORYA_CONNECTOR_CATALOG_DIR`, lues au démarrage du processus qui sert l'API, un refus empêchant le démarrage, ADR-249), `api/src/services/local_files.rs` (fichier d'un dossier de l'hôte lu dans son poids, noms visibles d'un dossier, communs à la marque et aux paquets), `api/src/services/second_factor/` (second facteur des comptes à mot de passe : le sien depuis « Mon compte » (`own.rs`), QR code de l'enrôlement dessiné en SVG (`qr_code.rs`, ADR-203), code vérifié une fois, refus comptés et tracés (`proof.rs`), secret scellé et codes de secours (`secret.rs`), connexion qui l'attend après le mot de passe, un mot de passe oublié ou une invitation, son cookie (`challenge.rs`), routes `routes/second_factor.rs` et, à la connexion, `routes/second_factor_sign_in.rs`, refus limités par compte (`second_factor_failures`), ADR-200 ; ce que l'entreprise exige de qui (`requirement.rs`), étapes d'un enrôlement (`activation.rs`) et enrôlement exigé à la connexion (`sign_in_enrolment.rs`), politique réglée par `services/admin/second_factor_policy.rs`, ADR-201 ; second facteur d'un autre compte réinitialisé par un administrateur, ses sessions fermées, `services/admin/second_factor_reset.rs`, ADR-202), `api/src/services/personal_export/` (export par chacun de ses propres données, lues sur un même instantané (`reading.rs`) par `db/src/repositories/personal_data.rs`, `personal_content.rs`, `personal_access.rs` (sessions, connexions, SCIM) et `personal_activity.rs` (runs, appels d'outils, validations, décisions, livrables, consommation), envoyées par un corps qui tient sa place jusqu'au bout, un envoi qui n'avance plus arrêté (`file.rs`, ADR-188), contrat `contract/personal_export/`, ADR-187), `api/src/services/places.rs` (places d'un travail lourd, quelques-unes par processus, une par entreprise ou par personne, ADR-180, ADR-187), `api/src/services/listing.rs` (listes qui ne montrent que leurs entrées les plus récentes : une de plus lue, la coupe dite par `cutAt`, décidée sur ce que le lecteur voit, page après page (`ShownPages`), ADR-238), `api/src/services/permission_catalog.rs` (catalogue des permissions, et celui que montrent les écrans d'une entreprise : celles des types de connecteur qu'elle a ou qu'elle nomme encore, lues par `db/src/repositories/permission_uses.rs`, ADR-239),
  `api/src/services/account_links/` (comptes que chacun relie : application du
  connecteur, Microsoft 365 ou Google Workspace (`application.rs`, ADR-121), départ vers
  le fournisseur, tentative scellée, retour vérifié, jeton scellé, liste et retrait,
  ADR-116 ; jeton
  d'accès de la personne servie lu (`access.rs`), renouvelé avec rotation et liaison
  révoquée retirée (`renewal.rs`), gardé (`tokens.rs`), ADR-117 ; accord révoqué chez
  Google quand la plateforme laisse la liaison : liaisons prises dans leur transaction,
  point de révocation lu dans la déclaration de Google (`revocation/endpoint.rs`),
  envoi par une tâche à part, rien pour une liaison refaite au même compte, et l'accord
  d'un retour refusé une fois son code échangé (`revocation/sending.rs`), ADR-194),
  `api/src/services/gateways/` (passerelles de conversation : événements de Slack reçus
  sur leur signature (`events.rs`), lien de liaison offert dans Slack et confirmé dans
  la session de la personne (`link.rs`), identités listées et retirées
  (`identities.rs`), ADR-125 ; message d'une personne reliée répondu dans une
  conversation tenue dans son fil (`conversations.rs`), fin ou pause des runs écrite
  dans le fil (`replies/`, un module par service, `reply_text.rs`), ADR-127, et si la
  réponse pose la question du temps gagné (`replies/time_saved.rs`), ADR-251 ; action validée ou refusée par
  son bouton dans le fil (`choices.rs`), qui peut agir, pour un message comme pour un
  bouton (`person.rs`), ADR-129 ; réponse au temps gagné enregistrée comme celle de la
  personne, commune aux services, et donnée dans Slack par son bouton sous la réponse,
  ou dans Teams sur la carte de la question de cette demande (`time_saved/`), ADR-251 ; demandes qui attendent un responsable annoncées par
  message direct (`approver_notices/`, un module par service, mots communs aux
  services : `approver_text.rs`), ADR-130 ; dans Teams sur une carte, à la
  conversation où le bot l'a vu en dernier (`approver_notices/teams.rs`,
  `teams/approver_text.rs`), ADR-142 ; message qu'un service n'a pas pris réessayé
  (`retry.rs`) ; conversation
  directe vérifiée auprès de Slack avant que rien n'y soit dit (`direct.rs`), ADR-131 ;
  bot Telegram : mises à jour reçues sur le secret du webhook et compte relié par un code
  de la session (`telegram/`), ADR-133 ; mots d'une personne reliée répondus dans une
  conversation tenue dans sa conversation privée avec le bot
  (`telegram/conversations.rs`), réponse écrite là en HTML (`telegram/reply_text.rs`),
  ADR-135 ; action validée ou refusée par son bouton sous la pause
  (`telegram/choices.rs`), qui voit et décide quoi, commun aux services
  (`concerned.rs`), ADR-136 ; réponse au temps gagné enregistrée par son bouton sous la
  réponse (`telegram/time_saved.rs`), ADR-251 ; demandes annoncées au responsable dans sa conversation
  privée avec le bot (`telegram/approver_text.rs`), message écrit là en HTML ou en
  texte simple, avec ses boutons (`telegram/chat.rs`), ADR-137 ; message à boutons
  gardé (`telegram/kept.rs`) et réécrit une fois ses actions réglées
  (`telegram/rewrite.rs`, `telegram/settled_text.rs`), mots communs avec Teams d'un
  message dont aucune action n'attend plus (`settled_words.rs`), ADR-148 ; bot Teams : activités
  reçues sur le jeton que signe le Bot Framework (`teams/`), identité reliée par le lien
  du bot quand Teams nomme l'adresse du compte (`link/`, un module par service),
  ADR-138 ; mots d'une personne reliée répondus dans une conversation tenue dans sa
  conversation personnelle avec le bot (`teams/answers.rs`, `teams/conversations.rs`),
  réponse écrite là en Markdown de Teams (`teams/reply_text.rs`, `replies/teams.rs`),
  au dernier service Teams d'où elle a écrit (`teams/activities.rs`), ADR-140 ; action
  validée ou refusée par le bouton de sa carte, seule une carte gardée du bot décidant
  (`teams/choices.rs`), ADR-141 ; question du temps gagné posée sous la réponse sur
  une carte, son activité gardée (`replies/teams.rs`), ADR-251 ;
  conversation tenue dans la conversation privée avec un bot, Telegram ou Teams, une
  à la fois (`private_chats.rs`), ADR-135, ADR-140 ;
  déclarées par
  `services/admin/gateways.rs`, ce que Slack dit du jeton et ses permissions vérifiées
  à la demande par `services/admin/gateway_check.rs`, ADR-132, le bot Telegram par
  `services/admin/telegram_gateway.rs`, ADR-133, le bot Teams par
  `services/admin/teams_gateway.rs`, ADR-138),
  `api/src/services/mail_accounts/` (compte de chacun à la messagerie standard de l'entreprise : lu, relié une fois accepté par ses serveurs IMAP et SMTP, mot de passe scellé et gardé pour les seuls hôtes vérifiés, écrit sous le verrou d'administration (`link.rs`), ouvert pour un run de la personne servie et retiré quand le serveur le refuse (`opened.rs`), retiré, dix essais par heure (`mail_sign_ins`), route `routes/account_mail.rs`, ADR-205),
  `api/src/services/supply_alerts/` (fourniture du modèle près de sa fin dite aux administrateurs des réglages par e-mail, chaque minute, une fois par part, son texte : `mail.rs`, ADR-211),
  `api/src/services/interface_settings.rs` (vue de l'administration que chacun choisit, simple ou avancée, et sa mise en route masquée, lues avec son profil, `db/src/repositories/interface_settings.rs`, ADR-231, ADR-237), `api/src/services/admin/getting_started.rs` (mise en route de l'administration : étapes de qui la lit, faites selon l'état de l'entreprise relu à chaque lecture, `db/src/repositories/getting_started.rs`, route `routes/admin/getting_started.rs`, ADR-237), `api/src/services/notification_settings.rs` (e-mails que chacun choisit de recevoir,
  lus au moment d'envoyer chaque avis, ADR-094),
  `api/src/services/audit_chain/` (journal d'audit chaîné par entreprise : sceau sous une
  clé dérivée de la clé maître, encodage épinglé (`digest.rs`), scellement chaque minute
  par la maintenance, un processus à la fois (`seal.rs`), refusé là où la chaîne a reculé
  derrière le dernier sceau posé ou trouvé au démarrage (`heads.rs`), passage de la
  maintenance : chaînes lues jusqu'à les avoir toutes, puis scellées (`sweep.rs`),
  vérification de chaque chaîne depuis son début, ses places de plus de cinq ans parties
  (ADR-198), et des ancres journalisées (`verify.rs`), ancre lue (`anchor.rs`), ADR-178 ;
  places de plus de cinq ans supprimées par la passe de rétention, leurs sceaux vérifiés
  (`purge.rs`), début de la chaîne pris pour le sien sous son sceau seul, et ce qu'elle
  tient avant lui, pour la vérification, le scellement et l'export (`start.rs`), ADR-198 ; vérification demandée par qui lit le
  journal de toute l'entreprise, contre ses ancres, tracée (`on_demand.rs`, ADR-179),
  deux à la fois par processus, une par entreprise (`places.rs`, ADR-180)),
  `api/src/services/audit_export/` (journal d'audit lu par le SIEM de l'entreprise avec un
  jeton, avant toute session : jetons faits, listés et retirés (`tokens.rs`), entrées
  scellées lues page après page (`reading.rs`), route `routes/audit_export.rs`, jeton
  porteur lu par `http/bearer.rs`, ADR-181),
  `api/src/services/bearer_tokens.rs` (jetons que d'autres systèmes détiennent de
  l'entreprise : une sorte (`TokenKind`) décrit sa table, sa permission, son préfixe et
  ses mots ; faits, listés, retirés, entreprise trouvée avant toute session, usage noté,
  ADR-181, ADR-183),
  `api/src/services/scim/` (provisionnement SCIM 2.0 des comptes par le fournisseur
  d'identité de l'entreprise : jetons (`tokens.rs`), entreprise et jeton d'une requête,
  usage noté même refusée (`caller.rs`), comptes lus et créés (`users.rs`), changés,
  désactivés et retirés de sa vue, sortis alors de leurs groupes (`changes.rs`), groupes lus et créés (`groups.rs`), changés et supprimés (`group_changes.rs`), ADR-258, remplis par un jeton qui ne donne leurs rôles qu'au pouvoir de son auteur, jamais à son auteur, les autres membres sans eux, le fournisseur jamais refusé (`group_grants.rs`, `token_member_problem` de `core/src/administration.rs`, ADR-261), leurs membres tenant le rôle qu'un administrateur leur fait donner, ceux qu'un tel jeton y a mis seulement, l'auteur de chaque ajout gardé (`services/admin/scim_group_roles.rs`, `token_given_members` de `core/src/administration.rs`, jamais des permissions d'administration qu'il ne détient pas, `group_grant_problem` de `core/src/administration.rs`, routes `routes/admin/scim_group_roles.rs`, ADR-259, dont les membres d'un groupe et les rôles que chacun tient par lui, ADR-260), routes
  `routes/scim.rs`, `routes/scim_groups.rs` et `routes/admin/scim.rs`, refus, réponses et corps de SCIM
  (`http/scim.rs`), corps lu souplement (`contract/scim_body.rs`), ADR-183),
  `api/src/services/skill_proposal_notice/` (propositions de l'agent annoncées par e-mail
  aux administrateurs des compétences, ADR-102),
  `api/src/services/policy_proposal_notice/` (autorisations proposées annoncées par e-mail
  aux autres administrateurs des politiques, jamais à leur auteur, ADR-170),
  `api/src/services/skill_evaluations/` (évaluations des compétences : une passe par
  entreprise, quatre à la fois par processus (`pass.rs`, ADR-157), cas joués et jugés (`play.rs`, `case.rs`) avec leurs propres ports
  (`ports/`), lecture (`view.rs`), ADR-104 ; ce qu'elles peuvent coûter sur trente jours
  (`spending.rs`), réglé par `services/admin/evaluation_settings.rs`, ADR-154 ; niveau du modèle de l'entreprise lu et appliqué, modèle, escalade et contrôle écrits ensemble, un réglage personnalisé remplacé sur confirmation, par `services/admin/model_presets.rs`, ADR-230 ; escalade de modèle de l'entreprise, choisie et lue avec la dépense du mois par `services/admin/model_escalation.rs`, chargée pour ses runs avec ses autres modèles, sur sa clé ou, en formule 2 ou 3, sur celle de l'exploitant, à côté du modèle de ses runs (`services/llm/escalation.rs`, ADR-209) et bornée par la dépense du mois (`services/runs/escalation_budget.rs`), la règle du routeur prise selon la sorte du run (`services/runs/run_kind.rs`), ADR-207 ; service de décision de l'entreprise, ses moteurs dans l'ordre et chaque appel compté au rôle « décision » (`services/llm/decisions.rs`), donné à un run qui part quand un usage est réglé, sur les modèles de son exécution (`run_decisions`), prompt système et compétences du premier tour (`services/runs/start_context.rs`, D2), mémoire personnelle ou leçon lue avant d'être enregistrée (`services/runs/memory_guard.rs`, D3), action lue avant de partir ou d'être mise en validation (`services/runs/action_guard.rs`, D5), contenu externe lu avant le modèle (`services/runs/content_screen.rs`, D6), soupçon d'un run précédent de la conversation lu au départ d'un run (`services/runs/earlier_suspect.rs`, `earlier_run_suspect` de `db/src/repositories/runs.rs`, ADR-257), réglages de ces trois gardes relus à chaque appel par `services/runs/usage_decisions.rs`, réglé et essayé par `services/admin/decisions.rs`, routes `routes/admin/decisions.rs`, ADR-213 ; une
  proposition de l'agent jouée sans les connecteurs qui joignent l'extérieur, retirés par
  `services/connectors/tenant_tools.rs`, ADR-153),
  `api/src/services/connectors/` (instances des connecteurs gardées par processus,
  démarrages partagés et échecs retenus, `cache/`, ADR-049 ; démarrage en arrière-plan,
  attendu par le tour d'une personne au plus sa patience, par les runs que personne n'attend jusqu'à son issue, `cache/starting.rs`, ADR-177 ; jeton avec lequel chacune
  démarre : celui de l'autorisation OAuth d'un serveur MCP déclaré, jamais un jeton
  saisi, sinon le jeton gardé, `credential.rs`, et celui d'une personne sur un serveur que chacun autorise,
  sa propre autorisation (`credential_for`, ADR-174) ; outils d'un run, l'instance de la personne qu'il
  sert, rien pour une évaluation, `served.rs`, gardée par connecteur et par personne (`cache/keys.rs`), bornée et libérée
  après un temps sans run, jamais pendant qu'un run la tient, `cache/people.rs`, ADR-174 ; renouvelé avant son échéance, réservé par
  un seul processus, `renewal/`, jetons accordés scellés, `grants.rs`, ADR-171, et celui d'une personne avant ses runs et son test, réservation (`renewal/claim.rs`) et ce qui diffère de l'entreprise (`renewal/whose.rs`), ADR-174 ; jetons
  laissés révoqués dans un délai, et ceux que personne ne garde (renouvellement en vol au
  retrait, retour dont la déclaration a changé) par une tâche à part, `revocation.rs`,
  ADR-172),
  `api/src/services/documents/` (documents déposés : lecture par le processus
  `mimorya-extract`, `api/src/bin/extract.rs`, bornée en nombre, en temps et en taille,
  `extractor.rs`, fichier lu et refusé, commun au dépôt et au remplacement,
  `reading.rs` ; dépôt sous le quota de l'entreprise, `deposit.rs` ; nouvelle version
  d'un document, à la version nommée, `replace.rs`, ADR-150 ; liste, téléchargement et
  suppression, `library.rs`, ADR-095 ; type et confidentialité réglés par qui peut écrire
  le document à ses deux niveaux, ou la proposition ignorée, `labels.rs`, ADR-213, D4),
  `api/src/services/attachments/` (fichier ou photo joint à un message par son
  propriétaire, sous `agent:use` : document lu par le même `Extractor` que les documents
  déposés, image vérifiée sur son en-tête, vingt non envoyés au plus, comptés sous son verrou (`lock_unsent`), les octets de l'entreprise sous le sien (`lock_attachment_quota`, `MIMORYA_ATTACHMENT_QUOTA_MB`), retiré, téléchargé
  par lui seul (`join.rs`, routes `routes/attachments.rs`), envoyé avec le message qui le
  nomme (`runs/conversation_turn.rs`), part du contexte de chaque demande
  (`runs/turn_files.rs`), documents de la demande et de l'historique lus par la détection des instructions avant l'enveloppe, son verdict gardé (`runs/joined_turn.rs`), images relues par l'exécuteur à chaque départ ou reprise
  (`runs/images.rs`), ADR-262),
  `api/src/services/document_labels/` (classement des documents déposés par le service
  de décision : passe par entreprise, une à la fois (`pass.rs`), un document lu, décidé
  hors transaction, niveau plus strict relevé, le reste proposé (`classify.rs`), ADR-213,
  D4),
  `api/src/services/runs/` (historique remis à un run, résumé puis derniers messages
  (`history.rs`), et résumé tenu à la fin d'un run (`summaries.rs`), ADR-145, passes
  enchaînées tant qu'il est en retard, ADR-149 ; coût des appels
  faits seuls après un run, leçon ou résumé, compté dans ce run (`background_usage.rs`) ; tour de conversation, dont celui envoyé pour quelqu'un dans une
  conversation nouvelle, ouverte avec lui (`turn_start.rs`, ADR-109), ou tenue dans le fil
  Slack qu'il ouvre, ADR-127, décisions, contexte, exécution,
  ports PostgreSQL (lectures de la mémoire et des documents, partagées avec les
  évaluations : `reads.rs` ; documents : `document_ports.rs`, ADR-096 ; runs des sous-agents,
  sous le bail de leur parent : `sub_runs.rs`, ADR-098), résultat, reprise des runs dont l'exécuteur s'est arrêté et ce
  processus exécute-t-il des runs (`recovery/`), ADR-053, ADR-086, circuit des validations,
  avis au responsable (`approval_notice/`, rattrapé chaque minute s'il est perdu, ADR-070, ADR-086 ; à l'auteur
  d'une tâche planifiée, d'une mission ou d'un déclencheur dont le run attend sa validation, `author.rs`, ADR-082, ADR-091, ADR-111), expiration et
  relance des demandes, ADR-059 à ADR-062, absence et remplaçant
  (`approval_delegation.rs`, ADR-071 à ADR-073), leçon proposée en fin de run
  (`lesson_capture.rs`, ADR-076), bail de l'exécuteur sur chaque run (`leases.rs`,
  ADR-083) et garde d'écriture d'une exécution qui l'a perdu (`fence.rs`, ADR-086), file d'attente des runs d'un processus `api` (`queue.rs`, ADR-085)),
  `api/src/services/scheduled_tasks/` (tâches planifiées : ce qu'elles demandent, celles
  de chacun, leur lancement, ADR-080), `api/src/services/inbound_hooks/` (déclencheurs :
  ceux de chacun et leur jeton (`hooks.rs`), sous la permission `hook:manage`, relue au départ de chaque demande qu'un envoi lance (`runs/turn_start.rs`, ADR-229), l'envoi d'un autre système, borné, encadré
  et lancé au nom de l'auteur (`delivery.rs`), reçu par `routes/hooks.rs`, ADR-109), `api/src/services/missions/` (missions longues :
  ce qu'on confie, ses limites (`limits.rs`, celles de la plateforme ou de
  l'entreprise, ADR-093), étapes enchaînées à la fin de chacune, dans la
  transaction de son issue, arrêt par son auteur, ADR-089 ; son auteur prévenu de sa fin
  par la passe de chaque minute, `end_notice/`, ADR-091), `api/src/services/event_bus/` (événements des runs
  aux abonnés du processus et, par PostgreSQL, des autres : avis, relais, fragments de
  texte, ADR-084), `api/src/services/invalidations/` (caches de chaque processus vidés
  ensemble : ce qu'un processus change annoncé aux autres par PostgreSQL, ADR-085),
  `api/src/services/llm/` (fournisseurs de modèle de
  chaque entreprise : celui de ses conversations et celui qui relit leurs réponses,
  chargés ensemble, `load.rs`, ADR-108 ; formule de l'exploitant chargée avec eux, le modèle de la plateforme réservé aux formules 2 et 3, et ce que chaque appel est compté, `supply.rs`, plafond ou crédit relu avant chaque appel sur la clé de l'exploitant, `limits.rs`, ADR-208), `api/src/services/embeddings/` (modèle d'embeddings de chaque
  entreprise, vecteur d'une demande, indexation de la mémoire et des passages des
  documents, `sources.rs`, ADR-074, ADR-096), `api/src/services/invitations/` (liens d'invitation, ADR-027),
  `api/src/services/password_reset/` (mot de passe oublié, ADR-028),
  `api/src/services/sso/` (connexion par le fournisseur d'identité de l'entreprise :
  départ (`start.rs`), tentative scellée, OpenID Connect, jeton d'identité vérifié pour un client avec ou sans secret (`id_token.rs`, ADR-175), adresses contrôlées, liaison des
  comptes, acceptation des invitations, ADR-063, ADR-064 ; déclarations et clés gardées une
  heure, ADR-065 ; fournisseur obligatoire pour ses domaines (`requirement.rs`, ADR-066) ;
  compte créé à la première connexion par le lien de l'entreprise (`account.rs`, ADR-067) ;
  SAML 2.0 : métadonnées, vérification stricte et ce que dit l'assertion dans `saml/`,
  réception et assertions à usage unique dans `saml_return.rs`, ADR-068 ; lecture DNS de
  la preuve d'un domaine dans `dns.rs`, ADR-069 ; configuration dans `services/admin/`,
  dont `provider_designation.rs` : ce qui désigne un fournisseur déclaré, et
  `domain_proofs.rs`),
  `api/src/services/provisioning/` et `api/src/bin/admin/` (commandes d'exploitation :
  migrations, création d'une entreprise réelle et de son administrateur, ADR-033,
  registre de l'exploitant, sous-traitant, tiré pour chaque entreprise, et coordonnées de
  son responsable, `processor_register.rs`, `controller_contact.rs` et
  `bin/admin/register/`, ADR-244,
  entreprise suspendue et réactivée par son sigle, chaque processus lâchant ce qu'il garde
  d'elle, `suspension.rs`, ADR-191, entreprise suspendue supprimée par le rôle propriétaire,
  montrée d'abord, `deletion.rs` et `bin/admin/deletion.rs`, lignes de chaque table d'une
  entreprise comptées et supprimées, `db/src/repositories/tenant_deletion.rs`, ADR-192,
  ce que la plateforme a déclaré pour elle ailleurs retiré avant, dans le service `api`,
  autorisations OAuth révoquées, bots Telegram retirés et accords des comptes Google
  reliés révoqués (ADR-194), `release.rs` et
  `bin/admin/release.rs`, toutes ses autorisations prises
  (`connector_authorization/revocation/company.rs`), passerelle retirée comme par
  l'administration (`services/admin/gateway_withdrawal.rs`), ADR-193,
  vérification du journal d'audit scellé, `verify.rs`, et ce qu'elle dit à
  l'exploitant, `report.rs`, ADR-178, formule de fourniture du modèle d'une entreprise,
  plafond, coefficient et crédits, par le rôle propriétaire, `model_supply.rs` et
  `bin/admin/supply.rs`, ADR-208),
  `api/src/mail/` (envoi SMTP), `api/src/secrets/` (chiffrement AES-256-GCM des secrets),
  `api/tests/` (intégration, regroupés en binaires par domaine dans `groups/`, un fichier
  dans un seul, vérifié par `test_groups.rs`, ADR-263, harnais dans `support/`, dont les fournisseurs d'identité
  simulés, OpenID Connect (qui joue aussi Google, ADR-121) et SAML, et les serveurs de messagerie simulés que l'API atteint, leur autorité reconnue (`mail_servers.rs`, `BuildOptions::connector_test_roots`, ADR-205)).
- `web/components/<fonctionnalité>/` (account — dont les e-mails reçus, ADR-094, et les
  comptes reliés, ADR-118, au nom de leur fournisseur, ADR-124, et les permissions à
  accorder, ADR-120, le compte de chacun à la messagerie standard (`mail-account.tsx`), ADR-205, les messageries reliées et la page du lien envoyé dans Slack,
  `app/account/gateway-link` hors du cadre de l'application, ADR-126, et le compte
  Telegram relié avec l'accord donné dans Telegram, ADR-134, et le compte Teams relié
  par le lien du bot, ADR-139, et les serveurs MCP que chacun autorise pour soi
  (`server-authorizations.tsx`), ADR-174, ceux qui vérifient le compte de chacun et le
  refus d'un autre compte, ADR-175, et le téléchargement de ses données (`data-export.tsx`,
  enregistré par `lib/save-file.ts`), ADR-188 —,
  admin — dont `admin/connectors/` : catalogue d'applications, recherche, catégorie et fiche d'ajout (`connector-catalog.tsx`, `catalog-application.tsx`, `catalog-addition-form.tsx`), ADR-248, serveurs MCP et API REST décrites opération par
  opération, ADR-113, et leurs opérations importées d'une description OpenAPI, JSON ou
  YAML converti dans le navigateur, ADR-115, et l'application Microsoft 365, ADR-118,
  dont l'écriture permise, ADR-120, et le client Google Workspace, ADR-124, et la messagerie standard, ses serveurs et son agenda (`mail-server-form.tsx`, `mail-server-details.tsx`), ADR-205, et les
  passerelles de conversation, l'application Slack, ADR-126, et ses permissions
  vérifiées, ADR-132, le bot Telegram, ADR-134, le bot Teams, ADR-139,
  et l'OAuth d'un serveur MCP : déclaration, autorisation, état et retraits, ADR-171, client saisi ou enregistré par la plateforme, ADR-173, qui l'autorise, l'entreprise ou chacun, et combien l'ont fait (`mcp-oauth-holder.tsx`), ADR-174, et si le compte de chacun est vérifié, ADR-175, une déclaration refusée si elle a changé depuis l'ouverture de son formulaire, ADR-176,
  `admin/approval-routing/` : onglet « Circuit de validation », niveau d'autonomie de l'entreprise (`autonomy-form.tsx`, ADR-240) et actions validées par un responsable, ADR-059, `admin/getting-started/` : mise en route au-dessus des onglets, ses étapes menant chacune à son onglet, masquée ou remontrée par chacun (`use-getting-started.ts`), ADR-237, `admin/register/` : registre des traitements, onglet ouvert à qui détient `compliance:read`, téléchargé en CSV (`register-csv.ts`), ADR-218, `admin/retention/` : durées de rétention de l'entreprise, un raccourcissement demandé d'abord, sa date montrée, l'onglet ouvert à qui détient `retention:manage`, une page restée ouverte refusée si elles ont changé, ADR-196, `admin/knowledge-shares/` : partages de connaissances entre unités, ADR-144, `admin/policies/` : refus écrits aussitôt et autorisations proposées, approuvées par un autre administrateur, ADR-169, `admin/audit-chain/` : vérification du journal d'audit à la demande et ancres gardées, ADR-179, et où commence la chaîne après la rétention, ADR-219, `admin/audit-export/` : jetons de l'export du journal vers le SIEM de l'entreprise, secret montré une fois, l'onglet ouvert à qui lit ou exporte le journal (`lib/admin-sections.ts`), ADR-182, `admin/bearer-tokens/` : section commune aux jetons qu'un autre système détient de l'entreprise, ADR-184, `admin/llm/` : niveau du modèle, préréglages et « Personnalisé » (`preset-section.tsx`), le reste replié sous « Réglages avancés » (`advanced-settings.tsx`), ADR-230, fourniture du modèle par l'exploitant, formule, plafond ou crédit et versements, lus seulement (`model-supply-section.tsx`), ADR-210, modèle des conversations et modèle de contrôle des réponses, ADR-108, celui de la plateforme montré à la seule entreprise que l'exploitant fournit, sa propre clé retirée sinon sans retour à lui (`conversation-model.tsx`), ADR-208, recherche dans la mémoire, leçons et limites des missions, ADR-075,
  ADR-077, ADR-093, limite de coût des évaluations des compétences, ADR-155, escalade de modèle, son budget et ses mécanismes (`escalation-section.tsx`), et les règles du routeur par sorte de run (`router-routes.tsx`), ADR-207, service de décision, moteur, clé TypeSafe, usages et essai (`decision-section.tsx`, `decision-usages.tsx`), et tarif daté de Jev dans « Consommation » (`admin/usage-tab.tsx`), ADR-213, et le coût horaire moyen (`admin/hourly-cost-section.tsx`), ADR-245, `admin/users/` :
  comptes, dont l'absence d'un collaborateur empêché, ADR-079, et les jetons SCIM du fournisseur d'identité (`scim-tokens.tsx`), ADR-184, et l'effacement d'un compte désactivé (`erasure-form.tsx`, ce qui est parti : `erased-notice.tsx`), ADR-190, et le second facteur actif et sa réinitialisation (`second-factor-reset.tsx`), ADR-204, et le périmètre d'un rôle, commun à l'habilitation d'un compte et au rôle d'un groupe (`scope-fields.tsx`), `admin/scim-groups/` : groupes du fournisseur d'identité dans « Utilisateurs », pour qui donne les rôles sur toute l'entreprise, leurs membres lus à la demande et les rôles que chacun tient ou dont il est laissé de côté (`group-members.tsx`), rôle associé et retiré (`group-card.tsx`, `group-role-form.tsx`), ADR-260, `admin/identity-providers/` : onglet « Connexion », dont le second facteur exigé par l'entreprise (`second-factor-policy.tsx`), ADR-204, et `admin/skills/` :
  compétences, propositions de l'agent, ADR-101, cas d'évaluation et évaluations,
  ADR-105, critères de qualité, ADR-107, dépense et limite des évaluations, ADR-155, catalogue de compétences par métier (`catalog-section.tsx`), ADR-233, et la nouvelle version d'une compétence ajoutée (`catalog-update.tsx`), ADR-235, et le temps gagné par une compétence (`time-saved-form.tsx`), ADR-245 —, approvals — dont la
  section « Absence » et son formulaire, commun, ADR-073 —, chat — dont la conversation tenue
  dans Slack, marquée et annoncée par une note, ADR-128, ou dans Telegram, ADR-135, ou dans
  Teams, ADR-140, et le résumé de ses premiers messages, ADR-146, et ses messages supprimés par la rétention dits en tête (`purged-messages-note.tsx`), ADR-256, et les connecteurs indisponibles, ceux à autoriser soi-même menant à « Mon compte » (`unavailable-notices.tsx`), ADR-174, et l'accueil, ses suggestions propres à la démonstration (`welcome.tsx`), ADR-227, et celles des compétences de l'entreprise d'abord, la mémoire en dernier (`welcome-suggestions.tsx`), ADR-236, et la conversation ouverte renommée ou archivée (`conversation-header.tsx`), les archivées listées à part, ADR-239, et la question du temps gagné sous chaque demande terminée (`time-saved-question.tsx`), ADR-245, et les fichiers et photos joints par le trombone, un collage ou un glisser-déposer, une photo réduite par le navigateur (`attachment-files.ts`, `use-attachments.ts`, `attachment-chips.tsx`), montrés sous leur message (`message-attachments.tsx`), ADR-262 —, documents — dépôt, liste
  et téléchargement, ADR-097, nouvelle version et fichier glissé-déposé, ADR-151, type
  du document et ce que son classement propose (`label-proposal.tsx`), ADR-213, D4 —, memory, automations —
  onglets d'« Automatisations » (`app/(app)/automations/`), chacun à son adresse et montré
  à qui peut s'en servir (`tabs.ts`), ADR-229 —, missions — missions longues, ADR-090 —,
  operations — l'« Historique » des demandes (`app/(app)/history/`, anciennes adresses
  redirigées par `next.config.ts`, ADR-229), dont les assistants spécialisés d'une demande,
  ADR-099 —, value-report — « Bilan » (`app/(app)/value/`) et « Mon bilan » dans « Mon compte » : période, quatre chiffres, méthode, évolution et son tableau, unités, compétences, parts, CSV des agrégats (`lib/csv.ts`, commun avec le registre), ADR-246 —, scheduled-tasks — tâches planifiées, ADR-081 —, second-factor — section « Second facteur » de « Mon compte », page `app/login/second-factor` de la connexion en deux temps et de l'enrôlement à la connexion, chemin d'après le mot de passe (`lib/sign-in.ts`), ADR-203 —, inbound-hooks — déclencheurs et leur
  jeton montré une fois, ADR-110, sous leur permission `hook:manage`, ADR-229 —,
  shell — dont le profil relu à chaque navigation (`use-session.ts`), ADR-227), `web/components/ui/`
  (`Loaded` verrouille son contenu pendant un rechargement, ADR-042 ; `SecretNotice`, secret montré une fois, ADR-182 ; `ListCut`, liste coupée dite, ADR-238 ; `Help`, « Comment ça marche ? » replié sous la phrase d'un écran, `PageHeader`, ADR-229), `web/lib/api/` (client, `contract.ts`
  généré par `pnpm contract`, `useApiData`), `web/lib/use-synced-state.ts` (état d'un
  formulaire repris de la liste rechargée, ADR-041), `web/lib/focus-keeper.ts` (focus rendu
  au contrôle réactivé, ADR-043), `web/lib/use-refresh-while.ts` (liste relue tant
  qu'un travail du serveur est en cours, ADR-105), `web/lib/labels.ts`, `web/lib/format.ts`,
  `web/lib/brand.ts` et `web/lib/brand-server.ts` (marque lue à l'API par le serveur de
  l'interface pour chaque page, accents posés sous le nonce de la page,
  `components/shell/brand-context.tsx`, `brand-mark.tsx`, ADR-222),
  `web/lib/admin-sections.ts` (onglets de l'administration, ceux de la vue simple, ADR-231, et `components/admin/advanced-alerts.tsx`, alertes de la vue simple vers un onglet avancé), `web/lib/input-patterns.ts` (ce qu'acceptent les champs, comme le serveur, ADR-139),
  `web/proxy.ts` et
  `web/lib/security/` (CSP à nonce par page, ADR-030), `web/e2e/` (tests de bout en
  bout, un fichier par parcours, `support/`, dont les comptes qu'un test fait pour lui et retire, `support/accounts.ts`, et une application d'authentification, `support/totp.ts`) et `api/examples/e2e_server/` (l'API qu'ils
  pilotent, avec un fournisseur OpenID Connect et un fournisseur SAML simulés, ADR-031,
  ADR-063, ADR-068, le scénario de référence que chaque run joue depuis son propre
  historique, quel que soit l'ordre des tests, `scenario.rs`, ADR-199, une relecture des leçons à part, `lessons.rs`, ADR-077, une tâche
  planifiée dont l'occurrence est manquée au démarrage, `scheduled.rs`, ADR-081, et des
  missions jouées à part, `missions.rs`, ADR-090, une question sur la plateforme répondue d'après le manuel, `manual.rs`, ADR-241, une question sur les documents,
  `documents.rs`, ADR-097, lus par `mimorya-extract` qu'ils construisent, une question
  confiée à un sous-agent, `sub_agents.rs`, ADR-099, une compétence que l'agent propose,
  `skill_proposals.rs`, ADR-101, et une version de compétence jouée sur son cas,
  `skill_evaluations.rs`, ADR-105, ce qu'ont laissé les évaluations de l'entreprise, leur
  dépense du jour et une évaluation jouée sans les connecteurs qui joignent l'extérieur,
  écrites au démarrage, `evaluation_records.rs`, ADR-155, ADR-156, et ce qu'envoie un déclencheur, `hooks.rs`, ADR-110, et une compétence ajoutée du paquet de l'exploitant des tests (`apps/web/e2e/skill-packs`) à une version qu'il a dépassée, `catalog_updates.rs`, ADR-235, et six conversations de Marc déjà
  résumées, dont deux de plus de 200 messages, une en retard d'un message et deux dont la rétention a supprimé les premiers messages et effacé le résumé, `summaries.rs`, ADR-146, ADR-256, et le journal d'audit de l'entreprise scellé dès le démarrage, `audit_chain.rs`, ADR-179, et ce qu'une personne écrit dans Slack,
  `slack.rs`, ADR-128, ou au bot Telegram, `telegram.rs`, ADR-135, ou au bot Teams, `teams.rs`, ADR-140 ; les personnes y sont envoyées
  au fournisseur simulé au lieu de Microsoft ou Google, `BuildOptions::account_link_issuer`,
  ADR-118, ADR-121, et les passerelles parlent à un Slack simulé qui liste ce que
  l'application écrit, `BuildOptions::slack_api`, ADR-126, et à un Telegram simulé qui
  liste ce que les bots écrivent et le webhook de chacun, `BuildOptions::telegram_api`,
  ADR-134, et à un Microsoft simulé pour Teams qui liste ce que les bots écrivent et
  signe les activités que les tests envoient, `BuildOptions::teams_api`, ADR-138,
  ADR-139, et à un serveur MCP protégé par OAuth et son serveur d'autorisation, un
  autre dont le serveur d'autorisation n'annonce pas de révocation, ADR-172, les
  seules adresses privées que ses connecteurs joignent,
  `BuildOptions::connector_test_servers`, une déclaration OAuth illisible laissée au
  démarrage, `unreadable_oauth.rs`, ADR-171, et l'autorisation de Lucas d'un serveur que chacun autorise, son renouvellement échoué, `person_renewal.rs`, ADR-174 ; ses serveurs MCP protégés par OAuth et leurs serveurs d'autorisation, dont un fournisseur OpenID Connect où Marc est connecté, `oauth_servers.rs`, ADR-175, et l'application qu'il ajoute au catalogue, `BuildOptions::connector_catalog`, ADR-248 ; ses serveurs IMAP, SMTP et CalDAV simulés à adresses fixes, qui connaissent le compte de Léa, leur autorité reconnue par les seuls connecteurs, `mail_servers.rs`, ADR-205 ; Jev demandé à un TypeSafe simulé, `BuildOptions::typesafe_api`, ADR-213).
- `infra/` : `docker/` (images de l'API, de l'interface et de la base de production avec
  `age`, `db.Dockerfile`, ADR-206, liste des images publiées
  `images.json`, test de fumée de la démonstration, test d'installation de la production,
  archive des WAL et sauvegarde de base vérifiées, `wal-archive-test.sh`, ADR-206,
  restauration à un instant précis vérifiée, trois fois depuis la même archive,
  `point-in-time-test.sh`, ADR-214, conservation des sauvegardes et de l'archive et état
  de l'archivage vérifiés, `archive-retention-test.sh`, ADR-215, vérifications de
  l'archive partagées `archive-checks.sh`,
  sauvegarde et restauration de la pile de production `backup-test.sh`, ADR-166, son
  journal d'audit vérifié avant et après par l'exploitant et l'entreprise, ancres lues
  dans les journaux des processus, `audit-chain.sh`, ADR-180,
  vérifications partagées `checks.sh`, dont les rôles des processus lus dans la base,
  pile de production derrière un nginx, `behind-proxy-test.sh` et `edge-proxy.conf`,
  ADR-225, et derrière Nginx Proxy Manager lui-même, `proxy-manager.sh`, ADR-226),
  `backup/` (sauvegarde de la base chiffrée par age pour des clés publiques, dump ou
  sauvegarde de base (`--base`, ADR-206), restauration dans une pile nouvelle, ADR-166, et
  à un instant précis, sauvegarde de base et WAL de l'archive rejoués, `restore-base.sh`,
  ADR-214, conservation des sauvegardes et de l'archive bornée en jours, `prune.sh`, et
  état de l'archivage pour la surveillance, `archive-status.sh`, ADR-215 ; ce que
  l'exploitant en fait selon l'incident : `docs/RECOVERY_PLAN.md`, ADR-216), `caddy/`
  (reverse proxy : TLS, HSTS), `proxy/` (bloc nginx de l'API derrière un reverse proxy
  déjà installé, `api-location.conf`, ADR-225), `postgres/` (rôles et extensions ; production : `entrypoint-production.sh` vérifie les
  mots de passe et les destinataires de l'archive des WAL, que son dossier accepte les
  liens physiques (ADR-215), et l'active, `archive-wal.sh`
  chiffre chaque WAL archivé, un dossier par système de base, ADR-206, `restore-wal.sh`
  rend chacun à une restauration à un instant, déchiffré et vérifié, ADR-214,
  `prune-wal.sh` élague l'archive à ce dont les sauvegardes de base gardées ont besoin,
  ADR-215,
  `init-production.sh` crée le rôle applicatif) ; `docker-compose.yml`
  (base de développement, sur 127.0.0.1), `compose.production.yml` (pile de production,
  ADR-034, chaque variable lue par l'API transmise avec son défaut, décrite pour l'exploitant
  dans `.env.production.example` comme pour le développement dans `.env.example`, ce que
  vérifie `crates/api/tests/configuration_files.rs`, exceptions justifiées, ADR-221 ;
  derrière un reverse proxy déjà installé, `compose.behind-proxy.yml`, ADR-225) et `compose.demo.yml` (pile de démonstration,
  ADR-032), chacune avec un service `api` et un service `worker` de la même image
  (ADR-087), qui téléchargent les images publiées (`.github/workflows/images.yml`,
  ADR-051) ; `compose.*.build.yml` les construisent depuis le dépôt (CI) ; `ci/` (CI en
  jobs parallèles, `.github/workflows/ci.yml`, ADR-199 : tests Rust construits une fois,
  chaque binaire noté avec son dossier et les variables que cargo lui donne
  (`build-tests.sh`, `record-test.sh`, _runner_ de cargo), lancé comme cargo le lance dans
  le job de son lot (`run-tests.sh`) ; inventaire des tests, répartition des binaires en
  lots, tests passés lus des journaux et comparés à l'inventaire par le job final
  `CI result` (`tests.mjs`, `lib/`) ; chaque fichier de bout en bout joué seul, contre
  son propre démarrage, chaque lundi (`.github/workflows/e2e-alone.yml`,
  `e2e-alone.sh`), un passage planifié en échec dit sur une issue
  (`e2e-alone-report.sh`), ADR-253 ; construction et préparation du bout en bout
  partagées par les deux workflows, `.github/actions/e2e-build` et `e2e-runner`).

## Commandes

```bash
pnpm install                       # dépendances de l'interface web
docker compose up -d db            # PostgreSQL 16 + pgvector (ou instance locale, voir README)
pnpm db:seed                       # cargo run --bin mimorya-seed (DATABASE_URL, DEMO_PASSWORD, --reset)
pnpm db:migrate                    # mimorya-admin migrate : migrations seules (ADR-033)
pnpm dev:api                       # cargo run --bin mimorya-api : API sur :4000 (lit .env ; construit d'abord mimorya-extract, ADR-095)
pnpm dev:web                       # Web sur :3000
pnpm contract                      # régénère apps/web/lib/api/contract.ts depuis crates/api/src/contract (ADR-036)
pnpm check                         # Rust : fmt + clippy -D warnings + tests ; web : typecheck + lint + format
pnpm test:int                      # cargo test-int : tests PostgreSQL (en série, base *_test recréée)
pnpm test:e2e                      # Playwright : parcours web contre l'API à modèle scénarisé (ADR-031)
DEMO_PASSWORD=… docker compose -f compose.demo.yml -f compose.demo.build.yml up -d --build   # pile de démonstration construite (ADR-032) ; images publiées : pull puis up -d sans le second fichier (ADR-051)
docker compose --env-file .env.production -f compose.production.yml pull && docker compose --env-file .env.production -f compose.production.yml up -d   # production, images publiées (ADR-034, ADR-051)
```

Avant chaque commit doivent passer `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets --all-features -- -D warnings`, `pnpm check:web`
si `apps/web` a changé, et les tests liés au changement : tests unitaires des crates
touchés (`cargo test -p <crate> --lib`), fichiers de `tests/` qui couvrent le code changé
ou s'en servent (`cargo test -p <crate> --test <fichier> -- --include-ignored --test-threads=1` ;
pour l'API, le binaire de son groupe, `--test <groupe> -- <fichier>::`, ADR-263) et parcours
de bout en bout touchés. La suite complète (`pnpm check`, `pnpm test:int`,
`pnpm test:e2e`) est jouée par la CI à chaque poussée d'une branche qui a sa PR et à
chaque fusion dans `main`, et `code-auditor` la lit sur le commit qu'il audite : elle doit
être verte sur le dernier commit avant toute fusion (point 4 ci-dessous).

## Processus de contribution

1. Travailler sur une branche dédiée, en commits cohérents ; ouvrir une PR (brouillon)
   vers `main`. Une PR qui traite une issue la nomme dans sa description (« Traite #N »,
   ou « Partie de #N » si elle ne la traite qu'en partie) et dans le message du squash,
   en anglais (« Addresses #N », « Part of #N »), **jamais avec un mot-clé de
   fermeture** (`close`, `fix`, `resolve` et leurs formes) : GitHub fermerait l'issue à
   la fusion, avant toute vérification. Seul l'agent `issue-steward` la ferme (point 6).
2. **Audit obligatoire avant fusion** : lancer l'agent `code-auditor`
   (`.claude/agents/code-auditor.md`, grille `REVIEW.md`) sur la branche, une fois la CI
   de son dernier commit terminée. Il est en lecture seule, joue le format, le lint et
   les tests liés au diff, lit les suites complètes dans cette CI (il les joue lui-même
   si elle n'a pas tourné) et rend un verdict.
3. Corriger chaque constat BLOQUANT et MAJEUR, pousser, puis relancer l'audit
   jusqu'au verdict **APPROUVÉ** (les constats MINEUR/SUGGESTION sont notés dans la PR
   ou la feuille de route).
4. CI verte sur le dernier commit + verdict APPROUVÉ → passer la PR en « prête »,
   fusionner dans `main` (squash, message de commit descriptif), puis repartir de
   `main` à jour pour la suite.
5. Ne jamais fusionner avec un contrôle rouge ou non exécuté, ni désactiver un test
   pour obtenir le vert.
6. **Après chaque fusion** : lancer l'agent `issue-steward`
   (`.claude/agents/issue-steward.md`) en lui donnant la PR fusionnée. Il relit les
   issues ouvertes et les rapproche de `main`. Il ferme, avec un commentaire qui le
   prouve, celles qui sont entièrement traitées et testées, et commente celles qui ne
   le sont qu'en partie. Il signale une issue que GitHub aurait fermée sans preuve. Il
   ne modifie aucun fichier.

## Structure du code

- **Une responsabilité par fichier.** Viser moins de 250 lignes par fichier source,
  400 au maximum ; au-delà, découper par sous-domaine. Les tests suivent la même
  règle (un fichier par thème dans `tests/`, données partagées dans `tests/support/`) ;
  l'API les regroupe en quelques binaires par domaine (`tests/groups/`), où un fichier
  nouveau s'ajoute, ce que vérifie `tests/test_groups.rs` (ADR-263).
- **Modules par domaine** (fonctionnalité), pas par type technique : chaque module
  expose son API publique dans son `mod.rs` (`pub use`) ; le reste reste privé.
- **Nommage** : Rust — fichiers et fonctions en `snake_case`, types en `PascalCase`,
  constantes en `UPPER_SNAKE_CASE` ; web — fichiers en `kebab-case`, composants React
  en `PascalCase`. Le JSON de l'API est en `camelCase` (`serde(rename_all)`).
- **En-tête de module** : un commentaire `//!` court en tête des fichiers non triviaux
  dit ce que fait le module et pourquoi il existe.
- **Erreurs** : `anyhow` dans les services, `DomainError` (code + message français)
  pour les refus métier, converties en réponse HTTP par `ApiError` ; pas de
  `unwrap()`/`expect()` sur une donnée externe ; aucun `unsafe` (interdit par les lints).
- **API (`crates/api`)** : un module de routes par ressource (`routes/<ressource>.rs`),
  les middlewares transverses dans `plugins/`, la logique d'orchestration dans
  `services/<domaine>/`. Une réponse nouvelle ou modifiée est un type de `contract/`
  (pas de `json!`), de même qu'un corps de requête (strict : `deny_unknown_fields`,
  listé dans `request_bodies!`), puis `pnpm contract` ; l'interface l'importe depuis
  `@/lib/api` (corps envoyés avec `satisfies`, champs écrits un à un : pas de
  décomposition conditionnelle `...(c ? {…} : {})`, que `satisfies` ne vérifie pas).
- **Web (`apps/web`)** : pages minces qui composent des composants ; un composant par
  fichier dans `components/<fonctionnalité>/` ; primitives d'interface dans
  `components/ui/` ; accès API et types dans `lib/api/`.

## Règles d'architecture

1. **Monolithe modulaire** : respecter les frontières de crates ; pas de nouveau
   service ni de nouvelle infrastructure (Redis, file externe…) sans ADR.
2. **Base de données**
   - Toute table métier porte `tenant_id`, la RLS et la politique `tenant_isolation` ;
     le test `crates/db/tests/isolation.rs` échoue sinon.
   - Toute clé étrangère d'une table d'entreprise vers une autre est composite :
     `(tenant_id, colonne)` vers `(tenant_id, id)`, `ON DELETE SET NULL (colonne)` si
     elle vide sa référence (ADR-167) ; `crates/db/tests/tenant_references.rs` échoue
     sinon.
   - Toute table métier suit la suppression de son entreprise : une clé de sa colonne
     `tenant_id` vers `tenants`, `ON DELETE CASCADE` (ADR-192) ;
     `crates/db/tests/tenant_deletion.rs` échoue sinon.
   - Le runtime utilise exclusivement `DATABASE_APP_URL` (rôle `mimorya_app`, RLS
     appliquée). Le rôle propriétaire ne sert qu'aux migrations, au seed, à la
     suppression d'une entreprise suspendue par l'exploitant (ADR-192 :
     `mimorya-admin delete-company`), qu'aucun processus de l'application ne peut faire,
     et à la fourniture du modèle d'une entreprise par l'exploitant (ADR-208 : formule,
     plafond, coefficient et crédits, `mimorya-admin set-model-supply`…), que le rôle
     applicatif ne peut que lire.
   - Migrations : nouveau fichier SQL numéroté dans `crates/db/migrations/`
     (`NNNN_description.sql`), écrit et relu à la main, appliqué par
     `run_migrations` avec le rôle propriétaire. **Ne jamais modifier une migration
     déjà publiée** (sqlx vérifie leur somme de contrôle).
   - Les lectures inter-entreprises n'existent que sous forme de fonctions
     `SECURITY DEFINER` minimales (`auth_*`, `system_*`).
3. **Moteur agentique**
   - Le modèle ne décide jamais d'une autorisation : toute capacité passe par un outil
     évalué par le PEP (`agent/src/tools/executor.rs`).
   - Un nouvel outil implémente `TypedTool` : `ToolInfo` avec permissions requises
     (`requires`), `risk`, `citing(pattern)` s'il renvoie des identifiants ; une
     entrée stricte (`#[serde(deny_unknown_fields)]`, `JsonSchema`, `Validate`) ;
     `describe_action` s'il modifie quelque chose ; des `citations`. Il ne révèle
     jamais l'existence d'une ressource hors périmètre.
   - Les résultats d'outils sont des données non fiables (`wrap_tool_result`) ; seule
     exception, la compétence active chargée par l'outil `skill_read` de la plateforme,
     remise comme procédure de l'entreprise (ADR-052). Aucun texte encadré (résultat,
     compétence, mémoire) ne peut ouvrir ni fermer une enveloppe (`neutralise_envelopes`).
   - Historique en ajout seul : ne jamais réécrire un message déjà envoyé au modèle
     (cache et blocs de raisonnement liés à la conversation).
   - Le prompt système reste stable (pas d'horodatage précis, pas de données
     variables) ; les mémoires récupérées voyagent avec le tour utilisateur.
4. **Fournisseurs LLM** : passer par `LlmProvider` / `ModelRouter`. Modèle par défaut :
   `claude-opus-5-5` (`DEFAULT_ANTHROPIC_MODEL`) ; ne pas disperser d'identifiants de
   modèle dans le code. Prix connus dans `llm/pricing.rs` ; un modèle non tarifé est
   signalé comme tel, jamais estimé au hasard.
5. **API** : chaque route extrait `Auth`, construit le contexte avec
   `access.context()` et vérifie la permission (`require`) ou la propriété de la
   ressource côté serveur ; une ressource hors périmètre répond 404. Les requêtes
   modifiantes exigent l'en-tête `X-Mimorya-Request: 1` et, si le navigateur la donne,
   l'origine de l'application. Six en sont dispensées, de l'un comme de l'autre : la
   réception des réponses SAML (`POST /api/auth/saml/acs`, ADR-068), que le fournisseur
   poste depuis son propre site, seules la liant au navigateur la tentative scellée dans
   son cookie, la demande qu'elle attend et la signature de l'assertion ; l'envoi d'un
   autre système à un déclencheur (`POST /api/hooks/{id}`, chemin exact, ADR-109),
   qu'aucune session n'autorise : son jeton seul le fait ; et les événements que Slack
   envoie à la passerelle d'une entreprise (`POST /api/gateways/slack/{id}`, chemin
   exact, ADR-125), que leur signature seule prouve ; et les mises à jour que Telegram
   envoie au bot d'une entreprise (`POST /api/gateways/telegram/{id}`, chemin exact,
   ADR-133), que le secret de son webhook seul prouve ; et les activités que le Bot
   Framework envoie au bot Teams d'une entreprise (`POST /api/gateways/teams/{id}`,
   chemin exact, ADR-138), que le jeton signé par Microsoft seul prouve ; et les requêtes
   que le fournisseur d'identité d'une entreprise envoie par SCIM (tout le préfixe
   `/api/scim/v2/`, ADR-183), que son jeton seul prouve, aucune route de ce préfixe ne
   lisant de session. Aucune autre exception sans ADR ;
   les tests `only_the_saml_reception_goes_without_the_header`
   (`crates/api/tests/auth.rs`), `only_a_delivery_goes_without_the_header`
   (`crates/api/tests/inbound_hook_deliveries.rs`),
   `only_a_gateway_event_goes_without_the_header`
   (`crates/api/tests/slack_gateway_events.rs`),
   `only_a_bot_s_updates_go_without_the_header`
   (`crates/api/tests/telegram_gateway_updates.rs`),
   `only_a_teams_activity_goes_without_the_header`
   (`crates/api/tests/teams_gateway_activities.rs`),
   `only_the_scim_prefix_goes_without_the_header` (`plugins/csrf.rs`) et
   `a_session_proves_nothing_to_scim` (`crates/api/tests/scim_isolation.rs`) tentent de
   les contourner.

## Règles de sécurité (non négociables)

- Permissions non délégables (`NON_DELEGABLE_PERMISSIONS`) : toute nouvelle permission
  d'administration doit y figurer (`delegable: false`).
- Aucune compétence, mémoire ou consigne ne peut modifier une permission, une politique
  ou un niveau d'autonomie.
- Jamais de secret, jeton, mot de passe ni contenu de message dans les logs ou l'audit.
- Les paramètres validés par un humain sont exécutés tels quels.
- Toute nouvelle donnée personnelle : rétention, export et suppression prévus.
- Liste de contrôle complète : `docs/SECURITY.md` §11.

## Tests

- Unitaires : `#[cfg(test)]` dans le module ou `tests/*.rs` ; intégration PostgreSQL :
  tests marqués `#[ignore = "requires PostgreSQL"]`, lancés par `cargo test-int`
  (en série ; base `mimorya_test` copiée d'un modèle migré et peuplé une fois, pour chaque
  binaire de test et, dans l'API, pour chaque fichier, ADR-263).
- Le modèle est simulé avec `ScriptedProvider` (`mimorya_agent::testing`, fonctionnalité
  `testing`), le modèle d'embeddings avec `ConceptEmbedder` ; les ports avec
  `InMemoryPorts`. Aucun test n'appelle un fournisseur réel.
- Bout en bout : `apps/web/e2e/` (Playwright, `pnpm test:e2e`, en CI à chaque PR) contre
  l'exemple `e2e_server` (modèle scénarisé, e-mails écrits dans un dossier) ; chaque test
  échoue sur une violation de la CSP ou une erreur de page. Un parcours web nouveau ou
  modifié s'accompagne de son test. Les tests partagent l'entreprise de démonstration
  (recréée à chaque démarrage) et s'exécutent dans l'ordre des fichiers : chacun la
  laisse sans effet sur les suivants. En CI, la suite est répartie en lots
  (`--shard`), chacun contre son propre démarrage (ADR-199) : chaque fichier passe
  seul, sans compter sur aucun fichier joué avant lui ; ce que le démarrage laisse en
  attente (le run interrompu de Marc…) et qu'un parcours lit en entier, ce parcours le
  règle d'abord. Ce qu'il crée, il le supprime quand l'API le
  permet, même s'il échoue quand l'effet serait gênant (`afterEach`) ; un compte porte une
  adresse propre au test, et il est désactivé puis effacé (ADR-189).
  Une assertion vérifie ce que l'API a enregistré (relu après rechargement), pas l'état
  local d'un formulaire.
- Toute règle d'autorisation ou d'isolation nouvelle s'accompagne d'un test qui tente
  de la contourner.

## Honnêteté produit

- Une fonctionnalité de démonstration est étiquetée comme telle (données fictives,
  badge « Démonstration »).
- Mettre à jour les statuts de `docs/ROADMAP.md` à chaque contribution ; ne jamais
  marquer ✅ ce qui n'est pas couvert par un test.
- Toute décision structurante → nouvelle entrée dans `docs/DECISIONS.md`.

## Données de démonstration

Entreprise fictive « Néo Maintenance » (`crates/core/src/demo`), connecteur
`demo_interventions` (`crates/connectors/src/demo_interventions`). Comptes
`prenom.nom@neo-maintenance.example`, mot de passe `DEMO_PASSWORD` (défaut de
développement : `demo-mimorya`, refusé en production). Le serveur de démonstration MCP :
`cargo run -p mimorya-connectors --bin mcp-demo-docs`.
