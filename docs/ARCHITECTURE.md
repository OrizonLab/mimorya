# Architecture technique

Statut : **référence vivante**. Toute évolution structurante est tracée dans
[DECISIONS.md](DECISIONS.md). Le statut d'implémentation de chaque brique est tenu dans
[ROADMAP.md](ROADMAP.md).

## 1. Vue d'ensemble

**Monolithe modulaire en Rust** (ADR-001, ADR-018), découpé en crates à frontières
nettes, avec une interface web Next.js ; déployé en trois processus issus du même dépôt :

```mermaid
flowchart LR
  subgraph Clients
    W[Navigateur<br/>Next.js]
    G[Passerelles<br/>Slack · Teams · e-mail<br/><i>phase 2</i>]
  end
  subgraph Plateforme
    WEB[web<br/>Next.js SSR]
    API[api<br/>Rust · axum · REST + SSE]
    WRK[worker<br/>exécutions longues,<br/>tâches planifiées]
  end
  subgraph Données
    PG[(PostgreSQL 16<br/>RLS · pgvector · FTS)]
  end
  subgraph Externes
    LLM[Fournisseurs LLM<br/>Anthropic · OpenAI-compatibles<br/>OpenRouter · local]
    MCP[Serveurs MCP]
    APPS[Applications métier<br/>ERP · CRM · agenda…]
  end
  W -->|/api/* même origine| WEB --> API
  G --> API
  API --> PG
  WRK --> PG
  API --> LLM
  WRK --> LLM
  API --> MCP
  WRK --> MCP
  WRK --> APPS
  API --> APPS
  API -->|un fichier déposé| EXT[mimorya-extract<br/>processus borné]
```

- **web** : interface Next.js (App Router). Le navigateur ne parle qu'à l'origine web ;
  `/api/*` est relayé vers l'API (cookies `SameSite=Lax`, pas de CORS en production).
- **api** : authentification, API REST, flux temps réel SSE, exécution des tours de
  conversation, webhooks entrants.
- **worker** : exécution des runs, reprises après interruption, tâches planifiées,
  étapes des missions longues (ADR-089). Dans
  les piles Docker,
  c'est un service distinct de l'API (ADR-087) ; en rôle `all`, par défaut et en
  développement, l'API exécute elle-même les runs en arrière-plan. Le worker reprend les
  runs qu'un arrêt a interrompus quand c'est sûr
  (ADR-053), prévient les responsables des demandes dont l'arrêt a perdu l'avis (ADR-070),
  et un balayage périodique marque en échec les runs restés sans
  progression et fait expirer les demandes de validation échues, leurs runs poursuivant
  sans l'action (ADR-061), leurs responsables relancés la veille (ADR-062). Chaque run
  s'exécute sous le bail de son exécuteur, renouvelé tant qu'il s'exécute ; celui dont le
  bail a expiré est repris sans attendre un redémarrage (ADR-083, premier lot du worker).
  Le worker est le même programme lancé avec un autre rôle (`MIMORYA_ROLE`, ADR-085) :
  `all` (par défaut : sert le HTTP et exécute), `api` (sert le HTTP ; les runs qu'il
  lance attendent en file) ou `worker` (exécute les runs en file et les tâches de fond).
  Plusieurs `api` et plusieurs `worker` peuvent tourner ensemble : chaque balayage qui ne
  doit tourner qu'une fois (demandes échues, relances, avis perdus, indexation, classement
  des documents déposés par le service de décision, ADR-213) prend un
  verrou consultatif PostgreSQL à son nom (ADR-086). Les
  caches que chaque processus garde (accès, modèle, modèle d'embeddings, connecteurs) se
  vident ensemble : une modification faite dans l'un est annoncée aux autres sur le canal
  PostgreSQL `mimorya_invalidations`.

Pourquoi pas des microservices : une équipe réduite, un domaine encore mouvant et des
transactions qui traversent plusieurs modules (autorisation + audit + exécution). Les
frontières de paquets permettent d'extraire un service plus tard si la charge l'exige.

## 2. Crates et dépendances

```
crates/                 Espace de travail Cargo (serveur)
  core/         Domaine pur : autorisation RBAC/ABAC, organigramme, autonomie,
                contrat d'outil, règles de mémoire, données de démo. Aucune E/S.
  db/           Migrations SQL (sqlx), RLS, transactions par entreprise, dépôts, seed
  agent/        Moteur agentique : fournisseurs LLM, boucle, PEP outils, budgets,
                vérification, outils mémoire et compétences
  connectors/   Contrat de connecteur, connecteur de démonstration, pont MCP (rmcp),
                API REST décrites par l'entreprise (ADR-112)
  extract/      Lecture des documents déposés (PDF, Word, texte), dans le processus
                `mimorya-extract`, jamais dans celui de l'API (ADR-095)
  api/          Serveur HTTP (axum) : sessions, routes, SSE, exécution des runs,
                binaires `mimorya-api`, `mimorya-admin` (exploitation, ADR-033),
                `mimorya-seed` (démonstration) et `mimorya-extract` (ADR-095)
apps/
  web/          Interface (Next.js, React, Tailwind) — seul paquet Node du dépôt
```

Règles de dépendance (imposées par les `Cargo.toml` : une dépendance non déclarée ne
compile pas) :

```mermaid
flowchart BT
  core
  db --> core
  agent --> core
  connectors --> core
  extract --> core
  api --> db & agent & connectors & extract & core
  web -. HTTP /api/* uniquement .-> api
```

- `core` n'effectue aucune E/S (dépendances : `serde`, `schemars`, `validator`,
  `regex`, `chrono`, `uuid`).
