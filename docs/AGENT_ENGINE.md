# Moteur agentique et mémoire

Code : `crates/agent` (moteur), `crates/core` (autorisation, autonomie, contrat
d'outil), `crates/connectors` (outils), `crates/api/src/services/runs` (exécution et
ports PostgreSQL). Statut des briques : [ROADMAP.md](ROADMAP.md).

## 1. Principes

1. **Le modèle propose, la plateforme dispose** : chaque appel d'outil passe par un
   point d'application des politiques (PEP) indépendant du modèle.
2. **Contexte minimal et autorisé** : seules les données que l'utilisateur peut voir
   entrent dans le contexte.
3. **Tout est borné** : étapes, tokens, coût, durée, tentatives de correction,
   profondeur et parallélisme des sous-agents.
4. **Tout est persisté** : chaque étape est enregistrée ; une exécution peut être
   rejouée, auditée et reprise.
5. **Rien n'est appris sans validation** : mémoire partagée et compétences passent par
   un statut « proposé » avant d'être actives.

## 2. Composants

```mermaid
flowchart TB
  subgraph Engine["crates/agent"]
    RT[AgentRuntime<br/>boucle]
    CB[ContextBuilder<br/>consignes · contexte orga · mémoires · compétences]
    PR[LlmProvider<br/>Anthropic · OpenAI-compatible · Script]
    TE[ToolExecutor = PEP<br/>permissions · autonomie · validation · audit]
    VF[Verifier<br/>ancrage · critères · LLM-juge]
    BG[Budget<br/>étapes · tokens · coût · durée]
    MS[MemoryService]
    SK[SkillLibrary]
    DL[Delegation<br/>sous-agents]
  end
  subgraph Ports["Ports (implémentés par crates/api sur crates/db)"]
    AC[AccessSource]
    RS[RunStore]
    AS[AuditSink]
    AP[ApprovalStore]
    MSt[MemoryStore]
    US[UsageSink]
  end
  RT --> CB & PR & TE & VF & BG
  CB --> MS & SK
  TE --> AS & AP
  RT --> RS & US & AC
  MS --> MSt
  DL --> RT
```

## 3. Boucle d'exécution

```
run(objective, subject, options)
  contexte ← ContextBuilder(subject)            # consignes fixes + contexte orga + mémoires + index des compétences
  tant que non terminé :
    Budget.vérifier()                           # étapes, tokens, coût, durée → arrêt propre si dépassé
    sujet ← AccessSource.actuel()               # droits relus ; plus le droit d'agir → arrêt (ADR-035)
    réponse ← LLM(contexte, outils visibles par le sujet)
    si appels d'outils :
      sujet ← AccessSource.actuel()             # relus encore : la réponse a pu prendre du temps
      pour chaque appel :
        décision ← PEP(sujet, outil, entrée)
        allow            → exécuter (délai max, signal d'annulation), résultat balisé NON FIABLE
        require_approval → créer la demande, suspendre le run (awaiting_approval)
        deny             → renvoyer le refus motivé au modèle (il adapte son plan)
      persister l'étape ; continuer
    sinon (réponse finale candidate) :
      sujet ← AccessSource.actuel()             # relus avant le juge et la conclusion
      verdict ← Verifier(objectif, critères, réponse, preuves collectées)
      si verdict OK → terminer
      sinon si tentatives < max → injecter la critique, continuer (correction)
      sinon → terminer en signalant honnêtement les points non vérifiés
```

**Outils visibles** : un outil n'est proposé au modèle que si le sujet détient ses
permissions requises (dans au moins un périmètre) et que le niveau d'autonomie ne
l'interdit pas. Le PEP revérifie à l'exécution (défense en profondeur).

