# Circuit de validation

L'onglet « Circuit de validation » règle le niveau d'autonomie auquel partent les
demandes, et qui valide les actions de l'assistant. Par défaut, chacun valide les actions
faites pour lui. L'entreprise peut confier certaines
actions, selon leur risque, au responsable de la personne. Cette page explique aussi
quelles actions demandent une validation, les niveaux d'autonomie, les échéances et les
relances.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

- `policy:manage` (« Gérer les politiques d’accès »), sur toute l'entreprise, ouvre
  l'onglet et ses deux réglages. Le rôle « Administrateur technique » la contient.
- Valider pour les autres demande la permission « Valider les actions de son périmètre »
  (`approval:decide`) sur la personne. Aucun rôle de la plateforme ne la contient : il faut
  la mettre dans un rôle de l'entreprise (voir [Rôles](roles.md)).

## Quelles actions demandent une validation

Chaque outil de l'assistant déclare un risque :

| Risque             | Ce que fait l'outil                                                           |
| ------------------ | ----------------------------------------------------------------------------- |
| « Lecture »        | Il lit, sans rien changer.                                                    |
| « Brouillon »      | Il prépare un brouillon ou une proposition, sans effet hors de la plateforme. |
| « Modification »   | Il modifie des données dans un système connecté.                              |
| « Impact externe » | Il envoie quelque chose hors de l'entreprise (e-mail, message…).              |
| « Irréversible »   | Il supprime, paie, ou fait ce qui ne se défait pas.                           |

Le niveau d'autonomie de la demande décide ensuite :

| Niveau d'autonomie             | Lecture | Brouillon | Modification, Impact externe, Irréversible                                    |
| ------------------------------ | ------- | --------- | ----------------------------------------------------------------------------- |
| « Lecture seule »              | permis  | refusé    | refusé                                                                        |
| « Proposition »                | permis  | permis    | refusé                                                                        |
| « Exécution après validation » | permis  | permis    | validation                                                                    |
| « Autonomie limitée »          | permis  | permis    | validation, sauf les outils déclarés autonomes (jamais pour « Irréversible ») |

Un outil qui exige toujours une validation la demande quel que soit son risque, dès que le
niveau d'autonomie le laisse s'exécuter.

En pratique :