- `extract` ne lit que son entrée standard et n'écrit que sa sortie standard ; l'API ne
  l'appelle pas, elle lance le processus `mimorya-extract` qui le contient
  (`services/documents/extractor.rs`, ADR-095).
- `agent` ne connaît pas la base : il dépend de **ports** (`RunStore`, `MemoryStore`,
  `AuditSink`, `ApprovalStore`… dans `runtime/ports.rs`) implémentés par `api` sur les
  dépôts de `db`. Le moteur est ainsi testable en mémoire, sans base ni réseau
  (`ScriptedProvider`, `InMemoryPorts`, fonctionnalité `testing`).
- `web` ne partage aucun code avec le serveur : il consomme le contrat JSON de l'API.
  Ses types sont générés depuis les réponses et les corps de requêtes typés du serveur
  (`crates/api/src/contract` → `apps/web/lib/api/contract.ts`, ADR-036, ADR-039,
  ADR-040) : réponses, erreurs, événements du flux et corps de toutes les requêtes.

## 3. Pile technique retenue

| Domaine         | Choix                                                                                        | Justification                                                                                                                                                                       |
| --------------- | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Langage         | Rust (édition 2024) pour le serveur ; TypeScript (strict) pour l'interface                   | Sûreté mémoire, typage fort de bout en bout, performances et binaire unique à déployer (ADR-018). Python réservé à d'éventuels traitements spécialisés (OCR, ML) en service annexe. |
| Frontend        | Next.js 16, React 19, Tailwind CSS 4                                                         | Standard du marché, SSR, responsive, écosystème de composants accessible.                                                                                                           |
| API             | axum 0.8 + tokio                                                                             | Standard de l'écosystème Rust, middlewares composables, SSE natif (ADR-006, ADR-018).                                                                                               |
| Base            | PostgreSQL 16                                                                                | Transactions, JSONB, RLS pour l'isolation, FTS, extensions ; une seule base à opérer pour une PME (ADR-003).                                                                        |
| Vectoriel       | pgvector (HNSW, cosinus, 1024 dims) + FTS PostgreSQL                                         | Recherche hybride sans infrastructure supplémentaire (ADR-004).                                                                                                                     |
| Accès base      | sqlx 0.8 (requêtes SQL paramétrées) + migrations SQL versionnées                             | SQL explicite, compatible RLS (`set_config` transactionnel), migrations lisibles (ADR-008 remplacé par ADR-018).                                                                    |
| Validation      | serde + schemars + validator                                                                 | Une seule structure Rust donne le JSON Schema montré au modèle et la validation stricte des entrées (outils, API).                                                                  |
| Files d'attente | PostgreSQL (`FOR UPDATE SKIP LOCKED`, baux)                                                  | Pas de composant supplémentaire en MVP ; Redis/pg-boss évalués à la montée en charge (ADR-005, ADR-012).                                                                            |
| LLM             | Adaptateurs maison sur HTTP (`reqwest`) : Anthropic Messages (flux SSE) et OpenAI-compatible | Contrôle fin des appels d'outils, du cache, du coût et du routage ; OpenAI-compatible couvre OpenRouter, Gemini, Mistral, Ollama, vLLM (ADR-007).                                   |
| MCP             | `rmcp` (SDK Rust officiel, client)                                                           | SDK officiel ; transports stdio (privé) et Streamable HTTP (SaaS).                                                                                                                  |
| Mots de passe   | Argon2id (crate `argon2`, paramètres OWASP)                                                  | Recommandation OWASP (ADR-009).                                                                                                                                                     |
| SSO             | `openidconnect` (OpenID Connect : découverte, PKCE, vérification du jeton d'identité)        | Bibliothèque éprouvée plutôt qu'une vérification de jetons faite main ; branchée sur le client HTTP durci des connecteurs (ADR-063).                                                |
| Tests           | `cargo test` (unitaires) + tests d'intégration sur PostgreSQL réel (`cargo test-int`)        | Un seul outil, exécution en série des suites qui partagent la base de test ; en CI, binaires construits une fois et répartis en lots, chacun avec sa base (ADR-199).                |
| Observabilité   | Logs structurés (`tracing`), identifiant de requête ; OpenTelemetry en phase 3               | Exploitable tout de suite, standard ouvert ensuite.                                                                                                                                 |
| Conteneurs      | Docker + docker-compose (dev, déploiement privé simple)                                      | Reproductible ; Kubernetes seulement si nécessaire.                                                                                                                                 |

## 4. Flux principaux

### 4.1 Tour de conversation

```mermaid
sequenceDiagram
  participant U as Utilisateur
  participant A as API
  participant Z as Autorisation (core)
  participant E as Moteur agent
  participant L as LLM
  participant T as Outil / connecteur
  participant D as PostgreSQL
  U->>A: POST /conversations/:id/messages (cookie de session)
  A->>D: session → utilisateur, entreprise (SET LOCAL app.tenant_id)
  A->>Z: sujet (rôles, périmètres, attributs)
  A->>D: crée run (status=running) + message utilisateur
  A-->>U: 202 + run_id ; U s'abonne au flux SSE du run
  loop jusqu'à réponse finale ou budget épuisé
    E->>L: contexte (consignes fixes, contexte orga, mémoires autorisées, outils visibles)
    L-->>E: texte et/ou appels d'outils
    E->>Z: PEP : permissions requises + autonomie
    alt autorisé
      E->>T: exécute (périmètre de données lié au sujet)
      T-->>E: résultat (balisé « donnée non fiable » ; compétence chargée : « procédure de l'entreprise », ADR-052)
    else validation requise
      E->>D: crée approval, run → awaiting_approval
    else refusé
      E-->>L: refus motivé (le modèle s'adapte)
    end
    E->>D: événements, audit, usage
    E-->>U: événements SSE (étapes, outils, texte)
  end
  E->>E: vérification (ancrage des sources + critères), correction bornée
  E->>D: message final, mémoire proposée, statut
```

### 4.2 Mission longue et reprise

1. Un processus `api` crée le run (ou le relance après une décision) en statut `queued`,
   l'inscrit dans son journal (`run_queued`, affiché « En file ») et réveille le worker
   (canal `mimorya_run_queue`) ; en rôle `all`, il l'exécute lui-même (ADR-085).
2. Un worker le réserve (`FOR UPDATE SKIP LOCKED`, bail `lease_expires_at`).
3. Chaque étape est **persistée** (messages, événements, état) : en cas d'arrêt, un
   autre worker reprend au dernier point de contrôle une fois le bail expiré, quand rien
   d'autre qu'une lecture n'était en cours (ADR-053). Le bail est pris dans la
   transaction qui fait passer le run à `running` et renouvelé toutes les 20 s ; un run
   dont le bail a expiré, ou qui n'en a jamais eu, est repris dans la minute, au
   démarrage d'un worker comme ensuite, par celui qui le verrouille le premier (ADR-083,
   ADR-086). Chaque écriture de l'exécuteur sur le run (journal, état, demandes, issue)
   verrouille le run tant qu'il porte son bail : un exécuteur qui l'a perdu s'arrête sans
   rien écrire ni appeler de plus ; seuls l'audit, la consommation et l'appel d'outil
   terminé, qui disent ce qui s'est passé, s'enregistrent sans condition (ADR-086).