**Droits relus à chaque étape** (ADR-035) : le sujet n'est pas figé au démarrage. Le port
`AccessSource` le relit avant chaque appel au modèle, avant les appels d'outils qu'il
renvoie, avant de conclure une réponse et à la reprise après validation. Un compte
désactivé, ou privé du droit d'utiliser l'assistant (`agent:use`), arrête le run à ce
moment, avec son motif (une entreprise suspendue aussi, dès que la commande de l'exploitant l'annonce aux processus, ADR-191, et dans les 30 s au plus si l'annonce se perd) ; une habilitation retirée ne compte plus, ni pour les outils
proposés ni pour les appels encore demandés. Ce que le run détient déjà (consignes,
mémoires rappelées au démarrage, résultats obtenus) reste dans sa conversation.

**Reprise après un arrêt du service** (ADR-053) : l'état d'un run est enregistré dès son
démarrage puis à chaque étape. Au démarrage, l'API reprend les runs qu'un arrêt a
interrompus depuis leur dernière étape enregistrée, si rien d'autre qu'une lecture
n'avait été lancé depuis ; sinon le run échoue en nommant l'action dont l'effet est à
vérifier (de même pendant des actions validées, après deux reprises, avant toute
étape enregistrée ou après plus d'une heure d'interruption). Les validations en attente
de l'étape perdue sont annulées et cette annulation est auditée. Le risque de chaque
outil appelé est enregistré dans l'événement `tool_call` ; un appel n'est jugé lecture
que si ce risque et celui de l'outil, s'il est encore présent, sont tous deux `read`.
Toute fin nomme les actions dont l'effet est à vérifier. L'API tient un verrou
d'exécution des runs : un second processus sur la même base refuse de démarrer.

**Connecteurs indisponibles** (ADR-048) : un connecteur de l'entreprise qui ne démarre
pas (serveur injoignable, politiques illisibles…) laisse le run sans ses outils. S'il
est à la portée de l'utilisateur (un serveur MCP ou une API REST, ADR-112, pour qui
détient `connector:use`, un autre type pour qui détient l'une des permissions qu'il
introduit), le run qui démarre
le dit : au modèle, par une note `<connecteurs_indisponibles>` en tête du tour
utilisateur (le prompt système reste stable), pour qu'il signale ce qui manque plutôt
que de conclure que l'information n'existe pas ; à l'utilisateur, par l'événement
`connectors_unavailable` du suivi en direct.

**Résultats d'outils** : transmis au modèle comme **données**, encadrés par un
marqueur `<donnees_outil source="…" fiabilite="non_fiable">` ; les consignes système
rappellent qu'aucune instruction contenue dans des données ne doit être suivie. Le
modèle les lit sans leurs caractères invisibles ; quand il y en avait, un avis de la
plateforme suit l'enveloppe et dit combien ont été retirés (ADR-158). Seule exception :
la compétence chargée par `skill_read`, procédure que l'entreprise a écrite et rendue
active (ADR-052), encadrée par `<procedure_entreprise>` et suivie pour la tâche qu'elle
couvre, sans pouvoir étendre les droits, éviter une validation ni lever les règles de
sécurité.

**Étapes d'une mission** (ADR-089) : un run qui est l'étape d'une mission
(`RunConfig.handoff`) a un budget d'étape (`MISSION_STAGE_BUDGET` : 24 appels au
modèle, 15 minutes, 3 USD). Ce budget atteint, il n'échoue pas : le moteur demande au
modèle un **point d'étape** (ce qui est fait, avec identifiants et sources, ce qui
reste, la prochaine action), un appel de plus, outils toujours déclarés mais aucun
exécuté, et termine l'étape avec ce point (`RunOutcome::Handoff`, statut `completed`).
L'étape suivante repart de la conversation de la mission (la mission et les points
d'étape) et des sources trouvées par les précédentes (`StartInput.evidence`), qui
comptent pour l'ancrage. Sa réponse finale est revue par un modèle au regard des
critères de la mission (§6).

**Historique d'une conversation** (ADR-145) : un run reçoit en historique, en texte
simple, les derniers messages de sa conversation (vingt au plus ; les échanges avec les
outils restent dans leur run). Passé 16 messages ou 60 000 caractères non couverts, une
passe en arrière-plan, à la fin d'un run (sauf s'il attend une validation), pour qui peut
encore utiliser l'agent, replie les plus anciens dans le **résumé** de la conversation,
fait par le modèle de l'entreprise à partir de l'ancien résumé et des messages repliés,
remis comme données, chacun dans son enveloppe ; les six derniers messages au plus restent mot
pour mot. Le résumé ouvre ensuite l'historique, comme une donnée
(`<donnees_outil source="resume_conversation">`), avant les messages qu'il ne couvre pas.
Un échec perd la passe, jamais le run. Un résumé en retard (plus de vingt messages
qu'il ne couvre pas) est rattrapé par des passes enchaînées, huit au plus par fin de
run (ADR-149). La personne le lit dans sa conversation, après le dernier message qu'il
couvre (ADR-146), avec le nombre de messages qui le suivent sans être relus. Dans un run, rien n'est replié : l'historique
reste en ajout seul, les blocs de raisonnement étant liés à tout ce qui les précède.

**Erreurs** : erreurs d'outil renvoyées au modèle (il peut corriger son appel) ;
erreurs de fournisseur classées (`rate_limit`, `overloaded`, `auth`, `context_overflow`,
`invalid_request`) → nouvelle tentative avec attente exponentielle, bascule vers un
modèle de repli configuré (phase 2), ou arrêt.

## 4. Point d'application des politiques (PEP)

Pour chaque appel d'outil, dans cet ordre :

1. outil connu et activé pour l'entreprise ;
2. validation stricte de l'entrée (structure Rust : serde + validator, champs inconnus refusés) ;
3. **permissions requises** détenues par l'utilisateur **et** autorisées pour l'agent
   (permissions non délégables exclues, plafond du run) ;
4. **niveau d'autonomie** × **risque de l'outil** (`read`, `draft`, `write`, `external`,
   `irreversible`) → `allow`, `require_approval` ou `deny` ;
5. exécution avec un **contexte d'autorisation lié** (`ctx.authz.scope(permission)`) :
   l'outil filtre ses données sur le périmètre du sujet ;
6. journalisation (`tool_invocations`, `audit_log`, `run_events`) et usage.

| Autonomie \ Risque      | read | draft | write                 | external              | irreversible |
| ----------------------- | ---- | ----- | --------------------- | --------------------- | ------------ |
| `read_only`             | ✅   | ⛔    | ⛔                    | ⛔                    | ⛔           |
| `propose`               | ✅   | ✅    | ⛔                    | ⛔                    | ⛔           |
| `execute_with_approval` | ✅   | ✅    | 🔐                    | 🔐                    | 🔐           |
| `autonomous_limited`    | ✅   | ✅    | ✅ si liste, sinon 🔐 | ✅ si liste, sinon 🔐 | 🔐           |

✅ exécuté · 🔐 validation humaine · ⛔ refusé. Un outil peut en plus exiger
systématiquement une validation (`requiresApproval`).

## 5. Validations humaines

- Une demande contient : l'action lisible (« Appliquer le planning de suivi : 4
  interventions, semaine 43 »), les paramètres exacts, le risque, le run d'origine.
