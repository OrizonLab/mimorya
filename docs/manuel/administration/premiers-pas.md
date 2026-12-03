# Premiers pas

L'écran « Administration » sert à mettre en place et à tenir l'espace de votre entreprise :
organigramme, comptes, rôles, règles d'accès, connecteurs, modèle d'IA, conservation des
données. Cette page s'adresse au premier administrateur d'une entreprise neuve. Elle dit
quels onglets il voit, puis dans quel ordre faire les réglages après la création de
l'entreprise par l'exploitant de la plateforme. Chaque étape renvoie à la page qui la
détaille.

## Qui y a accès

L'entrée « Administration » du menu apparaît dès qu'au moins un de ses onglets vous est
ouvert. Chaque onglet s'ouvre avec l'une des permissions suivantes ; l'API vérifie les
mêmes. La colonne « Vue » dit dans quelle vue il se trouve (voir
[Vue simple et vue avancée](#vue-simple-et-vue-avancée)).

| Onglet                       | Permission(s) qui l'ouvrent    | Vue     | Page du manuel                                       |
| ---------------------------- | ------------------------------ | ------- | ---------------------------------------------------- |
| « Organisation »             | `org:read`                     | simple  | [Organisation](organisation.md)                      |
| « Utilisateurs »             | `user:read`                    | simple  | [Utilisateurs](utilisateurs.md)                      |
| « Modèle d’IA »              | `settings:manage`              | simple  | [Modèle d’IA](modele-ia.md)                          |
| « Connecteurs »              | `connector:manage`             | simple  | [Connecteurs](connecteurs.md)                        |
| « Compétences »              | `skill:manage`                 | simple  | [Compétences](competences.md)                        |
| « Consommation »             | `usage:read`                   | simple  | [Consommation](consommation.md)                      |
| « Rôles »                    | `role:manage`                  | avancée | [Rôles](roles.md)                                    |
| « Politiques d’accès »       | `policy:manage`                | avancée | [Politiques d’accès](politiques-acces.md)            |
| « Circuit de validation »    | `policy:manage`                | avancée | [Circuit de validation](circuit-validation.md)       |
| « Partage de connaissances » | `policy:manage`                | avancée | [Partage de connaissances](partage-connaissances.md) |
| « Journal d’audit »          | `audit:read` ou `audit:export` | avancée | [Journal d’audit](journal-audit.md)                  |
| « Connexion »                | `settings:manage`              | avancée | [Connexion](connexion.md)                            |
| « Conservation des données » | `retention:manage`             | avancée | [Conservation des données](conservation-donnees.md)  |
| « Registre des traitements » | `compliance:read`              | avancée | [Registre des traitements](registre-traitements.md)  |

## Vue simple et vue avancée

L'administration s'ouvre en **vue simple** : « Organisation », « Utilisateurs », « Modèle
d’IA », « Connecteurs », « Compétences » et « Consommation », parmi ceux que vos permissions
vous ouvrent. Le bouton « Afficher l’administration avancée » montre aussi les
autres onglets ; « Revenir à l’administration simple » les masque de nouveau. Votre choix
est gardé pour votre compte, d'une connexion à l'autre et d'un appareil à l'autre ; il
figure dans l'export de vos données.

- **Qui n'administre rien de la vue simple** voit directement tous ses onglets, sans bouton.
  Administrer la vue simple, c'est gérer l'organisation (`org:manage`) ou les comptes
  (`user:manage`, `user:erase`), régler le modèle (`settings:manage`), les connecteurs
  (`connector:manage`) ou les compétences (`skill:manage`), ou lire la consommation
  (`usage:read`) ; lire « Organisation » et « Utilisateurs », comme tout collaborateur, ne
  compte pas. Un délégué à la protection des données qui n'a que « Registre des
  traitements », ou un administrateur des seules politiques d'accès, voit donc ses onglets
  directement, avec « Organisation » et « Utilisateurs ».
- **Ce qui ne doit pas attendre dans un onglet avancé** est signalé en vue simple, sous le
  titre, par une alerte qui y mène (« Ouvrir « … » ») :
  - « Politiques d’accès » : des autorisations proposées par un autre administrateur
    attendent votre décision (elles expirent sinon) ;
  - « Conservation des données » : une durée raccourcie s'appliquera à une date donnée, et
    les données plus anciennes seront alors supprimées.

  L'onglet ouvert par l'alerte s'ajoute à ceux de la vue simple, le temps de la visite, et
  prend le focus du clavier.

À savoir :

- **Les permissions d'administration ne valent que sur toute l'entreprise.** Détenues sur
  une seule unité, elles n'ouvrent rien : l'API répond « Permission requise sur toute
  l’entreprise : … ». Un rôle qui en contient ne s'attribue d'ailleurs que sur toute
  l'entreprise (voir [Rôles](roles.md)).
- **Tout collaborateur voit l'administration en lecture.** Le rôle « Collaborateur »,
  donné à chaque compte, contient `org:read` et `user:read` : chacun ouvre les onglets
  « Organisation » et « Utilisateurs », sans aucun bouton de modification, et sans les
  adresses, les dernières connexions ni les habilitations des autres.
- **Personne ne s'administre soi-même.** Depuis l'administration, vous ne modifiez ni
  votre propre compte, ni vos propres habilitations, ni un rôle que vous détenez : il faut
  un autre administrateur. Votre ligne dans « Utilisateurs » le rappelle : « Votre compte :
  géré par un autre administrateur. ».
- **Le premier administrateur** reçoit deux rôles : « Collaborateur » sur ses propres
  données, et « Administrateur technique » sur toute l'entreprise. Ce dernier gère l'espace
  (comptes, rôles, connecteurs, compétences…) mais ne donne accès à aucune donnée métier.

Si aucun onglet ne vous est ouvert, la page affiche « Aucun écran d’administration
accessible ».

## La mise en route

Au-dessus des onglets, la région « Mise en route » montre ce qui reste à faire pour que
l'entreprise soit utilisable, en six étapes, dans l'ordre de la section
« [Mettre en route une entreprise neuve](#mettre-en-route-une-entreprise-neuve) » :

| Étape                               | Faite quand…                                                        | Onglet           | Permission         |
| ----------------------------------- | ------------------------------------------------------------------- | ---------------- | ------------------ |
| « Choisir le modèle d’IA »          | l'entreprise a un modèle que ses conversations peuvent utiliser     | « Modèle d’IA »  | `settings:manage`  |
| « Décrire votre organisation »      | l'organigramme a une unité sous l'entreprise                        | « Organisation » | `org:manage`       |
| « Inviter vos collaborateurs »      | un autre compte que le vôtre existe, même s'il est seulement invité | « Utilisateurs » | `user:manage`      |
| « Nommer un second administrateur » | un second compte actif gère les comptes sur toute l'entreprise      | « Utilisateurs » | `role:manage`      |
| « Ajouter une compétence »          | une compétence est active                                           | « Compétences »  | `skill:manage`     |
| « Brancher un outil »               | un connecteur est activé                                            | « Connecteurs »  | `connector:manage` |

- **Chaque étape se coche seule**, d'après l'état de l'entreprise, relu à chaque changement
  d'onglet : rien n'est à cocher à la main. Elle se décoche de même : un connecteur
  désactivé ou une compétence retirée défait son étape.
- **Chaque étape à faire mène à son onglet** : son bouton « Ouvrir « … » » l'ouvre et y
  porte le focus du clavier. La région dit combien d'étapes sont faites (« 4 étapes faites
  sur 6. »), puis « Votre entreprise est prête : toutes les étapes sont faites. ».
- **Un second administrateur ne compte qu'une fois actif.** Le rôle « Administrateur
  technique » donné à un compte invité ne coche l'étape qu'une fois son invitation
  acceptée.
- **Vous ne voyez que vos étapes.** Chacune est montrée à qui détient sa permission sur
  toute l'entreprise ; un administrateur des seules compétences ne voit que « Ajouter une
  compétence ». Qui n'en prend aucune ne voit pas la région.
- **« Masquer la mise en route »** la cache ; « Afficher la mise en route », en haut de la
  page, la remontre. Ce choix est gardé pour votre compte, comme celui de la vue, et figure
  dans l'export de vos données.

Les réglages de la vue avancée (connexion, rôles métier, circuit de validation, conformité)
n'y figurent pas : la section « [Mettre en route une entreprise neuve](#mettre-en-route-une-entreprise-neuve) »
les place dans l'ordre.

## Ce que contient une entreprise neuve

L'exploitant de la plateforme crée l'entreprise avec la commande
`mimorya-admin create-company` (voir [le guide d'installation](../../INSTALLATION.md),
§ 9). Elle contient alors seulement :

- l'entreprise et son unité racine, de type « Entreprise », au nom de l'entreprise ;
- les trois rôles de la plateforme : « Collaborateur », « Administrateur technique » et
  « Gestionnaire des connaissances » ;
- le compte du premier administrateur, rattaché à l'unité racine, avec ses deux rôles.

Rien d'autre : ni rôle métier, ni connecteur, ni mémoire, ni compétence. L'exploitant
reçoit un lien d'invitation, valable sept jours, qu'il vous transmet.

## Mettre en route une entreprise neuve

Suivez ces étapes dans l'ordre. Chacune est facultative dans l'absolu, mais l'ordre évite
de revenir en arrière : les rôles avant les comptes, les comptes avant les responsables
d'unité, les responsables avant le circuit de validation. Les étapes 3, 5, 9, 12 et 13 se
font dans des onglets de la vue avancée : cliquez d'abord sur « Afficher l’administration
avancée ».

1. **Activez votre compte.** Ouvrez le lien d'invitation et choisissez votre mot de passe.
   Activez ensuite votre second facteur dans « Mon compte » (voir
   [Mon compte](../utilisateur/mon-compte.md)).
2. **Donnez un modèle à l'entreprise.** La formule de fourniture du modèle est réglée par
   l'exploitant de la plateforme. Une entreprise neuve est en formule clé du client :
   elle n'a pas de modèle tant que vous n'avez pas choisi son niveau dans l'onglet « Modèle
   d’IA » : « Économique » est proposé ; saisissez la clé d'Anthropic de l'entreprise et
   appliquez-le. Si l'exploitant fournit le modèle, cet onglet le dit. Voir
   [Modèle d’IA](modele-ia.md).
3. **Choisissez comment on se connecte.** Si l'entreprise a un fournisseur d'identité
   (Microsoft Entra ID, Google Workspace, OpenID Connect, SAML), déclarez-le dans l'onglet
   « Connexion », avant d'inviter les collaborateurs. Vous pouvez aussi y exiger le second
   facteur. Voir [Connexion](connexion.md).
4. **Construisez l'organigramme.** Dans « Organisation », ajoutez les établissements,
   directions, services et équipes sous l'unité racine. Voir
   [Organisation](organisation.md).
5. **Créez les rôles métier.** Dans « Rôles », créez les rôles dont vos équipes ont besoin.
   Si des responsables doivent valider les actions de leurs équipes, créez un rôle qui
   contient « Valider les actions de son périmètre » : aucun rôle de la plateforme ne la
   donne. Voir [Rôles](roles.md).
6. **Créez les comptes.** Dans « Utilisateurs », « Ajouter un collaborateur » envoie une
   invitation. Rattachez chaque compte à son unité et donnez-lui ses rôles sur le bon
   périmètre. Si votre fournisseur d'identité provisionne les comptes, créez plutôt un jeton
   SCIM dans le même onglet. Voir [Utilisateurs](utilisateurs.md).
7. **Nommez un second administrateur.** Donnez le rôle « Administrateur technique », sur
   toute l'entreprise, à une autre personne de confiance. Seul un autre administrateur peut
   modifier votre compte, réinitialiser votre second facteur si vous perdez votre
   application, approuver une autorisation que vous proposez ou faire un partage de
   connaissances dont vous seriez lecteur.
8. **Désignez les responsables d'unité.** Revenez dans « Organisation » : chaque unité peut
   nommer son responsable, parmi les comptes créés. Voir [Organisation](organisation.md).
9. **Réglez le circuit de validation.** Dans « Circuit de validation », choisissez les
   risques dont les actions vont au responsable plutôt qu'à la personne elle-même. Voir
   [Circuit de validation](circuit-validation.md).
10. **Ajoutez ou écrivez les premières compétences.** Dans « Compétences », ajoutez celles
    du catalogue qui servent votre métier, en un clic, puis décrivez les procédures propres à
    l'entreprise que l'assistant doit suivre. Voir [Compétences](competences.md).
11. **Branchez les connecteurs.** Dans « Connecteurs », ajoutez les serveurs MCP, les API
    REST, la messagerie de l'entreprise et les passerelles Slack, Telegram ou Teams. Voir
    [Connecteurs](connecteurs.md), [Connecteurs : API REST](connecteurs-api-rest.md),
    [Connecteurs : messagerie et agendas](connecteurs-messagerie.md) et
    [Passerelles](passerelles.md).
12. **Affinez les accès, si besoin.** Dans « Politiques d’accès », écrivez des refus, ou
    proposez des autorisations qu'un autre administrateur approuve. Dans « Partage de
    connaissances », ouvrez la mémoire ou les documents d'une unité à une autre. Voir
    [Politiques d’accès](politiques-acces.md) et
    [Partage de connaissances](partage-connaissances.md).
13. **Réglez la conformité.** Dans « Conservation des données », vérifiez les durées de
    rétention ; le « Registre des traitements » se tire de vos réglages ; dans « Journal
    d’audit », branchez au besoin l'export vers votre SIEM. Voir
    [Conservation des données](conservation-donnees.md),
    [Registre des traitements](registre-traitements.md) et
    [Journal d’audit](journal-audit.md).
14. **Suivez la consommation.** L'onglet « Consommation » montre ce que coûtent les
    modèles. Voir [Consommation](consommation.md).

## Bon à savoir

- **Tout est tracé.** Chaque changement d'administration est inscrit au journal d'audit,
  à votre nom. Un changement refusé l'est aussi, avec sa raison.
- **Un changement à la fois.** Les changements d'administration d'une même entreprise
  passent l'un après l'autre, et chacun revérifie, sur les données enregistrées, que son
  auteur détient encore la permission sur toute l'entreprise. Deux administrateurs qui
  agissent au même instant ne peuvent ni créer une boucle dans l'organigramme ni se retirer
  mutuellement leurs droits.
- **L'assistant n'administre jamais.** Les permissions d'administration ne sont pas
  délégables : l'assistant ne les exerce pour personne, quels que soient vos droits (voir
  [Rôles](roles.md)).
- **Un seul gestionnaire des comptes, c'est fragile.** Si le seul compte qui détient
  `user:manage` perd son application de second facteur et ses codes de secours, personne
  dans l'entreprise ne peut le débloquer : seul l'exploitant le peut. Un second
  administrateur l'évite.
- **Démonstration.** L'entreprise fictive « Néo Maintenance » de la pile de démonstration
  arrive déjà remplie (organigramme, comptes, rôles métier, politique d'exemple). Une
  entreprise réelle part vide.

## Voir aussi

- [Organisation](organisation.md) : l'organigramme, ses unités et leurs responsables.
- [Utilisateurs](utilisateurs.md) : comptes, invitations, mots de passe, SCIM.
- [Rôles](roles.md) : rôles, permissions et permissions non délégables.
- [Prise en main](../utilisateur/prise-en-main.md) : la connexion, vue par chaque
  collaborateur.
- [Guide d'installation](../../INSTALLATION.md) : création de l'entreprise par
  l'exploitant.

## Références

- ADR-019 (périmètre entreprise, pas d'auto-administration), ADR-020 (changements
  sérialisés), ADR-033 (création d'une entreprise réelle), ADR-038 (changements refusés
  tracés), ADR-014 (permissions non délégables), ADR-202 (second facteur réinitialisé),
  ADR-208 (formules de fourniture du modèle), ADR-237 (mise en route guidée).
- `apps/web/lib/admin-sections.ts`, `apps/web/app/(app)/admin/page.tsx`,
  `apps/web/components/admin/getting-started/`, `crates/core/src/getting_started.rs`,
  `crates/api/src/services/admin/getting_started.rs`,
  `apps/web/components/shell/nav.ts`, `crates/core/src/roles.rs`,
  `crates/core/src/administration.rs`, `crates/api/src/services/provisioning/company.rs`,
  `crates/api/src/services/admin/mod.rs`.