4. Une validation humaine met le run en `awaiting_approval` ; la décision le remet en
   file.
5. Les tâches planifiées créent des runs à heure fixe (ADR-080).
6. Une **mission** (ADR-089) avance par étapes, chacune un run de sa conversation, en
   file : son budget d'étape atteint, l'étape se termine sur un point d'étape et, dans
   la même transaction, met la suivante en file tant que les limites de la mission le
   permettent ; la réponse finale, revue au regard de ses critères, la clôt. Son auteur
   peut l'arrêter : l'étape en cours perd son statut et son bail, et son exécuteur
   s'arrête sans rien écrire de plus. Il est prévenu par e-mail d'une étape qui attend
   sa validation et, par la passe de chaque minute, de sa fin, sauf s'il l'a arrêtée
   (ADR-091) ou a choisi de ne pas recevoir ces e-mails (ADR-094).

### 4.3 Connexion par le fournisseur d'identité de l'entreprise (ADR-063)

```mermaid
sequenceDiagram
  participant N as Navigateur
  participant A as API
  participant F as Fournisseur (Microsoft 365…)
  N->>A: POST /api/auth/sso/discover (e-mail)
  A-->>N: fournisseur de l'entreprise du compte, ou aucun
  N->>A: POST /api/auth/sso/start
  A->>F: découverte (émetteur, clés), gardée une heure (ADR-065)
  A-->>N: adresse d'autorisation + cookie de tentative scellé
  N->>F: connexion de la personne
  F-->>N: redirection vers /api/auth/sso/callback (code, state)
  N->>A: retour + cookie de tentative
  A->>F: échange du code (PKCE, secret client)
  A->>A: jeton vérifié, compte relié ou retrouvé, session ouverte
  A-->>N: 303 vers /chat (ou /login?sso=echec)
```

## 5. Moteur agentique et mémoire

Détaillés dans [AGENT_ENGINE.md](AGENT_ENGINE.md). En résumé :

- boucle **planifier → agir → observer → vérifier → corriger** bornée par des budgets
  (étapes, tokens, coût, durée) ;