- Par défaut, la personne pour qui l'agent agit valide (ou rejette) ses propres
  actions. Une entreprise peut faire valider les actions de certains risques par un
  responsable (ADR-059) : le responsable le plus proche dans l'organisation qui détient
  `approval:decide` sur la personne. Seul lui l'approuve, s'il détient encore ce droit,
  et le run reprend avec les droits de la personne, qui peut retirer sa demande tant
  qu'elle peut utiliser l'agent (l'action n'est pas exécutée). Si personne n'est éligible, l'action est
  refusée aussitôt. Si un relais SMTP est configuré, le responsable est prévenu par
  e-mail, sans le détail de l'action (ADR-060) ; si un arrêt du service a perdu l'avis,
  il part dix minutes après la pause, au passage suivant d'un worker (ADR-070, ADR-086).
  Une demande que personne ne décide dans les 7 jours expire : l'agent poursuit sans
  l'action (ADR-061) ; le responsable est relancé la veille (ADR-062). Pendant une absence qu'il a déclarée, le collègue
  qu'il a désigné décide à sa place, s'il détient lui-même `approval:decide` sur la
  personne (ADR-071), et c'est lui qui reçoit l'avis et la relance (ADR-072). Chacun
  peut choisir de ne plus recevoir ces e-mails : seul compte le choix de leur
  destinataire, le remplaçant pendant l'absence ; l'avis non voulu n'est pas envoyé,
  mais il est tracé et n'est pas retenté (ADR-094).
- Depuis Slack, la personne valide ses propres actions sans effet hors de l'entreprise
  et réversibles, dont les paramètres exacts tiennent entiers dans le message, qui les
  montre avec leurs boutons ; toute autre se valide dans l'application (ADR-129). Le
  responsable, ou son remplaçant, relié à la passerelle Slack y est prévenu des
  demandes qui l'attendent, et valide de même celles-là (ADR-130).
- `approval:decide` est **non délégable** : l'agent ne peut jamais valider lui-même.
- Après décision, l'outil est exécuté **avec les paramètres validés** (aucune
  modification possible entre validation et exécution) et le run reprend.
- Une décision n'est enregistrée que si le run est effectivement en pause
  (`awaiting_approval`, ligne verrouillée) : avant, rien ne le reprendrait ; après sa
  fin, l'action ne peut plus être exécutée. Dans les deux cas l'API répond 409 sans
  rien enregistrer.
- Le moteur **enregistre l'issue d'un run** (pause, fin, échec : statut, réponse,
  audit) via `RunStore.finish` **avant** d'émettre `run_finished` : un client qui
  recharge sur cet événement trouve toujours l'état à jour.

## 6. Vérification et correction

Deux niveaux, cumulables :

1. **Contrôles déterministes** (sans LLM, toujours actifs) :
   - _ancrage_ : tout identifiant d'enregistrement cité dans la réponse (ex. `INT-2043`)
     doit figurer dans les résultats d'outils de l'exécution ;
   - complétude des critères structurés (présence des sections demandées…).