- Les demandes partent au niveau d'autonomie de l'entreprise, « Exécution après
  validation » tant qu'aucun autre n'est choisi (voir
  [Choisir le niveau d'autonomie](#choisir-le-niveau-dautonomie)). À ce niveau, toute
  action « Modification », « Impact externe » ou « Irréversible » attend une validation
  humaine.
- L'administration n'offre pas encore de moyen de déclarer un outil autonome : pour cette
  raison, « Autonomie limitée » n'est pas proposé.
- Les sous-agents et les évaluations de compétences travaillent en « Lecture seule ».
- Le niveau de chaque demande s'affiche dans « Historique », sous « Autonomie » (voir
  [Historique](../utilisateur/historique.md)).
- Le risque des outils d'un serveur MCP ou d'une API REST se règle outil par outil dans
  « Connecteurs » (voir [Connecteurs](connecteurs.md)).
- Le service de décision, s'il est réglé, peut ajouter une validation à une action ou en
  préciser la raison ; il n'en lève jamais une (voir [Modèle d’IA](modele-ia.md)).

Les paramètres validés par une personne sont exécutés tels quels.

## Qui valide

- **Par défaut**, la personne pour qui l'assistant agit valide ses propres actions : dans
  la conversation, dans « Validations », ou depuis Slack, Telegram ou Teams si elle y a
  relié son compte (voir [Validations](../utilisateur/validations.md) et
  [Messageries instantanées](../utilisateur/messageries-instantanees.md)).
- **Pour les risques cochés dans l'onglet**, c'est son responsable : le responsable d'unité
  le plus proche au-dessus d'elle, dont le compte est actif et qui détient sur elle la
  permission « Valider les actions de son périmètre ». La plateforme regarde d'abord le
  responsable de l'unité de rattachement de la personne, puis ceux des unités au-dessus,
  jamais la personne elle-même.
- **Si personne n'est habilité**, l'action est refusée aussitôt : aucune demande ne reste
  en attente d'un décideur qui n'existe pas. L'assistant apprend que l'action n'a pas été
  faite. C'est aussi le cas d'une personne sans unité de rattachement.

La position seule n'accorde rien : un responsable d'unité qui ne détient pas la permission
est passé, et l'on cherche au-dessus.

## Choisir le niveau d'autonomie

1. Ouvrez l'onglet « Circuit de validation ». La première carte s'intitule « Niveau
   d’autonomie de l’assistant ».
2. Choisissez « Lecture seule », « Proposition » ou « Exécution après validation ». Chaque
   choix dit ce que l'assistant peut alors faire.
3. Cliquez sur « Enregistrer le niveau ». Le bouton reste grisé tant que rien n'a changé.

Le niveau vaut pour les demandes qui partent ensuite, qu'elles viennent d'une conversation,
d'une tâche planifiée, d'une mission, d'une messagerie ou d'un déclencheur. Une demande déjà
partie garde le sien, de même que chaque étape d'une mission déjà confiée. Le changement est
inscrit au journal d'audit, avec le niveau précédent (`autonomy.updated`).

Quel que soit le niveau, les droits de la personne pour qui l'assistant agit s'appliquent
d'abord : un niveau plus large n'accorde aucun droit.

## Choisir les actions validées par un responsable

1. Ouvrez l'onglet « Circuit de validation ». La seconde carte s'intitule « Actions
   validées par un responsable ».
2. Cochez les risques à confier aux responsables : « Lecture », « Brouillon »,
   « Modification », « Impact externe », « Irréversible ». Aucune case cochée : chacun
   valide ses propres actions.
3. Cliquez sur « Enregistrer ». Le bouton reste grisé tant que rien n'a changé.

Le réglage vaut pour les demandes de validation créées ensuite. Une demande déjà créée
garde le décideur désigné à sa création. Le changement est inscrit au journal d'audit, avec
le réglage précédent (`approval_routing.updated`).

Les risques « Lecture » et « Brouillon » ne demandent une validation que pour les outils
qui l'exigent toujours : les cocher ne change que ces outils-là.

## Préparer les responsables

Avant de cocher un risque, assurez-vous que chaque personne concernée a un responsable
habilité :

1. Dans « Rôles », créez un rôle qui contient « Valider les actions de son périmètre »
   (par exemple « Responsable d'équipe »).
2. Dans « Utilisateurs », rattachez chaque collaborateur à son unité (« Unité de
   rattachement »).
3. Dans « Organisation », désignez le responsable de chaque unité.
4. Dans « Utilisateurs », attribuez à chaque responsable ce rôle sur « Une unité et ses
   sous-unités », l'unité qu'il dirige.

Sinon, les actions des personnes sans responsable habilité sont refusées.

## Ce que voit le responsable

- Il trouve les demandes qui l'attendent dans « Validations », avec l'action et ses
  paramètres exacts, mais pas le déroulé de la demande de la personne.
- Il décide seulement s'il détient encore la permission sur la personne au moment de
  décider. Un responsable qui l'a perdue ne voit plus les demandes en attente.
- Après sa décision, la demande reprend avec les droits de la personne, jamais avec les
  siens.
- La personne pour qui l'assistant agit ne peut pas approuver une demande confiée à son
  responsable. Elle peut la retirer, tant qu'elle peut utiliser l'assistant : l'action
  n'est alors pas exécutée.

## Échéances, avis et relances

- **Échéance** : une demande de validation expire sept jours après sa création. Échue,
  elle devient « Expirée » et l'assistant poursuit sans l'action.
- **Avis** : si l'exploitant a configuré un relais d'e-mail, le responsable reçoit un
  e-mail quand une demande se met en pause sur des actions qu'il doit valider. Un seul
  par pause, quel que soit le nombre d'actions. Le message dit pour qui sont les actions,
  combien, leurs risques et leur échéance, avec le lien vers « Validations ». Il ne
  contient ni les actions ni leurs paramètres.
- **Relance** : la veille de l'échéance, le responsable reçoit une seule relance par
  demande, sans le détail des actions.
- **Messageries** : si le responsable a relié son compte à l'application Slack, au bot
  Telegram ou au bot Teams de l'entreprise, il y est aussi prévenu, chaque action qui s'y
  valide montrée avec la raison de sa validation (voir [Passerelles](passerelles.md)).
- **Sans relais d'e-mail**, rien n'est envoyé : l'onglet le dit (« Ce serveur n’envoie
  pas d’e-mail (l’exploitant n’a pas configuré de relais) : le responsable trouve les
  demandes dans « Validations ». »).
- Chacun peut refuser ces e-mails dans « Mon compte », section « E-mails reçus » (voir
  [Mon compte](../utilisateur/mon-compte.md)) ; il trouve alors ses demandes dans
  « Validations ».
- Une personne qui valide ses propres actions n'est pas relancée : elle les voit dans sa
  conversation. L'auteur d'une tâche planifiée, d'une mission ou d'un déclencheur reçoit
  toutefois un e-mail quand sa demande, partie sans lui, attend sa propre validation (voir
  [Tâches planifiées](../utilisateur/taches-planifiees.md),
  [Missions](../utilisateur/missions.md) et
  [Déclencheurs](../utilisateur/declencheurs.md)).

## Absence d'un responsable

Un responsable absent désigne un remplaçant dans « Validations », pour 90 jours au plus. Si
lui-même ne le peut pas (maladie, accident), l'administrateur des comptes le fait depuis
« Utilisateurs » (voir
[Utilisateurs](utilisateurs.md#déclarer-labsence-dun-collaborateur-empêché)).

- Le remplaçant ne reçoit aucun droit. Il ne décide les demandes confiées à l'absent que
  s'il détient lui-même « Valider les actions de son périmètre » sur la personne. Au
  besoin, attribuez-lui un rôle sur le bon périmètre, avec une date de fin.
- Pendant l'absence, l'avis et la relance vont au remplaçant, s'il peut décider ces
  demandes ; sinon ils vont au responsable.
- Le responsable absent peut toujours décider : la première décision l'emporte.
- Rien n'est réécrit : une demande garde le responsable désigné à sa création.

## Bon à savoir

- **Tout est tracé.** Chaque décision est inscrite au journal d'audit avec le décideur et
  la personne ; une action que personne ne peut valider aussi (`agent.approval.unroutable`).
- **Démonstration.** Dans « Néo Maintenance », les actions de Lucas vont à Julien, celles
  de Julien et de Nadia à Marc, et celles de Marc ne trouvent personne : la directrice ne
  détient pas la permission.

## Voir aussi

- [Validations](../utilisateur/validations.md) : valider ou retirer une demande, déclarer
  son absence.
- [Organisation](organisation.md) : désigner les responsables d'unité.
- [Rôles](roles.md) : créer le rôle des responsables.
- [Utilisateurs](utilisateurs.md) : attribuer ce rôle, déclarer l'absence d'un
  collaborateur empêché.
- [Politiques d’accès](politiques-acces.md) : une politique peut viser « Valider les
  actions de son périmètre ».

## Références

- ADR-059 (validation par un responsable), ADR-060 (avis par e-mail), ADR-061
  (expiration), ADR-062 (relance), ADR-071 à ADR-073 (absence et remplaçant), ADR-078
  et ADR-079 (absence déclarée par l'administrateur), ADR-094 (e-mails choisis par
  chacun), ADR-130, ADR-137 et ADR-142 (avis dans Slack, Telegram et Teams), ADR-213
  (service de décision, D5 et D6), ADR-240 (niveau d'autonomie de l'entreprise), ADR-252
  (raison dite dans les messageries).
- `apps/web/components/admin/approval-routing/`,
  `crates/api/src/routes/admin/approval_routing.rs`, `crates/api/src/routes/admin/autonomy.rs`,
  `crates/api/src/services/admin/autonomy.rs`,
  `crates/api/src/services/admin/approval_routing.rs`,
  `crates/api/src/services/runs/approval_routing.rs`, `crates/core/src/approval_routing.rs`,
  `crates/core/src/autonomy.rs`.