- **PEP** (point d'application des politiques) sur chaque appel d'outil ;
- **sous-agents** avec plafond de permissions strictement inclus dans celui du parent ;
- mémoire à **quatre espaces** (personnel, unité, entreprise, expérience), recherche
  hybride FTS + vecteurs **pré-filtrée par les autorisations** ;
- **compétences** au format `SKILL.md` (compatible agentskills.io), versionnées,
  évaluées, activées après validation humaine, réversibles.

## 6. Connecteurs et outils

- Un **connecteur** déclare : ses permissions métier (ex. `intervention:read`), ses
  outils (structure d'entrée validée, niveau de risque, permissions requises), sa
  configuration et ses secrets.
- Une **instance de connecteur** est activée par entreprise, avec sa configuration, ses
  secrets chiffrés, sa table de correspondance permissions/risques et son journal.
- **MCP** : un pont transforme chaque outil d'un serveur MCP en outil de la plateforme.
  Les serveurs MCP ignorent tout de nos utilisateurs : l'administrateur **associe**
  chaque outil MCP à des permissions et à un niveau de risque (par défaut `write`,
  donc soumis à validation) ; les résultats sont traités comme non fiables. Une
  entreprise ajoute ses serveurs en HTTPS depuis l'administration, après les avoir
  essayés si elle le souhaite (ADR-050) ; le serveur ne les joint qu'à des adresses
  publiques (ADR-025). Les politiques d'un connecteur ne
  portent que sur ses propres outils. Les connecteurs démarrent en parallèle ; une
  panne (serveur, jeton, politiques, noms d'outils en collision) n'écarte que son
  connecteur, et un échec est mémorisé une minute. Un démarrage tourne en
  arrière-plan, une tentative par minute pour un serveur muet, partagée par les runs
  qui l'attendent (ADR-049) : seul le tour d'une personne ne l'attend que sa patience
  (5 s par défaut), puis s'en passe, le démarrage servant aux tours suivants ; les
  runs que personne n'attend (reprise après une validation, déclencheur, mission,
  tâche planifiée, évaluation) attendent son issue, du délai de démarrage au plus
  (ADR-177). Un appel est borné
  à 20 s ; après un appel échoué sans réponse du serveur, un ping suit, et une session
  dont le serveur n'y répond pas est démarrée de nouveau par le run suivant, ou retenue
  indisponible une minute si elle a pris fin dans sa première minute, sa fin étant datée
  (ADR-163, ADR-164, ADR-165). L'état (« Non testé », « Opérationnel »,
  « En erreur ») et la dernière erreur, jeton masqué, sont affichés à
  l'administrateur.
- **API REST** : une entreprise décrit une API opération par opération (méthode, chemin,
  paramètres typés) ; chaque opération devient un outil `rest_<préfixe>_<opération>`,
  soumis aux mêmes règles qu'un outil MCP (`connector:use`, `write` par défaut,
  association par l'administrateur, résultats non fiables, adresses publiques). La
  requête ne sort jamais du chemin écrit, la personne qui valide la lit entière, et la
  réponse lue par le modèle est bornée, jeton masqué (ADR-112). Ses opérations peuvent
  être lues d'une description OpenAPI 3 en JSON (une description YAML est convertie
  dans le navigateur de l'administrateur, ADR-115), que les administrateurs cochent et
  relisent dans le formulaire avant d'en déclarer : rien n'est téléchargé, enregistré
  ni appelé à la lecture (ADR-114). Ce
  que partagent les serveurs MCP et les API REST (réseau, préfixe, jeton, masquage) est
  dans `connectors::outbound`.
- **Microsoft 365** : l'entreprise déclare son application de l'annuaire Microsoft Entra
  (une par entreprise, secret scellé) ; chaque personne y relie elle-même sa boîte et
  son agenda avec des permissions déléguées seulement, jamais d'application. Le jeton
  d'identité doit nommer son propre compte, et le jeton de renouvellement est scellé
  dans sa liaison (`account_links`) (ADR-116). Ses outils (`m365_mail_search`,
  `m365_mail_read`, `m365_calendar_events`) lisent avec le jeton d'accès de la personne
  servie, que le port `LinkedAccounts` du contexte d'outil leur donne : renouvelé depuis
  sa liaison, gardé jusqu'à peu avant son expiration, la liaison retirée si Microsoft ne
  l'honore plus ; jamais celui d'un autre, et aucun pendant une évaluation (ADR-117).
  Chacun relie son compte dans « Mon compte », l'application se déclare dans
  « Connecteurs » (ADR-118). Si l'entreprise le permet, `m365_mail_send` et
  `m365_calendar_event_create` envoient un e-mail et créent un rendez-vous au nom de la
  personne, toujours validés, exactement tels que validés, une seule fois ; chaque outil
  dit les permissions dont il a besoin, et une liaison qui ne les accorde pas n'atteint
  pas Microsoft (ADR-119). L'écriture se permet dans le formulaire de l'application, et
  « Mon compte » dit les permissions à accorder en reliant de nouveau son compte
  (ADR-120).
- **Google Workspace** : l'entreprise déclare son client OAuth de Google Cloud (un par
  entreprise) ; chaque personne y relie son compte Workspace de la même façon, avec des
  permissions déléguées seulement (Gmail et agenda), jamais de délégation à l'échelle du
  domaine. Le jeton d'identité doit porter une adresse vérifiée par Google dans le
  domaine Workspace du compte, et égale à celle de la personne. Ce qui change d'un
  fournisseur à l'autre (permissions, paramètres de connexion, preuve du compte) est
  porté par `LinkKind` dans le cœur ; le reste est commun (ADR-121). Ses outils
  (`google_gmail_search`, `google_gmail_read`, `google_calendar_events`) lisent avec le
  jeton d'accès de la personne servie, comme ceux de Microsoft 365, dont ils partagent
  le client borné et les règles (`connectors::delegated`, ADR-122). Si l'entreprise le
  permet, `google_gmail_send` et `google_calendar_event_create` envoient un e-mail et
  créent un rendez-vous au nom de la personne, toujours validés et exécutés une fois
  tels que validés ; l'e-mail et le rendez-vous, leurs règles et leur description sont
  ceux de Microsoft 365 (`delegated`), le message envoyé à Gmail est écrit par la
  plateforme (ADR-123). Chacun relie son compte dans « Mon compte », au nom de son
  fournisseur ; le client se déclare et se règle dans « Connecteurs » (ADR-124).