2. **Évaluation par un modèle** (missions, toujours (ADR-089) ; critères explicites
   avec `MIMORYA_LLM_JUDGE` ; critères de qualité d'une compétence chargée, toujours
   (ADR-106)) : un appel séparé, par le modèle de contrôle que l'entreprise a choisi à
   part (ADR-108) ou, sans lui ou si son appel échoue, par celui de ses conversations, juge la réponse au
   regard de l'objectif et des critères et renvoie `{ pass, issues[] }` via un outil structuré. Ce qu'il lit
   (demande, critères, sources, réponse) ne cache aucun caractère et aucune partie n'y
   peut en refermer une autre (ADR-159). Le verdict garde
   ses dix premiers manquements, chacun sur une ligne, nettoyé des caractères invisibles
   et des balises d'enveloppe, coupé à 500 caractères, les autres comptés (ADR-092) ;
   un verdict illisible laisse la réponse non jugée.

En cas d'échec : la critique est renvoyée à l'agent dans un message de la plateforme
(« Contrôle qualité automatique ») et l'agent corrige,
dans la limite de `maxCorrectionAttempts` (défaut 2). Ses corrections épuisées, si l'entreprise a activé l'escalade après échec (ADR-207), le run continue, une fois, avec son modèle d'escalade, depuis où il en est : les actions faites ne sont pas refaites, les validations restent les mêmes, dans le budget du mois et les escalades permises par run. Les échecs résiduels sont
**affichés** à l'utilisateur, jamais masqués. Chaque verdict est enregistré dans
`agent_runs.verification` et alimente l'apprentissage (§8).

**Critères de qualité d'une compétence** (ADR-106) : une version porte jusqu'à 8
critères, écrits par les administrateurs des compétences avec elle, dans l'écran
« Compétences » (ADR-107) ou par l'API (une proposition de l'agent reprend ceux de la
version active). Quand `skill_read` (l'outil de la plateforme, seul
à pouvoir le faire) charge une version qui en a, l'agent les lit à la fin de la
procédure, et ils s'ajoutent
à ceux du run (16 au plus, chacun une fois, gardés pendant une attente de validation),
et la réponse est jugée sur eux par un modèle, même sans `MIMORYA_LLM_JUDGE`. Le
résumé d'un sous-agent n'est pas jugé sur les critères des compétences qu'il a
chargées, et ces critères ne passent pas à son parent : seule la réponse finale est
jugée, sur ceux des compétences que le run principal a chargées lui-même. Une
évaluation (ADR-104) juge les deux versions qu'elle compare sur les critères de l'une
et de l'autre, à côté de ceux du cas.

## 7. Sous-agents

Code : `crates/agent/src/runtime/delegation/` et `tool_calls/delegated.rs` ; runs
enfants dans PostgreSQL : `crates/api/src/services/runs/sub_runs.rs` (ADR-098).

- Outil `delegate_task` (permission `agent:use`) : confie une tâche précise à un
  sous-agent avec un profil (`research`, `analysis`, `planning`, `quality`), la tâche et
  un contexte facultatif, remis comme donnée non fiable. Le PEP juge l'appel comme tout
  autre ; le moteur l'exécute en ouvrant un **run enfant** (`parent_run_id`,
  `agent_profile`), pour le même utilisateur, dont les outils de plateforme passent par
  ses propres ports.
- L'enfant hérite du **plafond de permissions** de son parent et ne reçoit que les outils
  qui lisent sans validation, en autonomie « lecture seule ». Il ne peut ni déléguer à
  nouveau (profondeur 1), ni écrire dans la mémoire, ni demander de validation, ni
  communiquer vers l'extérieur. Ses consignes : celles du parent, puis son rôle.
- Il rend un **résumé** au parent, avec les sources lues, que la réponse du parent peut
  citer, et non sa transcription. S'il n'aboutit pas, le parent sait pourquoi.
- **Parallélisme borné** : au plus 3 délégations par étape, autorisées ou à valider,
  exécutées en parallèle (celles validées, ensemble à la reprise) ; une quatrième est
  refusée pour cette étape. Une action à valider de la même étape n'est demandée qu'une
  fois les délégations exécutées.
- **Budget** : chaque enfant reçoit une part égale de ce qui reste au parent (tokens, coût ;
  la durée restante est partagée), dans le plafond d'un sous-agent (8 étapes, 1 USD,
  5 minutes). Ce qu'il dépense compte dans le budget du parent.
- L'enfant écrit sous le **bail de son parent** et n'est jamais repris seul. Si le parent
  est repris après un arrêt, échoue, est annulé ou se termine, l'enfant encore en cours
  échoue. Sa fin est annoncée, sauf si le balayage des runs bloqués fait échouer le
  parent sans lui : le déclencheur fait alors échouer l'enfant sans annonce.
- L'utilisateur voit une seule conversation : la délégation y apparaît dans l'activité de
  la demande, et les sources lues par le sous-agent avec la réponse. La vue
  « Historique » (ex-« Opérations », ADR-229) montre chaque sous-agent, nommé « assistant
  spécialisé » pour les personnes, avec la demande qui l'a lancé, sans le lister à part
  (`GET /runs/{id}`, `subRuns`, ADR-099).

## 8. Apprentissage : quatre mécanismes distincts

