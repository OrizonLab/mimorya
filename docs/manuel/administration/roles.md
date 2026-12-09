# Rôles

L'onglet « Rôles » liste les rôles de l'entreprise et les permissions que chacun accorde.
Un rôle ne donne rien seul : il prend effet quand on l'attribue à une personne sur un
périmètre (toute l'entreprise, une unité, ses propres données). C'est une habilitation.
Les rôles de la plateforme sont fixes ; l'entreprise crée ses propres rôles métier à côté.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

- `role:manage` (« Gérer les rôles et habilitations »), sur toute l'entreprise, ouvre
  l'onglet et permet de créer, modifier et supprimer les rôles de l'entreprise. La même
  permission permet d'attribuer et de retirer les rôles depuis l'onglet « Utilisateurs ».
- Le rôle « Administrateur technique » la contient.
- Sans elle, l'onglet n'apparaît pas.

## Lire la liste des rôles

Chaque rôle est une carte :

- son nom, et le badge « Rôle plateforme » pour un rôle de la plateforme ;
- « Vous le détenez » si vous l'avez ;
- le nombre de ses habilitations, par exemple « 3 habilitation(s) », et « , donné par …
  groupe(s) » quand des groupes du fournisseur d'identité le donnent (voir
  [Utilisateurs](utilisateurs.md#associer-un-groupe-à-un-rôle)) ;
- sa description ;
- ses permissions, par leur libellé. Les permissions en orange ne peuvent jamais être
  exercées par l'assistant (voir [Permissions non délégables](#permissions-non-délégables)).

Les boutons de modification et de suppression n'apparaissent pas sur un rôle de la
plateforme, ni sur un rôle que vous détenez.

## Les rôles de la plateforme

Toute entreprise reçoit ces trois rôles à sa création. Ils ne se modifient ni ne se
suppriment.

| Rôle                               | Description (telle qu'affichée)                                                                                 | Permissions                                                                                                                                                                                                                                                                                |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| « Collaborateur »                  | « Accès de base : converser avec l’assistant, consulter l’organisation, la mémoire et les documents. »          | `agent:use`, `org:read`, `user:read`, `memory:read`, `document:read`, `mission:create`, `mission:read`, `skill:read`, `skill:propose`, `connector:use`                                                                                                                                     |
| « Administrateur technique »       | « Gère l’espace entreprise (comptes, rôles, connecteurs, compétences). Ne donne pas accès aux données métier. » | `org:read`, `org:manage`, `user:read`, `user:manage`, `user:erase`, `role:manage`, `policy:manage`, `connector:manage`, `skill:manage`, `settings:manage`, `retention:manage`, `memory:manage`, `audit:read`, `audit:export`, `usage:read`, `compliance:read`, `value:read`, `hook:manage` |
| « Gestionnaire des connaissances » | « Alimente et valide la mémoire partagée et les documents de son périmètre. »                                   | `memory:read`, `memory:write`, `document:read`, `document:write`, `skill:read`, `skill:propose`                                                                                                                                                                                            |

Chaque nouveau compte reçoit « Collaborateur » sur ses propres données. Le premier
administrateur reçoit en plus « Administrateur technique » sur toute l'entreprise.

Un collaborateur qui doit relier un autre outil à l'assistant reçoit « Créer des
déclencheurs » (`hook:manage`) à part, dans un rôle de l'entreprise : « Collaborateur » ne
la contient pas. À la mise à jour qui l'a créée, chaque personne qui avait déjà un
déclencheur l'a reçue par un rôle de son entreprise, « Déclencheurs existants », sur ses
propres ressources : aucun déclencheur n'a cessé de fonctionner. Ce rôle se retire ou se
supprime comme les autres.

« Consulter le bilan » (`value:read`) ouvre l'écran « Bilan » du menu, ce que
l'assistant apporte à l'entreprise (voir [Bilan](../utilisateur/bilan.md)).
« Administrateur technique » la contient ; pour l'ouvrir à la direction sans lui donner
l'administration, créez un rôle « Direction » qui la contient et attribuez-le sur toute
l'entreprise. Informez votre CSE avant de l'ouvrir : le bilan porte sur l'activité des
équipes.

Aucun de ces rôles ne contient « Valider les actions de son périmètre »
(`approval:decide`). Si des responsables doivent valider les actions de leurs équipes,
créez un rôle qui la contient (voir [Circuit de validation](circuit-validation.md)).

## Créer un rôle

1. Cliquez sur « Nouveau rôle ».
2. Saisissez le « Nom » (2 à 80 caractères, dont au moins une lettre ou un chiffre) et, si
   vous le souhaitez, la « Description » (500 caractères au plus).
3. Cochez les permissions. Elles sont rangées par domaine (« Assistant », « Déclencheurs »,
   « Organisation », « Comptes », « Mémoire »…). Une permission marquée « · jamais par l’assistant » n'est pas
   délégable.
4. Cliquez sur « Créer le rôle ». Le bouton reste grisé tant qu'aucune permission n'est
   cochée.

Le formulaire rappelle : « Un rôle qui contient une permission d’administration (comptes,
rôles, organisation, audit…) ne s’attribue que sur toute l’entreprise. ».

La création est inscrite au journal d'audit (`role.created`, avec ses permissions).

Refus fréquents :

- « Un rôle porte déjà ce nom ».
- « Le nom doit contenir au moins une lettre ou un chiffre ».
- « Un rôle accorde au plus 100 permissions ».

## Modifier un rôle

1. Cliquez sur le crayon du rôle (nommé « Modifier … »).
2. Changez le nom, la description ou les permissions.
3. Cliquez sur « Enregistrer », ou sur « Annuler ».

Le changement s'applique aussitôt à toutes les personnes qui détiennent le rôle, y compris
aux demandes en cours, dont les droits sont relus avant chaque étape. Il est inscrit au
journal d'audit avec les permissions d'avant (`role.updated`).

Refus fréquents :

- « Les rôles de la plateforme ne se modifient pas ».
- « Vous ne pouvez pas modifier un rôle que vous détenez : il faut un autre
  administrateur ».
- « Un rôle d’administration ne s’attribue que sur toute l’entreprise : retirez d’abord ses
  … habilitation(s) limitée(s) à une unité ou à ses propres données » : vous ajoutez une
  permission d'administration à un rôle déjà attribué sur une unité.

## Supprimer un rôle

1. Retirez d'abord toutes ses habilitations, et le rôle aux groupes qui le donnent,
   depuis l'onglet « Utilisateurs ». Tant qu'il en reste, la corbeille est grisée
   (« Retirez d’abord ses habilitations et ce que ses groupes donnent »).
2. Cliquez sur la corbeille (nommée « Supprimer … »).
3. Confirmez « Supprimer le rôle « … » ? ».

La suppression est inscrite au journal d'audit (`role.deleted`). Un rôle encore attribué
est refusé : « Rôle encore attribué : … habilitation(s), … groupe(s) qui le donnent à
retirer d’abord ».

## Attribuer un rôle

L'attribution se fait depuis le panneau d'un compte, section « Habilitations », dans
l'onglet « Utilisateurs » (voir
[Utilisateurs](utilisateurs.md#donner-un-rôle-à-un-compte)). Le périmètre choisi décide où
le rôle s'applique :

| Périmètre                        | Libellé dans l'habilitation | Ce que couvre le rôle                                                            |
| -------------------------------- | --------------------------- | -------------------------------------------------------------------------------- |
| « Toute l’entreprise »           | « toute l’entreprise »      | Toutes les unités et toutes les données de l'entreprise.                         |
| « Une unité et ses sous-unités » | « … et sous-unités »        | L'unité choisie et toutes celles qui se trouvent en dessous dans l'organigramme. |
| « Une unité seule »              | le nom de l'unité           | L'unité choisie, sans celles du dessous.                                         |
| « Ses propres données »          | « ses propres données »     | Les seules ressources dont la personne est propriétaire.                         |

Une habilitation peut avoir une date de fin : passé ce jour, elle ne compte plus.

Les permissions d'administration ne valent que sur toute l'entreprise : un rôle qui en
contient une ne s'attribue que sur ce périmètre.

## Catalogue des permissions

Les permissions de la plateforme, telles que le formulaire les affiche. « Assistant » indique si
l'assistant peut les exercer pour la personne ; « Entreprise » si elles ne valent que sur
toute l'entreprise.

| Permission         | Libellé                                      | Assistant | Entreprise |
| ------------------ | -------------------------------------------- | --------- | ---------- |
| `agent:use`        | « Converser avec l’assistant »               | oui       | non        |
| `hook:manage`      | « Créer des déclencheurs »                   | non       | non        |
| `org:read`         | « Consulter l’organisation »                 | oui       | non        |
| `org:manage`       | « Gérer l’organisation »                     | non       | oui        |
| `user:read`        | « Consulter l’annuaire »                     | oui       | non        |
| `user:manage`      | « Gérer les comptes »                        | non       | oui        |
| `user:erase`       | « Effacer les comptes désactivés »           | non       | oui        |
| `role:manage`      | « Gérer les rôles et habilitations »         | non       | oui        |
| `policy:manage`    | « Gérer les politiques d’accès »             | non       | oui        |
| `memory:read`      | « Lire la mémoire partagée »                 | oui       | non        |
| `memory:write`     | « Écrire dans la mémoire partagée »          | oui       | non        |
| `memory:manage`    | « Administrer la mémoire »                   | non       | oui        |
| `document:read`    | « Consulter les documents »                  | oui       | non        |
| `document:write`   | « Déposer et supprimer des documents »       | non       | non        |
| `mission:create`   | « Confier des missions »                     | oui       | non        |
| `mission:read`     | « Suivre les missions »                      | oui       | non        |
| `approval:decide`  | « Valider les actions de son périmètre »     | non       | non        |
| `skill:read`       | « Consulter les compétences »                | oui       | non        |
| `skill:propose`    | « Proposer des compétences »                 | oui       | non        |
| `skill:manage`     | « Gérer et activer les compétences »         | non       | oui        |
| `connector:use`    | « Utiliser les connecteurs »                 | oui       | non        |
| `connector:manage` | « Configurer les connecteurs »               | non       | oui        |
| `audit:read`       | « Consulter le journal d’audit »             | non       | oui        |
| `audit:export`     | « Exporter le journal d’audit vers un SIEM » | non       | oui        |
| `settings:manage`  | « Paramétrer l’espace entreprise »           | non       | oui        |
| `retention:manage` | « Régler la conservation des données »       | non       | oui        |
| `usage:read`       | « Consulter la consommation »                | oui       | oui        |
| `compliance:read`  | « Consulter le registre des traitements »    | non       | oui        |
| `value:read`       | « Consulter le bilan »                       | non       | oui        |

Dans une entreprise qui a le connecteur de démonstration `demo_interventions`, comme
l'entreprise de démonstration, le formulaire liste aussi ses permissions, rangées sous
« Interventions » et « Planning » : « Consulter les interventions » (`intervention:read`),
« Modifier les interventions » (`intervention:write`), « Consulter les plannings »
(`planning:read`), « Proposer des plannings » (`planning:propose`) et « Appliquer des
plannings » (`planning:apply`). Ailleurs, il ne les montre pas, sauf celles qu'un rôle,
une politique, une autorisation proposée en attente ou la règle d'un outil nomme encore :
elles restent affichées pour pouvoir être retirées.

## Permissions non délégables

Une permission non délégable n'est jamais exercée par l'assistant, quels que soient les
droits de la personne pour qui il agit. Elle reste une action humaine, faite dans
l'application. Ce plafond empêche qu'une instruction cachée dans un document, ou une
compétence, fasse accorder des droits ou changer une règle de sécurité par l'assistant.

Sont non délégables les permissions marquées « non » dans la colonne « Assistant » du
catalogue ci-dessus :

- toutes les permissions qui ne valent que sur toute l'entreprise, sauf « Consulter la
  consommation » (`usage:read`) ;
- « Déposer et supprimer des documents » (`document:write`) : un document déposé par
  l'assistant serait lu par les demandes de tous les collègues ;
- « Valider les actions de son périmètre » (`approval:decide`) ;
- « Créer des déclencheurs » (`hook:manage`) : l'assistant ne crée pas de déclencheur, et
  ce qu'un déclencheur reçoit lance une demande au nom de son auteur, pas de l'assistant.

L'onglet les montre en orange, et le formulaire les marque « · jamais par l’assistant ».

## Bon à savoir

- **Personne ne se donne de droits.** Vous ne modifiez ni un rôle que vous détenez, ni vos
  propres habilitations : il faut un autre administrateur. Le dernier administrateur ne
  peut donc pas se retirer ses propres droits.
- **Un rôle ne grandit pas seul.** Un rôle de l'entreprise liste ses permissions une à une,
  sans joker : une permission ajoutée plus tard à la plateforme n'y entre pas d'elle-même.
- **Le responsable d'une unité n'a aucun droit de sa position.** Seuls les rôles attribués
  donnent des droits (voir [Organisation](organisation.md)).
- **Les politiques d'accès s'ajoutent aux rôles.** Un refus peut retirer une permission
  qu'un rôle accorde ; une autorisation approuvée peut élargir le périmètre de qui la
  détient déjà (voir [Politiques d’accès](politiques-acces.md)).
- **Démonstration.** Les rôles « Technicien », « Responsable d’équipe », « Direction » et
  « Assistant administratif » n'existent que dans l'entreprise de démonstration.

## Voir aussi

- [Utilisateurs](utilisateurs.md) : attribuer et retirer un rôle.
- [Organisation](organisation.md) : les unités qui servent de périmètre.
- [Politiques d’accès](politiques-acces.md) : affiner l'accès au-delà des rôles.
- [Circuit de validation](circuit-validation.md) : le rôle des responsables qui valident.

## Références

- ADR-010 (moteur d'autorisation), ADR-014 (permissions non délégables), ADR-019
  (périmètre entreprise, pas d'auto-administration), ADR-021 (rôles personnalisés),
  ADR-035 (droits relus à chaque étape), ADR-189 (`user:erase`), ADR-229 (`hook:manage`),
  ADR-246 (`value:read`).
- `apps/web/components/admin/roles/`, `apps/web/components/admin/users/grant-role-form.tsx`,
  `apps/web/lib/labels.ts`, `crates/api/src/routes/admin/roles.rs`,
  `crates/api/src/services/admin/roles.rs`, `crates/api/src/services/admin/assignments.rs`,
  `crates/core/src/authz/permissions.rs`, `crates/core/src/roles.rs`,
  `crates/core/src/custom_roles.rs`, `crates/core/src/administration.rs`.