- **Messagerie standard** (IMAP, SMTP, CalDAV) : l'entreprise déclare une fois ses
  serveurs, sans secret (`mail_server`) ; chaque personne y relie son compte dans « Mon
  compte », vérifié sur IMAP puis SMTP, son mot de passe scellé pour elle seule
  (`mail_accounts`). Les connexions passent par la couche réseau des connecteurs, TLS
  obligatoire. Les outils `mail_search` et `mail_read` lisent la boîte de la personne
  servie : le port `LinkedAccounts` leur ouvre son compte pour un appel, avec les
  serveurs lus avec lui. Si l'entreprise le permet, `mail_send` envoie un e-mail depuis
  sa boîte, toujours validé et exécuté une fois tel que validé : l'expéditeur est choisi
  par la plateforme (l'identifiant relié, ou l'adresse de la personne), le texte écrit
  par elle comme pour Gmail, et ce que l'on sait d'un échec est dit (« rien n'est
  parti » ou « peut-être parti »). Si l'entreprise a déclaré un agenda CalDAV,
  `mail_calendar_events` en lit les rendez-vous en HTTPS, sur ce seul serveur (client
  WebDAV minimal sur le client HTTP durci, XML lu par quick-xml, iCalendar lu par la
  plateforme) ; la liaison d'un compte le vérifie aussi. Si l'entreprise permet aussi
  l'écriture, `mail_calendar_event_create` y crée un rendez-vous validé : iCalendar
  écrit par la plateforme, déposé comme objet nouveau dans l'agenda que le serveur désigne pour les rendez-vous nouveaux (RFC 6638) s'il en prend, sinon dans le premier de ceux-là que possède le principal du compte (`DAV:owner`, RFC 3744), sinon dans le premier agenda où le compte peut écrire, ou dont le serveur ne dit pas les droits (sa réponse décidant),
  invitations envoyées par le serveur lui-même (RFC 6638) ou rien de créé.
  L'administration déclare la messagerie dans « Connecteurs » (ADR-205).