| Mécanisme                  | Ce qui change                                           | Déclencheur                                                  | Garde-fou                                                                                         |
| -------------------------- | ------------------------------------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------- |
| **Mémoire**                | Faits, préférences, décisions, leçons                   | Demande explicite, ou proposition de l'agent en fin de run   | Personnelle : enregistrée si l'utilisateur l'autorise ; partagée : statut `proposed` → validation |
| **Procédures**             | Mémoire `procedure` / `lesson` de l'espace _expérience_ | Run vérifié avec succès, ou échec corrigé                    | Validation par un gestionnaire des connaissances                                                  |
| **Compétences** (_skills_) | Procédure outillée réutilisable, versionnée             | Répétition d'un même type de mission, proposition de l'agent | Évaluations + non-régression + validation humaine avant activation ; retour arrière               |
| **Modèles**                | Poids d'un modèle (fine-tuning)                         | Hors périmètre initial                                       | Décision produit explicite, données anonymisées, opt-in                                           |

Aucun de ces mécanismes ne peut modifier une permission, une politique, un niveau
d'autonomie ou une consigne de sécurité : ces objets ne sont pas accessibles aux
outils de l'agent (permissions non délégables) et les consignes système ne sont pas
composables par les compétences.

### 8.1 Boucle d'amélioration

1. Mission reçue → objectif et **critères de réussite** explicités (planification).
2. Décomposition en étapes, choix des outils et des compétences.
3. Exécution autorisée, observation.
4. Contrôle (§6) ; correction bornée.
5. **Capitalisation** : le résumé du run (ce qui a marché, erreurs, corrections) est
   proposé comme mémoire `lesson` ; si un schéma récurrent apparaît, l'agent propose
   une compétence avec `skill_propose` : nouvelle version d'une compétence active ou
   nouvelle compétence, dont la personne servie (ou son responsable si l'entreprise le
   veut) valide le texte exact avant qu'elle parte,
   enregistrée comme version `candidate` pour les administrateurs (ADR-100).
6. **Évaluation** de la version candidate sur les cas d'évaluation de la compétence
   (`skill_eval_cases` : une demande et ses critères de réussite, écrits par ses
   administrateurs, au plus 10, ADR-103), comparée à la version active sur les mêmes
   cas (non-régression) : chaque cas joué en lecture seule pour l'administrateur qui la
   demande, la version jouée servie par `skill_read`, la réponse jugée par un modèle sur
   les critères ; budget plafonné par cas ; aucun run, aucune action (ADR-104). Une
   proposition de l'agent qu'aucun administrateur n'a rendue active est jouée, comme la
   version active à côté d'elle, sans les outils des connecteurs qui joignent
   l'extérieur (serveurs MCP, API REST, comptes reliés), nommés à l'agent comme
   indisponibles (ADR-153).
7. **Activation** par une personne habilitée (`skill:manage`), confirmée contre les
   régressions de la dernière évaluation de la version (ADR-104), ou rejet de la
   proposition ; historique conservé ; retour à la version précédente en un geste si
   les indicateurs se dégradent.

## 9. Mémoire multiniveau

### 9.1 Espaces

