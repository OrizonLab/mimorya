# Politiques d’accès

L'onglet « Politiques d’accès » affine, au-delà des rôles, ce que chacun peut faire. Une
politique de **refus** retire une permission quand sa condition est remplie, même si un
rôle l'accorde ; elle s'écrit et s'applique aussitôt. Une politique d'**autorisation**
élargit l'accès de qui détient déjà une permission ; un administrateur la propose, un autre
l'approuve, et elle ne s'applique qu'après. Les conditions lisent le collaborateur (ses
unités, son habilitation, ses attributs), la ressource et le contexte.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

- `policy:manage` (« Gérer les politiques d’accès »), sur toute l'entreprise, ouvre
  l'onglet et toutes ses actions. Le rôle « Administrateur technique » la contient.
- Approuver ou refuser une proposition demande un **autre** administrateur des politiques
  que son auteur : il en faut donc au moins deux pour écrire une autorisation.
- Sans la permission, l'onglet n'apparaît pas.

## Comment agit une politique

| Effet        | Ce qu'elle fait                                                                                                                                                             | Comment elle s'écrit                                                         |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Refus        | Quand sa condition est remplie, retire la permission, même si un rôle l'accorde.                                                                                            | Directement, effet immédiat.                                                 |
| Autorisation | Ouvre, ressource par ressource, celles que sa condition désigne, à qui détient déjà la permission sur une partie de l'entreprise. N'accorde jamais la permission elle-même. | Proposée par un administrateur, approuvée par un autre, dans les sept jours. |

Règles communes :

- Une politique porte sur des permissions métier que la plateforme vérifie : jamais sur une
  permission d'administration, ni sur `org:read` ou `user:read`, que lisent les écrans
  d'administration. Un refus ne peut donc pas bloquer les administrateurs.
- Un refus l'emporte toujours sur une autorisation. Le niveau d'habilitation de la
  personne l'emporte aussi : une autorisation n'ouvre jamais une ressource plus sensible
  que ce niveau.
- Une condition sur le collaborateur ou le contexte (`subject.`, `context.`) vaut partout
  où la permission est vérifiée, outils de l'assistant compris. Une condition sur la
  ressource (`resource.`) ne vaut que pour les permissions vérifiées ressource par
  ressource, marquées « · par ressource » dans le formulaire.
- Une autorisation ne porte que sur des permissions vérifiées ressource par ressource :
  aujourd'hui « Valider les actions de son périmètre » (`approval:decide`) et « Consulter
  les interventions » (`intervention:read`). Cette dernière vient du connecteur de
  démonstration : le formulaire ne l'offre que dans une entreprise qui a ce connecteur,
  ou qui la nomme encore dans un rôle, une politique (ou son domaine, `intervention:*`),
  une autorisation proposée en attente ou la règle d'un outil. Les autres
  s'accordent par un rôle.

## Écrire une politique de refus

1. Cliquez sur « Nouvelle politique de refus ».
2. Saisissez la « Description (ce que la politique interdit, et à qui) » (3 à 300
   caractères).
3. Cochez les permissions visées, rangées par domaine. Pour certains domaines, « Toutes
   les permissions de ce domaine » les vise toutes d'un coup.