- **Passerelle Slack** : une passerelle de conversation n'est pas un connecteur, elle
  n'apporte aucun outil (table `gateways`). L'entreprise déclare son application Slack
  (une par entreprise) : son jeton de bot, essayé auprès de Slack avant d'être gardé, et
  son secret de signature, scellés. Slack envoie les événements de son espace de travail
  à `/api/gateways/slack/{id}` : la signature de l'application est leur seule preuve,
  avant toute session (troisième exception à l'en-tête des requêtes du navigateur).
  Une personne qui écrit à l'application reçoit dans Slack un lien vers son compte,
  scellé, valable quinze minutes ; ouvert dans sa session, il relie son identité Slack
  si Slack dit que cet utilisateur est de l'espace de travail de l'entreprise et a
  l'adresse de son compte (`gateway_identities`, ADR-125). La page du lien
  (`/account/gateway-link`, hors du cadre de l'application, le code dans le fragment de
  l'adresse) montre ce qu'il relie, puis le relie ; la passerelle se déclare dans
  « Connecteurs » et chacun voit et retire son identité dans « Mon compte » (ADR-126).
  Une personne reliée parle ensuite à l'agent dans Slack (ADR-127) : son message hors de
  tout fil ouvre une conversation à elle, tenue dans le fil qu'il commence
  (`gateway_threads`), ses réponses dans le fil la poursuivent ; le run, lancé en son nom
  sur le canal `slack`, s'exécute comme un tour de l'application. Sa fin ou sa pause
  (l'événement `run_finished` de son journal) est écrite dans le fil par un passage de
  quelques secondes des processus qui exécutent les runs, un à la fois, une seule fois
  chacune (`gateway_replies`) : la réponse en balisage Slack, coupée si trop longue, avec
  le lien de la conversation, ou la validation à donner dans l'application ; une action
  qui attend la validation de la personne elle-même, sans effet hors de l'entreprise et
  réversible, s'y valide ou s'y refuse avec ses boutons, ses paramètres exacts montrés
  entiers, que Slack envoie à la même adresse ; toute autre se valide dans l'application
  (ADR-129). Le responsable, ou son remplaçant, relié à la passerelle reçoit un message
  direct des demandes qui l'attendent, par un passage des mêmes processus, une fois
  chacune (`gateway_approval_notices`), avec les mêmes boutons pour celles qui se
  valident dans Slack (ADR-130). Avant que rien ne soit dit ni lancé, Slack confirme
  que la conversation directe d'un message ou d'un bouton est bien celle de qui
  l'envoie (`conversations.info`, ADR-131). Les permissions du jeton de l'application
  (`x-oauth-scopes`) sont lues à sa déclaration, un jeton sans l'une de celles demandées
  refusé, gardées et vérifiées à la demande depuis la carte de la passerelle (ADR-132). Dans
  l'application, la conversation se montre tenue dans Slack : marquée dans la liste,
  chaque message écrit dans Slack marqué, une note disant où chacun reçoit sa réponse
  (`ConversationSummary.gateway`, ADR-128).
- **Bot Telegram** (ADR-133) : l'entreprise déclare aussi son bot Telegram (un par
  entreprise), son jeton essayé auprès de Telegram ; la plateforme dit à Telegram
  d'envoyer ses mises à jour à l'adresse de la passerelle avec un secret qu'elle fait,
  seule preuve de chaque mise à jour (`/api/gateways/telegram/{id}`). Telegram ne
  prouvant aucune adresse, une personne relie son compte depuis sa session : un code
  qu'elle demande, renvoyé par Telegram depuis la conversation privée de qui ouvre le
  lien, accepté là par qui le bot a dit à quel compte il le relierait, puis confirmé
  dans sa session. Une personne reliée parle ensuite à l'agent dans sa conversation
  privée avec le bot (ADR-135) : une conversation à la fois, poursuivie jusqu'à
  `/nouvelle`, ses runs lancés en son nom sur le canal `telegram`, chaque fin ou pause
  écrite là par la même passe que pour Slack, dans le HTML que Telegram lit, avec le
  lien de la conversation, marquée « Telegram » dans l'application. Ce qui attend sa
  propre validation s'y valide avec les boutons de la pause, quand l'action ne sort
  pas de l'entreprise et peut être défaite (ADR-136). Le responsable, ou son
  remplaçant, relié au bot y est prévenu des demandes qui l'attendent par le même
  passage que dans Slack, une fois par passerelle (`gateway_approval_notices`, clé de
  la demande et de la passerelle), avec les mêmes boutons (ADR-137).
- **Bot Teams** (ADR-138, ADR-139) : l'entreprise déclare aussi son bot Teams dans
  « Connecteurs » (un bot Azure, un par entreprise) : son application, l'annuaire
  Microsoft Entra commun au bot et aux personnes, son secret client essayé auprès
  d'Entra ; sa carte donne le point de terminaison de messagerie à saisir dans le bot
  Azure. Microsoft envoie chaque activité
  au point de terminaison de la passerelle (`/api/gateways/teams/{id}`) avec un jeton
  que signe le Bot Framework, seule preuve de l'activité, vérifié avec les clés qu'il
  publie (gardées un jour). Le bot répond au service Teams de l'activité, s'il est de
  Microsoft, avec un jeton qu'Entra lui donne. Une personne relie son identité Teams
  par le lien que le bot lui envoie, confirmé dans sa session quand Teams dit que le
  membre de la conversation a l'adresse du compte, dans l'annuaire de l'entreprise ;
  elle la voit et la retire dans « Mon compte ». Une personne reliée parle ensuite à
  l'agent dans sa conversation personnelle avec le bot (ADR-140), comme dans Telegram :
  une conversation à la fois, poursuivie jusqu'à `/nouvelle` (commandes lues par le
  module que les deux services partagent, `core/src/gateways/command.rs`), ses runs
  lancés en son nom sur le canal `teams`, chaque fin ou pause écrite là par la même
  passe, en Markdown de Teams (`teams::from_markdown`), au service Teams d'où elle a
  écrit en dernier (`gateway_threads.service_url`), avec le lien de la conversation,
  marquée « Teams » dans l'application. Ce qui attend sa propre validation s'y valide
  avec les boutons d'une carte adaptative, quand l'action ne sort pas de l'entreprise et
  peut être défaite (ADR-141) ; la plateforme garde chaque carte écrite et les demandes
  qu'elle montre (`gateway_cards`), seul ce qu'elle montre se décide, et la carte est
  réécrite une fois décidée. Le responsable, ou son remplaçant, relié au bot y est
  prévenu des demandes qui l'attendent, celles qui se valident hors de l'application
  sur une carte de même (ADR-142), dans la conversation où le bot l'a vu en dernier,
  gardée avec son identité (`gateway_identities.service_url`, `conversation_id`).
- Les secrets ne transitent jamais par le contexte du modèle ni par les journaux.

Connecteurs prévus : démonstration (MVP), MCP générique (MVP), déclencheurs (ADR-109),
REST générique (ADR-112),
e-mail (IMAP/SMTP, Microsoft Graph, Gmail), agendas, Slack/Teams/Telegram/Discord
(passerelles conversationnelles), Google Workspace / Microsoft 365, bases SQL en lecture,
GED, navigateur automatisé en bac à sable (phase 2+).

## 7. Isolation multi-entreprises

Défense en profondeur (détails : [SECURITY.md](SECURITY.md)) :

1. **Applicative** : chaque requête est exécutée dans une transaction qui positionne
   `app.tenant_id` ; les dépôts filtrent systématiquement par entreprise.
2. **Base** : **Row-Level Security** sur toutes les tables métier ; l'application se
   connecte avec un rôle **sans** `BYPASSRLS` et non propriétaire des tables. Sans
   `app.tenant_id`, aucune ligne n'est visible. Les clés étrangères entre tables
   d'entreprise comparent `(tenant_id, id)` : une ligne ne peut pointer, par une clé
   étrangère, vers celle d'une autre entreprise (ADR-167) ; le run qu'une entrée
   d'audit nomme est vérifié de même à son écriture, par un déclencheur qui le laisse
   partir ensuite avec sa conversation (ADR-186).
3. **Moteur** : `AuthorizationEngine.check` refuse toute ressource d'une autre
   entreprise avant toute autre règle.
4. **Tests** : suites d'intégration qui tentent des lectures croisées et des références
   croisées.

## 8. Temps réel

SSE (`text/event-stream`) pour suivre un run : simple, compatible proxys HTTP,
reprise via `Last-Event-ID` (événements numérotés en base). Le processus qui enregistre
un événement le diffuse à ses abonnés en mémoire et l'annonce aux autres sur le canal
PostgreSQL `mimorya_run_events`, dans la transaction qui l'enregistre ; chacun relit
alors l'événement dans le journal du run, dans l'entreprise de l'abonné qui le suit. Les
fragments de texte du modèle voyagent dans l'avis lui-même, quand un autre processus
écoute. Le canal est commun aux entreprises (ADR-084, SECURITY.md §3). Redis ne viendrait
qu'au-delà de ce que PostgreSQL tient.

## 9. Couche LLM

- Interface unique `LlmProvider.complete({system, messages, tools, …})` → texte, appels
  d'outils, usage (tokens, coût estimé).
- Adaptateurs : **Anthropic** (natif), **OpenAI-compatible** (OpenAI, OpenRouter,
  Gemini via point d'accès compatible, Mistral, Ollama, vLLM), **script** (tests
  déterministes).
- **Routage** par classe de tâche (`chat`, `planning`, `verification`, `summarize`,
  `embedding`) configurable par entreprise, avec contraintes de confidentialité
  (ex. « données confidentielles → modèle local uniquement », phase 2). Fait : la
  vérification, par le modèle de contrôle que l'entreprise choisit (ADR-108), celui
  des conversations jugeant à sa place si son appel échoue dans un run.
- **Embeddings** : `EmbeddingProvider` (adaptateur compatible OpenAI `/embeddings` :
  Mistral, OpenAI, serveurs listés par l'exploitant), choisi par l'entreprise et
  désactivé par défaut (ADR-074) ; vecteurs de 1024 dimensions calculés en arrière-plan
  pour les mémoires actives, et pour chaque demande au moment de chercher.
- Suivi des coûts : chaque appel enregistre fournisseur, modèle, rôle (principal,
  escalade, classement, conseiller, contrôle, décision), tokens et coût estimé dans
  `usage_records`, avec la formule sous laquelle il est fait et, sur la clé de
  l'exploitant, son montant refacturé (ADR-208).
- **Formules de fourniture du modèle** (ADR-208) : la clé de l'entreprise (formule 1), la
  clé de l'exploitant dans un plafond mensuel (formule 2) ou contre un crédit prépayé
  (formule 3). Le modèle de la plateforme ne sert que les formules 2 et 3 ; l'exploitant
  les attribue, avec le plafond, le coefficient de refacturation et les crédits, par
  `mimorya-admin` et le rôle propriétaire, l'application ne faisant que les lire
  (`services/llm/supply.rs`, chargées avec les modèles de l'entreprise). Au-delà du
  plafond ou du crédit, aucun run n'est lancé et un run en cours s'arrête avant son appel
  suivant (`services/llm/limits.rs`, port `SupplyLimit` du moteur). L'entreprise lit sa
  formule, son plafond ou son crédit et ses versements dans « Modèle d'IA »
  (`services/admin/model_supply.rs`), et sa consommation au montant refacturé, ces deux
  écrans sans le coût réel ni le coefficient (ADR-210). Le moteur compte pour chaque run
  ce que l'entreprise a payé, que lui renvoie le port d'usage : budgets, missions,
  évaluations et export le pèsent et le montrent (ADR-212). Fait : les formules, les commandes et le compte
  de chaque appel (étape 0), les limites (étape 1), l'escalade en formules 2 et 3
  (étape 2, ADR-209), les écrans et les alertes aux administrateurs, chaque minute par la
  maintenance (`services/supply_alerts/`, étape 3, ADR-211).
- **Escalade de modèle** (ADR-207) : un modèle plus puissant, chez le fournisseur des
  runs de l'entreprise (le sien, ou celui de la plateforme sur la clé de l'exploitant en
  formule 2 ou 3, ADR-209, compté aussi dans le plafond ou le crédit), appelé quand un
  mécanisme le demande, dans un budget mensuel et un
  nombre d'escalades par run (réglages, escalade après échec du contrôle et routeur en
  amont faits, ce dernier selon la sorte du run, un classement de la demande ou une
  compétence chargée ; advisor d'Anthropic fait, offert si l'exploitant l'ouvre, chez
  Anthropic à son adresse officielle, ses consultations comptées comme des escalades).

## 10. Observabilité et exploitation

- Logs structurés (`tracing`) avec `request_id` et `run_id` ; **jamais** d'en-têtes,
  de secrets, de mots de passe, de jetons ni de contenu de message.
- Journal d'audit métier séparé (table `audit_log`, en ajout seul, ses places de plus de
  cinq ans seules supprimées en tête de chaîne, ADR-198), chaîné par entreprise :
  chaque entrée scellée après coup sous une clé dérivée de la clé maître, la chaîne
  vérifiée par `mimorya-admin verify-audit` (ADR-178) ou, pour la sienne, par qui lit le
  journal de toute l'entreprise, depuis l'administration (ADR-179) ; lu par le SIEM de
  l'entreprise avec un jeton d'export, page après page dans l'ordre de la chaîne (ADR-181).