| Espace                                       | Visible par                                                                        | Écriture                                    |
| -------------------------------------------- | ---------------------------------------------------------------------------------- | ------------------------------------------- |
| `user` (personnel)                           | Son propriétaire uniquement (et l'agent agissant pour lui)                         | L'utilisateur, l'agent pour lui             |
| `org_unit` (équipe, service)                 | Membres de l'unité et de ses sous-unités ; détenteurs de `memory:read` sur l'unité | `memory:write` sur l'unité                  |
| `tenant` (entreprise)                        | Tous les membres disposant de `memory:read`                                        | `memory:write` à l'échelle de l'entreprise  |
| `experience` (leçons, procédures de l'agent) | Comme `tenant`                                                                     | Proposée par l'agent, validée par un humain |

Un responsable **ne voit pas** la mémoire personnelle de ses collaborateurs. Un run
qu'un déclencheur a lancé (canal `hook`, ADR-109) n'écrit directement dans aucun
espace, pas même personnel : ce qu'il retiendrait est une proposition à la personne.
Un run que la personne lance en écrivant à l'application Slack de l'entreprise (canal
`slack`, ADR-127), ou à son bot Telegram (canal `telegram`, ADR-135), est sa propre
demande : il retient comme un tour de l'application. Là où l'entreprise a réglé le
service de décision (ADR-213, D3), une mémoire personnelle que l'agent écrirait
directement est d'abord lue : dite sensible (santé, bancaire, personnel sensible), ou
illisible à temps, elle devient une proposition que la personne valide.

### 9.2 Recherche

1. **Pré-filtrage SQL** par l'entreprise (RLS) et par le filtre de visibilité calculé
   par `core` (`memoryReadFilter`) — jamais de filtrage après classement seulement.
2. Classement **hybride** : plein texte PostgreSQL (`ts_rank_cd`) et, si l'entreprise a
   choisi un modèle d'embeddings (ADR-074), similarité cosinus pgvector au-dessus de sa
   similarité minimale, entre vecteurs du même modèle, calculée exactement sur les
   mémoires pré-filtrées ; fusion par rang réciproque (RRF, constante 60). Le vecteur de
   la demande est attendu 5 secondes au plus : un modèle en panne laisse les mots
   trouver seuls. Les mémoires actives reçoivent leur vecteur en arrière-plan (une
   proposition, une fois approuvée).
3. Exclusion des éléments expirés, archivés ou d'une sensibilité supérieure à
   l'habilitation.
4. Injection dans le contexte **avec la source** (identifiant, espace, date), comme
   donnée encadrée par `<contexte_memoire>`, sans caractère invisible (un avis de la
   plateforme dit combien ont été retirés, ADR-159) ; mise à jour de `last_used_at` /
   `use_count`.

Les documents déposés (ADR-095) se cherchent de même, mais à la demande de l'agent
seulement (ADR-096) : `document_search` classe leurs passages par les mots et par le
sens, pré-filtrés par `document_read_filter` (espace, unités lues, habilitation) ;
`document_read` lit un document dans l'ordre, cinq passages à la fois. Chaque document
trouvé ou lu est cité ; un document hors de portée répond comme inexistant. Chacun dit
le type qu'une personne a réglé au document (`type`, `null` sinon), et `document_search`
peut se limiter à un type, filtré avec le lecteur, avant tout classement (ADR-254).

Le manuel de la plateforme (`docs/manuel`, ADR-228) est embarqué dans le serveur et se lit
par `manual_read` (ADR-241, `core/src/manual/`, `agent/src/tools/platform/manual_tool.rs`) :
sans page, le sommaire ; une page entière, ou au-delà de 20 000 caractères son
introduction et ses sections ; une section. Les liens y sont réduits à leur texte, la
section « Références » laissée. La page lue est citée (« Manuel ») ; le résultat est une
donnée encadrée comme celle de tout outil, jamais lue par la détection des instructions
dans un contenu externe (D6), le manuel étant le texte de la plateforme.

### 9.3 Leçons tirées des conversations

Si l'entreprise l'a choisi (désactivé par défaut, dans « Modèle d'IA », ADR-076, ADR-077),
chaque demande dont la réponse a appelé un outil est relue, une fois la réponse donnée, par le
modèle des conversations : il reçoit le run comme donnée et propose au plus une leçon
générale, dans la mémoire personnelle de la personne servie, qui seule la valide
(« Propositions à valider » de la page « Mémoire »). Là où l'entreprise a réglé le service de décision
(ADR-213, D3), une leçon dite sensible n'est pas même proposée.

### 9.4 Cycle de vie

Rétention par type (`expires_at`), consultation et suppression par l'utilisateur
(espace « Ma mémoire »), export (RGPD), archivage des éléments inutilisés plutôt que
suppression silencieuse pour la mémoire partagée.

## 10. Scénario de référence

« Analyse les comptes rendus des interventions de cette semaine, identifie les
interventions non terminées, prépare une synthèse et propose un planning de suivi pour
mon équipe. » — demandé par Marc Lefèvre, responsable technique (données fictives).

| Étape attendue                          | Réalisation                                                                                                                            |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Vérifier les permissions             | Sujet construit côté serveur ; `intervention:read` sur le sous-arbre « Service technique » ; outils visibles filtrés                   |
| 2. Identifier les sources accessibles   | Outils du connecteur de démonstration visibles pour ce sujet                                                                           |
| 3. Récupérer les données                | `interventions_search` (période, statut) — filtrée par périmètre dans le connecteur                                                    |
| 4. Analyser les comptes rendus          | `interventions_get` pour les détails ; le modèle analyse                                                                               |
| 5. Éléments manquants / contradictoires | Le connecteur signale les anomalies détectables (statut « terminé » avec pièce en attente, compte rendu vide…) ; le modèle les intègre |
| 6. Synthèse fiable                      | Réponse citant les identifiants `INT-xxxx` ; contrôle d'ancrage                                                                        |
| 7. Proposition de planning              | `team_availability` puis `planning_propose` (risque `draft`) → livrable brouillon                                                      |
| 8. Vérifier la cohérence                | Vérificateur : ancrage, chaque intervention non terminée planifiée, pas de double réservation                                          |
| 9. Actions à valider                    | `planning_apply` (risque `write`) → demande de validation                                                                              |
| 10. Capitaliser                         | Proposition de mémoire d'équipe (« le jeudi après-midi est réservé aux retours chantier »…) en statut `proposed`                       |

Le même message envoyé par Julien (chef de l'équipe Nord) ne porte que sur l'équipe
Nord ; envoyé par Lucas (technicien), sur ses propres interventions ; envoyé par Paul
(administrateur technique), il n'expose aucune intervention.

## 11. Fournisseurs et routage des modèles

- `LlmProvider` normalise messages, outils (JSON Schema dérivé des structures Rust par schemars), appels
  d'outils, raisons d'arrêt et usage.
- Configuration par entreprise : fournisseur et modèle par classe de tâche (`chat`,
  `planning`, `verification`, `summarize`, `embedding`), contraintes (régions,
  modèles autorisés, « local uniquement » pour certaines sensibilités).
- Coûts : table de prix par modèle (prix d'Anthropic et de Jev relevés et datés, dont le
  palier de Claude Haiku 5.5 au-delà de 100 000 jetons de demande, et prix que l'exploitant
  donne aux autres modèles dans `MIMORYA_MODEL_PRICES`, ADR-243) → `cost_micros` par
  appel, enregistré avec le rôle de l'appel (principal, escalade, classement, conseiller,
  contrôle, décision) ; budgets par run et quotas mensuels par entreprise (phase 3 pour la
  facturation).
- **Escalade de modèle** (ADR-207) : un modèle plus puissant du fournisseur des runs de
  l'entreprise (même clé, même adresse : le sien, ou celui de la plateforme en formule 2
  ou 3, ADR-209), appelé par trois mécanismes indépendants,
  désactivés par défaut : après un échec du contrôle de la réponse, par un routeur en
  amont, par l'advisor d'Anthropic. Un budget mensuel (USD) et un nombre d'escalades par
  run le bornent ; au-delà, le run continue avec le modèle principal. Fait : les
  réglages (étape 0), l'escalade après échec (étape 1), le routeur (étape 2) et
  l'advisor (étape 3). Seul un modèle tarifé sert : ceux d'Anthropic, et ceux que
  l'exploitant tarife (ADR-243). La table des prix est faite une fois au démarrage, avec
  les prix de l'exploitant, et partagée par tout ce qui compte un coût ; seuls les tests
  la remplacent.
- **Advisor d'Anthropic** (ADR-207, étape 3) : outil serveur d'Anthropic
  (`advisor_20260301`) par lequel le modèle principal consulte le modèle d'escalade en
  cours de réponse. Offert si l'exploitant l'ouvre, chez Anthropic à son adresse
  officielle et pour une paire qu'Anthropic accepte (`llm/advisor.rs`). Décidé au
  premier appel du run et gardé inchangé, car changer les outils invaliderait le
  raisonnement du run ; retiré pour de bon à une borne, ou dès que le run a une
  escalade que le compte du tour d'Anthropic ignore (une consultation d'un tour
  précédent, un appel au modèle d'escalade), pour que la borne du run tienne ; le
  raisonnement qui lui était lié est alors abandonné plutôt que refusé ; jamais retiré
  tant qu'une consultation reste à faire, le tour en pause (`pause_turn`) ou le
  conseiller appelé à côté d'outils : la requête suivante le garde, sur le modèle
  principal, une fois par run au-delà du budget, et une étape de mission passe alors le
  relais sans point d'étape. Chaque consultation est une escalade, enregistrée avec le
  rôle « conseiller » au prix de son modèle (`runtime/advisor.rs`).
- **Routeur** (ADR-207, étape 2) : activé, il décide au début du run, une fois, le modèle
  de départ selon la règle de l'entreprise pour sa sorte (conversation, mission, tâche
  planifiée, déclencheur) : le principal, celui d'escalade, ou celui que nomme un
  classement. Le classement est un court appel au modèle principal, sans outil, qui ne
  lit que la demande (2 000 caractères au plus, en chaîne JSON) et doit répondre
  `{"niveau": "principal"}` ou `{"niveau": "escalade"}` : toute autre réponse ou un échec
  garde le modèle principal ; son coût entre dans le run et dans le budget d'escalade,
  épuisé il n'est pas fait (`runtime/routing.rs`). Une version de compétence peut
  demander le modèle d'escalade : chargée par `skill_read`, et lui seul, elle y fait
  passer le run avant son appel suivant, une fois par run, dans les mêmes bornes. La
  décision est gardée dans le point de reprise ; un run repris n'est pas routé de
  nouveau. Là où l'entreprise a réglé le choix du modèle de son service de
  décision (ADR-213, D1, `runtime/decided_routing.rs`), il est demandé avant le
  classement : actif, « escalade », ou « principal » avec une confiance sous le seuil,
  fait escalader ; « principal » confiant garde le modèle principal ; sans décision,
  le classement décide comme avant. Son coût entre dans le run.
- **Service de décision** (ADR-213, `agent/src/decision/`) : jugements courts et typés,
  plusieurs questions sur un même état : `noul` (probabilité du oui), `choice` (une
  option parmi 255 au plus) et `score` (un niveau parmi 10 au plus), avec probabilités et
  confiance. Deux moteurs en chaîne, chacun dans son délai : Jev de TypeSafe, si
  l'exploitant l'ouvre et que l'entreprise le choisit, sur sa clé (`jev.rs`, une version
  épinglée, jamais un alias), puis le modèle principal en JSON strict, l'état remis comme
  donnée non fiable, sa certitude (« faible », « moyenne », « forte ») traduite par une
  table fixe, ce qui n'est pas une probabilité calibrée (`main_model.rs`). Chaque réponse
  est vérifiée contre ses questions ; une réponse invalide est comptée et ne décide
  rien ; tous en échec, l'issue est « échouée » et l'usage applique la valeur prudente de
  son code : le service ne renvoie jamais d'erreur et ne bloque jamais un run
  (`service.rs`). L'état ne porte que les champs que l'usage déclare, chacun borné et
  tronqué explicitement, l'ensemble à 20 000 caractères (`question.rs`). La décision est
  journalisée (cible `mimorya::decision` : usage, moteur, modèle, réponses, latence,
  issue), jamais l'état. Chaque appel qui a répondu est compté au rôle « décision » : Jev
  sur la clé de l'entreprise, le modèle principal comme ses autres appels, sa fourniture
  demandée avant (`SupplyLimit`). Chaque usage est désactivé, observé (décidé et
  journalisé, sans effet) ou actif, avec son seuil ; une décision ne peut que rendre
  l'agent plus prudent. Fait : le service, ses moteurs, ses réglages et son essai (D0) ;
  le choix du modèle d'un run par le routeur (D1) ; le choix des compétences listées au
  départ d'un run (D2) : actif, le prompt système ne les liste plus et le premier tour
  liste celles que la décision retient, toutes sur un doute (`runtime/skill_choice.rs`,
  `services/runs/start_context.rs`), gardées dans le point de reprise pour ses
  sous-agents, `skill_read` chargeant toujours toute compétence active ; les données sensibles d'une mémoire personnelle ou d'une leçon (D3, `services/runs/memory_guard.rs`) : actif, une mémoire dite sensible ou illisible attend la validation de son propriétaire, une leçon dite sensible n'est pas gardée ; le type et la confidentialité d'un document déposé (D4, `decision/document_labels.rs`, `services/document_labels/`), hors de tout run, en arrière-plan après le dépôt ou un remplacement, sur son titre et ses trois premières pages : actif, un niveau plus strict appliqué aussitôt, un plus bas et le type proposés à qui peut écrire le document ; les actions sensibles (D5, `runtime/action_guard.rs`, `tool_calls/guard.rs`, `services/runs/action_guard.rs`) : avant qu'une action qui agit parte ou soit mise en validation, un port demande au service de décision ses signaux ; actif, une action autorisée seule et signalée ou illisible attend une validation, une action déjà mise en validation voit sa raison les dire (page « Validations » et, après « Pourquoi : », Slack, Telegram et Teams, ADR-252), jamais rien de levé ; les instructions cachées dans les contenus externes (D6, `runtime/content_screen.rs`, `tool_calls/screen.rs`, `services/runs/content_screen.rs`) : le résultat d'un outil qui rapporte un contenu externe est lu par un port avant le modèle ; actif, un contenu signalé lui est remis derrière un avertissement, marqué pour la personne, et le run, devenu suspect, met chaque action suivante en validation, comme les tours suivants de sa conversation et les étapes suivantes de sa mission, même la détection désactivée depuis (ADR-257, `services/runs/earlier_suspect.rs`) ; ce n'est pas une protection absolue ; le tri des e-mails entrants (D7) n'est pas livré, faute de flux entrant : sa conception est proposée dans l'ADR-213, à décider avec sa propre ADR.
- **Fourniture du modèle** (ADR-208) : un run est compté par les modèles de l'entreprise
  que son exécution a prises. Sur la clé de l'exploitant, avant chaque appel au modèle,
  le moteur demande si un appel de ce rôle peut encore partir (port `SupplyLimit`, relu en
  base) : au-delà du plafond mensuel ou du crédit, ou la fourniture retirée, le run
  s'arrête avant son appel suivant en disant pourquoi, un classement n'est pas demandé et
  une réponse n'est pas jugée par un modèle ; un sous-agent y est tenu comme son parent.
  Chaque juge est vérifié pour sa clé : le modèle des runs ne remplace pas au-delà un
  modèle de contrôle qui échoue, et son jugement est compté sur la clé des runs. Le port
  d'usage renvoie ce que chaque appel a coûté à l'entreprise : le run en garde le total à
  côté du coût réel (`RunUsageTotals.chargedMicros`), et son budget de coût le pèse
  (ADR-212).
  L'arrêt est tracé une fois par run (`model_supply.limited`, `runtime/supply.rs`).