4. Écrivez la condition (voir [Rédiger une condition](#rédiger-une-condition)).
5. Cliquez sur « Créer la politique ». Le bouton reste grisé tant qu'aucune permission
   n'est cochée.

Le refus s'applique dès qu'il est enregistré, y compris aux demandes en cours. Il est
inscrit au journal d'audit.

## Rédiger une condition

L'éditeur simple aligne des lignes de comparaison :

1. Choisissez dans « La politique s’applique quand » : « toutes les conditions sont
   remplies » ou « au moins une condition est remplie ».
2. Pour chaque ligne :
   - « Attribut » : un chemin, que la liste de suggestions propose avec son libellé ;
   - « Comparaison » : « est égal à », « est différent de », « fait partie de », « ne fait
     pas partie de », « contient », « > », « ≥ », « < », « ≤ » ou « est renseigné » ;
   - « Valeur », ou « Valeurs (séparées par des virgules) » pour « fait partie de » et
     « ne fait pas partie de ». « est renseigné » ne prend pas de valeur.
3. « Ajouter une condition » ajoute une ligne ; la croix d'une ligne la retire.

Valeurs : `12` est un nombre, `"12"` (entre guillemets) un texte, `true` et `false` des
oui/non. Les comparaisons d'ordre (« > », « ≥ », « < », « ≤ ») portent sur des nombres.

Attributs proposés :

| Chemin                     | Libellé                                                                                                                                             |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `subject.userId`           | « Identifiant du collaborateur »                                                                                                                    |
| `subject.orgUnitIds`       | « Unités du collaborateur »                                                                                                                         |
| `subject.clearanceRank`    | « Habilitation du collaborateur (0 à 3) »                                                                                                           |
| `subject.attributes.<nom>` | « Attribut du collaborateur : … », suivi du nom, pour chaque attribut en usage dans l'entreprise                                                    |
| `resource.type`            | « Type de la ressource »                                                                                                                            |
| `resource.ownerUserId`     | « Propriétaire de la ressource »                                                                                                                    |
| `resource.orgUnitId`       | « Unité de la ressource »                                                                                                                           |
| `resource.sensitivityRank` | « Sensibilité de la ressource (0 à 3) »                                                                                                             |
| `context.actorType`        | « Acteur : une personne (« user ») ou l’assistant (« agent ») »                                                                                     |
| `context.channel`          | « Canal : « web », « hook » (déclencheur), « slack » (message écrit à l’application Slack de l’entreprise) ou « evaluation » (compétence évaluée) » |

Les rangs 0 à 3 vont de « Public » à « Restreint ». On peut aussi lire d'autres clés sous
`subject.attributes.`, `resource.attributes.` et `context.`. Les attributs des
collaborateurs se posent dans l'onglet « Utilisateurs » (voir
[Organisation](organisation.md#poser-les-attributs-dun-collaborateur)).

Pour une condition imbriquée, cliquez sur « Mode avancé (JSON) » et écrivez-la dans
« Condition (JSON) ». « Revenir à l’éditeur simple » ne marche que si la condition tient
dans l'éditeur simple ; sinon : « Condition trop imbriquée pour l’éditeur simple. ». Une
condition compte 40 comparaisons au plus, sur 6 niveaux au plus.

Sur chaque carte, « Quand : … » redit la condition en clair.

## Proposer une autorisation

1. Cliquez sur « Proposer une autorisation ».
2. Saisissez la « Description (ce que la politique autorise, et à qui) ».
3. Cochez les permissions. Seules les permissions vérifiées ressource par ressource sont
   offertes, une à une.
4. Écrivez la condition : elle désigne les ressources que l'autorisation ouvre.
5. Laissez cochée « Active une fois approuvée », ou décochez-la pour qu'elle soit écrite
   désactivée.
6. Cliquez sur « Proposer ».

La proposition apparaît sous « Autorisations proposées », « En attente », avec son auteur
et son échéance (« expire le … »), sept jours plus tard. Rien n'est ouvert avant
l'approbation. Une note vous rappelle : « Un autre administrateur des politiques doit
l’approuver. ».

Si l'exploitant a configuré un relais d'e-mail, les autres administrateurs des politiques
reçoivent, une fois, un e-mail qui compte les propositions et nomme leurs auteurs, sans
leur description ni leur condition. L'auteur n'est jamais prévenu de la sienne. Chacun
peut refuser ces e-mails dans « Mon compte ».

## Décider d'une proposition

Les propositions en attente viennent en tête de la liste, puis les dernières décidées ou
expirées. Chacune dit ce qu'elle change (« Nouvelle autorisation », ou « Modifie
l’autorisation « … » »), qui l'a proposée et quand, puis qui l'a décidée.

- **Approuver** (un autre administrateur que l'auteur) : cliquez sur « Approuver »,
  confirmez « Approuver « … » ? L’autorisation s’applique aussitôt. » (ou « … est écrite
  désactivée. »). L'autorisation est écrite telle que proposée et s'applique aussitôt.
- **Refuser** (un autre administrateur que l'auteur) : cliquez sur « Refuser » et
  confirmez. Rien n'est ouvert.
- **Retirer** (l'auteur seul) : cliquez sur « Retirer » et confirmez « Retirer la
  proposition « … » ? ».

États d'une proposition : « En attente », « Approuvée », « Refusée », « Retirée »,
« Expirée ». Le badge « Inactive une fois approuvée » signale une autorisation qui sera
écrite désactivée.

Une proposition « Périmée » ne peut plus être approuvée : la politique qu'elle modifie a
changé depuis (« La politique a changé depuis cette proposition : elle ne peut plus être
approuvée. Il faut en faire une nouvelle. »). Son bouton « Approuver » est grisé.

Refus fréquents à l'approbation :

- « Une proposition est approuvée par un autre administrateur que son auteur ».
- « La proposition a expiré : il faut en faire une nouvelle ».
- « Son auteur n’administre plus les politiques d’accès : la proposition ne peut plus être
  approuvée ».
- « La proposition n’est plus acceptée (…) : il faut en faire une nouvelle » : les règles
  ont changé depuis.

## Modifier, désactiver ou supprimer une politique

| Action     | Politique de refus                                                    | Autorisation                                                                                                            |
| ---------- | --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Modifier   | Crayon, puis « Modifier la politique » et « Enregistrer » : immédiat. | Crayon, puis « Proposer une modification » : le même formulaire, déjà rempli, fait une proposition à approuver.         |
| Désactiver | « Désactiver » : immédiat ; « Activer » la remet en service.          | « Désactiver » : immédiat. Elle ne se réactive que par une proposition approuvée.                                       |
| Supprimer  | Corbeille, confirmez « Supprimer la politique « … » ? ».              | Corbeille, confirmez « Supprimer l’autorisation « … » ? Les propositions qui la modifient sont supprimées avec elle. ». |

Une politique désactivée porte le badge « Désactivée ». Désactiver une autorisation rend
périmées les propositions faites avant.

Si une autorisation change pendant que vous remplissez sa modification, le formulaire le
dit : « Cette autorisation a changé depuis l’ouverture du formulaire : annulez, puis
rouvrez-la pour proposer sur ce qu’elle est devenue. ». « Annuler » recharge les listes.

## Bon à savoir

- **Attention aux conditions trop larges.** Une condition remplie par tout le monde (par
  exemple « Identifiant du collaborateur est renseigné ») retire la permission à toute
  l'entreprise, administrateurs compris. Le formulaire le rappelle.
- **Permissions refusées.** Une permission d'administration, une permission que la
  plateforme ne vérifie pas encore, ou une condition sur la ressource pour une permission
  vérifiée sur la personne, sont refusées avec un message qui le dit.
- **Permissions plus acceptées.** Une politique enregistrée avant une règle peut porter
  une permission qui n'est plus offerte : elle apparaît sous « Enregistrées, plus acceptées
  ici : à décocher ».
- **Limites.** Une politique porte sur 50 permissions au plus. 50 propositions au plus
  attendent une décision en même temps dans l'entreprise.
- **Traces.** Chaque politique, proposition et décision est inscrite au journal d'audit,
  avec l'état d'avant. Une proposition décidée ou expirée est supprimée quatre-vingt-dix
  jours plus tard ; le journal garde ce qui a été proposé et décidé.
- **Limite de la double validation.** Elle empêche un administrateur seul d'ouvrir des
  données ; elle ne lie pas deux administrateurs d'accord. Un administrateur qui gère aussi
  les comptes peut prendre la place d'un autre (mot de passe provisoire) : le journal
  d'audit le montre.
- **Partage de connaissances.** Ouvrir la mémoire ou les documents d'une unité à une autre
  ne passe pas par une politique, mais par l'onglet « Partage de connaissances » (voir
  [Partage de connaissances](partage-connaissances.md)).

## Exemples

- **Démonstration** : l'entreprise « Néo Maintenance » contient la politique de refus « Le
  service administratif ne consulte que les interventions terminées ». Elle vise
  `intervention:read` quand toutes ces conditions sont remplies :
  `subject.attributes.department` est égal à `administratif`, `resource.type` est égal à
  `intervention` et `resource.attributes.status` est différent de `completed`.
- **Empêcher l'assistant d'écrire dans la mémoire partagée**, sans retirer ce droit aux
  personnes : un refus sur « Écrire dans la mémoire partagée » (`memory:write`) quand
  `context.actorType` est égal à `agent`.

## Voir aussi

- [Rôles](roles.md) : les permissions qu'accordent les rôles.
- [Organisation](organisation.md) : les attributs des collaborateurs.
- [Circuit de validation](circuit-validation.md) : la permission « Valider les actions de
  son périmètre ».
- [Partage de connaissances](partage-connaissances.md) : ouvrir l'espace d'une unité à une
  autre.
- [Journal d’audit](journal-audit.md) : les traces des politiques et des décisions.

## Références

- ADR-022 (politiques de refus), ADR-023 (attributs), ADR-168 (autorisations proposées
  puis approuvées), ADR-169 (leur écran), ADR-170 (avis aux autres administrateurs),
  ADR-094 (e-mails choisis par chacun).
- `apps/web/components/admin/policies/`, `crates/api/src/routes/admin/policies.rs`,
  `crates/api/src/routes/admin/policy_proposals.rs`,
  `crates/api/src/services/admin/policies.rs`,
  `crates/api/src/services/admin/policy_proposals/`, `crates/core/src/policy_rules/`,
  `crates/core/src/authz/engine.rs`.