- Événements de run persistés : rejouables pour le support et l'analyse.
- Phase 3 : OpenTelemetry (traces), métriques Prometheus, tableaux de bord
  d'exploitation, alertes de coût.

## 11. Déploiement

| Mode          | Description                                                                                                                                                                               |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Développement | `docker compose up db` + `cargo run --bin mimorya-api` / `pnpm dev:web`                                                                                                                   |
| Privé (PME)   | `docker compose` : web, api (rôle `api`), worker(s) (ADR-087), PostgreSQL ; sauvegardes `pg_dump` chiffrées (ADR-166), archive continue des WAL et sauvegarde de base chiffrées (ADR-206) |
| SaaS          | Même image en rôles `api` (plusieurs) et `worker` (ADR-085), PostgreSQL managé, montée en charge de l'API                                                                                 |

Configuration exclusivement par variables d'environnement (voir `.env.example`).
Les secrets d'infrastructure (clé maître de chiffrement, clés LLM) viennent de
l'environnement ou d'un gestionnaire de secrets ; ceux des entreprises sont stockés
chiffrés en base.

## 12. Analyse de Hermes Agent (Nous Research)

Analyse réalisée sur le dépôt `NousResearch/hermes-agent` (commit `bb834a2`, v0.22.x).

**Constat** : licence **MIT** (Copyright 2025 Nous Research) — réutilisation commerciale
permise avec mention. Projet Python d'environ 1 M de lignes hors tests, état sur disque
(fichiers + SQLite), conçu explicitement comme **agent personnel mono-utilisateur**
(« Hermes Agent is a single-tenant personal agent » — SECURITY.md du projet) : ni
entreprise, ni utilisateurs, ni RBAC ; la frontière de sécurité revendiquée est le
système d'exploitation. Certains éléments du catalogue de plugins sont sous GPL/AGPL
(à exclure).

| Mécanisme Hermes                                                                                            | Décision                     | Adaptation                                                                                                                                                                                                        |
| ----------------------------------------------------------------------------------------------------------- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Boucle agentique (`run_conversation`, budgets d'itérations, classification d'erreurs, repli de fournisseur) | **Concept repris**           | Réimplémentée en Rust, avec PEP, budgets de coût, persistance et reprise.                                                                                                                                         |
| Compression de contexte (élagage des sorties d'outils, protection tête/queue, résumé par modèle auxiliaire) | **Concept repris**           | Résumé des messages anciens de chaque conversation par le modèle de l'entreprise, rejoué comme une donnée (ADR-145) ; prompt système stable pour le cache fournisseur ; aucun élagage dans un run, en ajout seul. |
| Mémoire `MEMORY.md` / `USER.md` bornée, chargée en début de session                                         | **Concept repris**           | Devient la mémoire personnelle bornée ; plus espaces d'équipe/entreprise/expérience, en base, filtrés par autorisation.                                                                                           |
| Recherche dans les sessions passées (SQLite FTS5)                                                           | **Concept repris**           | FTS PostgreSQL + pgvector, filtrée par utilisateur.                                                                                                                                                               |
| Skills `SKILL.md` + chargement progressif (liste → contenu → références)                                    | **Format adopté**            | Compatibilité agentskills.io, extensions sous `metadata.mimorya.*`, versions en base, évaluations, validation humaine.                                                                                            |
| Création/patch autonome de skills, revue post-tour, « curator » qui archive                                 | **Concept repris, encadré**  | Propositions en statut `draft`/`candidate`, jamais actives sans validation ; aucune skill ne porte de permission.                                                                                                 |
| Délégation (`delegate_task`, outils interdits aux enfants, profondeur 1, parallélisme borné)                | **Concept repris**           | Sous-agents en runs enfants persistés, plafond de permissions ⊆ parent.                                                                                                                                           |
| Registre d'outils, toolsets, approbation des commandes dangereuses                                          | **Concept repris**           | Contrat d'outil typé avec niveau de risque ; approbations liées aux niveaux d'autonomie ; pas de shell libre.                                                                                                     |
| Client MCP (stdio, HTTP, OAuth)                                                                             | **Concept repris**           | SDK MCP Rust officiel (`rmcp`) ; association permissions/risques par l'administrateur.                                                                                                                            |
| Passerelles (Telegram, Discord, Slack, e-mail…) et clé de session par plateforme                            | **Concept repris** (phase 2) | Identité de canal **liée à un compte utilisateur** ; permissions identiques à celles du web.                                                                                                                      |
| Cron (`jobs.json`, tick 60 s)                                                                               | **Concept repris** (phase 2) | Tâches en base, exécutées par les workers, appartenant à un utilisateur.                                                                                                                                          |
| Abstraction fournisseurs (format OpenAI interne, Anthropic natif, OpenRouter)                               | **Concept repris**           | Même approche : adaptateur natif Anthropic + OpenAI-compatible.                                                                                                                                                   |
| Code Python, stockage fichiers/SQLite, état global de processus                                             | **Non réutilisé**            | Incompatible avec le multi-entreprises, l'isolation et le passage à l'échelle.                                                                                                                                    |

**Option écartée** : exécuter une instance Hermes par entreprise derrière son API
compatible OpenAI. Cela réutiliserait le code mais au prix d'une isolation par
conteneur coûteuse, d'une mémoire partagée entre utilisateurs d'une même instance et
d'aucun contrôle fin des permissions — incompatible avec les exigences de ce produit.
Le contenu des skills MIT/Apache d'Hermes pourra être importé (avec attribution) une
fois le format compatible en place.

## 13. Contraintes et risques majeurs

| Risque                                                                         | Impact   | Mesures                                                                                           |
| ------------------------------------------------------------------------------ | -------- | ------------------------------------------------------------------------------------------------- |
| Fuite de données entre entreprises                                             | Critique | RLS + filtrage applicatif + tests d'isolation systématiques ; rôle base sans `BYPASSRLS`.         |
| Fuite entre utilisateurs d'une même entreprise (via mémoire, recherche, agent) | Critique | Pré-filtrage des recherches par périmètre, mémoire personnelle non partagée, plafond agent.       |
| Injection de prompt (documents, e-mails, résultats d'outils)                   | Élevé    | Autorisations hors modèle, données balisées non fiables, validations, permissions non délégables. |
| Actions erronées à impact externe                                              | Élevé    | Niveaux d'autonomie, validations, risques déclarés par outil, journal d'audit.                    |
| Hallucinations dans les synthèses                                              | Élevé    | Vérification d'ancrage (identifiants cités ∈ sources), critères de réussite, sources affichées.   |
| Dérive des coûts LLM                                                           | Moyen    | Budgets par run, quotas par entreprise, routage vers modèles économiques, suivi d'usage.          |
| Dépendance à un fournisseur LLM                                                | Moyen    | Abstraction fournisseurs, routage configurable, support des modèles locaux.                       |
| Régression d'une compétence auto-améliorée                                     | Moyen    | Versions, évaluations, non-régression, retour arrière, validation humaine.                        |
| Conformité RGPD (sous-traitants LLM hors UE, conservation)                     | Élevé    | Choix de fournisseurs/régions par entreprise, minimisation, rétention, export/suppression, DPA.   |
| Complexité excessive trop tôt                                                  | Moyen    | Monolithe modulaire, PostgreSQL seul en MVP, phases strictes.                                     |
| Qualité variable des modèles pour l'appel d'outils                             | Moyen    | Tests de scénario par modèle, sélection de modèles validés, schémas d'outils simples.             |
