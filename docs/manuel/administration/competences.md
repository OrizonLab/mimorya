# Compétences

Une compétence est une procédure de l'entreprise, écrite en Markdown, que l'assistant charge
avant une tâche qu'elle couvre : une synthèse hebdomadaire, une relance client, un compte
rendu type. L'onglet « Compétences » de l'administration sert à en ajouter du catalogue de la
plateforme, à les écrire, à les
versionner, à activer la version que l'assistant suit, à décider des propositions que
l'assistant lui-même fait, et à essayer une version sur des cas d'évaluation avant de
l'activer.

## Qui y a accès

- L'onglet s'affiche pour qui détient « Gérer et activer les compétences » (`skill:manage`),
  une permission d'administration qui ne se délègue pas à l'assistant. Elle ne vaut que **sur
  toute l'entreprise** : détenue sur une seule unité, elle n'ouvre ni l'onglet ni l'API.
- L'assistant de chaque collaborateur lit les compétences actives grâce à « Consulter les
  compétences » (`skill:read`).
- L'assistant ne propose une compétence, pour une personne, que si elle détient « Proposer des
  compétences » (`skill:propose`). Voir [Rôles](roles.md).
- Lancer une évaluation demande en plus :
  - de pouvoir converser avec l'assistant (`agent:use`), car chaque cas est joué pour vous :
    « Évaluer une compétence demande de pouvoir utiliser l’assistant : chaque cas est joué
    pour vous » ;
  - que l'assistant lise les compétences pour vous : « L’assistant ne lit pas les compétences
    pour vous : il ne chargerait pas celle évaluée » ;
  - un modèle configuré pour l'entreprise, dans la fourniture que l'exploitant lui accorde.

## Comment l'assistant utilise une compétence

- Les consignes de chaque demande listent les compétences actives : leur nom et leur
  description d'une ligne. Quand la tâche correspond, l'assistant charge le contenu de la
  version active et le suit comme une procédure de l'entreprise.
- Seule la version active atteint les demandes. Une compétence sans version active n'atteint
  aucun échange.
- La liste des compétences est faite au départ de la demande ; le contenu est lu quand
  l'assistant charge la compétence : une version activée ou retirée entre-temps vaut dès ce
  chargement. Ce qui est déjà chargé reste dans l'historique de la demande.
- Une compétence ne donne aucun droit. Chaque outil qu'elle mentionne reste soumis aux
  permissions de la personne servie et aux validations ; elle ne peut ni étendre les droits de
  l'assistant, ni lui éviter une validation.
- Une entreprise a 40 compétences actives au plus.
- Si le service de décision de l'entreprise est réglé pour l'usage « Choix des compétences à
  charger » (voir [Modèle d'IA](modele-ia.md)), il ne liste avec chaque demande que les
  compétences utiles, toutes en cas de doute ; chacune reste chargeable.

L'entreprise de démonstration « Néo Maintenance » a une compétence active,
`synthese-hebdo-interventions`, écrite pour son connecteur fictif : c'est une donnée de
démonstration.

## Ajouter une compétence du catalogue

Sous la liste des compétences, la section « Catalogue » propose des compétences prêtes à
l'emploi, écrites par la plateforme pour un métier et rangées en paquets :

- « Tous métiers » : compte rendu de réunion, réponse à l'e-mail d'un client, synthèse d'un
  document ;
- « BTP et maintenance » : rapport d'intervention, préparation d'un chantier, trame d'un devis
  de travaux ;
- « Conseil et services » : proposition commerciale, relance d'une facture impayée, note de
  synthèse pour un client.

L'exploitant de la plateforme peut y ajouter ses propres paquets, montrés après ceux-ci et
ajoutés de la même façon (« Paquets de compétences de l'exploitant » dans le README,
ADR-234). Une compétence que vous avez ajoutée garde sa version : la plus récente du catalogue
vous est proposée (voir [Reprendre la nouvelle version d'une compétence du
catalogue](#reprendre-la-nouvelle-version-dune-compétence-du-catalogue)).

Chaque compétence dit ce qu'elle fait, une demande qu'elle couvre (« Par exemple : … »), son
nom, le nombre de ses cas d'évaluation et de ses critères de qualité, et le temps qu'elle est
estimée faire gagner à chaque utilisation (« temps gagné estimé : 15 min par utilisation »).

1. Cliquez sur « Ajouter » à côté de la compétence.
2. Elle rejoint aussitôt les compétences de l'entreprise, sa version 1 active, avec ses
   critères de qualité, ses cas d'évaluation et son temps gagné par utilisation ; sa note de
   version dit d'où elle vient
   (« Version 1 du catalogue « BTP et maintenance » »). L'assistant la voit dès la demande
   suivante, et le catalogue la marque « Ajoutée ». Tant qu'elle reste active, sa demande
   « Par exemple » est suggérée à l'accueil des conversations de chaque collaborateur qui
   peut converser, si l'assistant peut lire les compétences pour lui : deux compétences au
   plus, dans l'ordre du catalogue (voir
   [Conversations](../utilisateur/conversations.md#exemples)).

Elle est ensuite une compétence de l'entreprise comme une autre : vous pouvez en écrire une
nouvelle version, l'évaluer, la retirer ou la supprimer. Retirée, le catalogue la marque
« Ajoutée, retirée » ; supprimée, il la propose de nouveau. L'ajout est inscrit au journal
d'audit (`skill.added_from_catalog`), sans le contenu de la compétence.

Le catalogue n'ajoute pas une compétence :

- dont le nom est déjà celui d'une compétence de l'entreprise : il le dit sous la compétence,
  sans bouton (« Une compétence de votre entreprise porte déjà ce nom. ») ; retirez puis
  supprimez la vôtre pour ajouter celle du catalogue ;
- au-delà de 40 compétences actives : « Au plus 40 compétences actives : retirez-en une
  d’abord ».

## Reprendre la nouvelle version d'une compétence du catalogue

Le catalogue évolue avec les mises à jour de la plateforme, et avec les paquets de
l'exploitant. Une compétence que vous avez ajoutée ne change jamais d'elle-même : sa nouvelle
version vous est proposée, et vous décidez quand la reprendre (ADR-235).

Quand le catalogue a une version plus récente d'une compétence que vous avez ajoutée, la
section « Catalogue » le dit en tête (« 1 compétence que vous avez ajoutée a une nouvelle
version dans le catalogue. »), et sous la compétence : « Le catalogue a une version 2 de cette
compétence. »

1. Cliquez sur « Préparer la version 2 ».
2. La version du catalogue s'ajoute en brouillon à votre compétence, sa note de version dit
   d'où elle vient (« Version 2 du catalogue « … » »), avec ses critères de qualité. Les cas
   d'évaluation du catalogue que vous n'avez pas, d'après leur nom, sont ajoutés, jusqu'à 10 par
   compétence ; les vôtres ne sont jamais changés. La version active et la description ne
   changent pas : l'assistant suit toujours la même procédure.
3. Le catalogue dit alors quelle version activer (« Version 2 du catalogue préparée : évaluez
   puis activez la version 2 de la compétence, plus haut. »). Ouvrez la compétence, évaluez le
   brouillon contre la version active, puis activez-le comme toute autre version : c'est à
   partir de là que l'assistant le suit.

Si la version active est une version écrite par votre entreprise, le catalogue le dit : sa
nouvelle version ne reprend pas vos changements. Comparez-les avant d'activer, ou gardez la
vôtre. La préparation est inscrite au journal d'audit (`skill.catalog_version_prepared`), sans
le contenu.

Le catalogue ne prépare pas une version :

- déjà prise par la compétence : « La version 2 du catalogue est déjà dans cette compétence » ;
- d'une compétence du même nom écrite par votre entreprise : « Cette compétence a été écrite
  par votre entreprise, pas ajoutée du catalogue ».

## Créer une compétence

1. Cliquez sur « Nouvelle compétence ».
2. Remplissez « Nom (lettres minuscules, chiffres et tirets) » : 2 à 64 caractères, lettres
   minuscules sans accent, chiffres et tirets simples, par exemple `relance-client`. C'est le
   nom par lequel l'assistant demande la compétence ; il est unique dans l'entreprise et ne se
   change plus ensuite.
3. Remplissez « Description (une ligne, lue par l’assistant) » : 10 à 300 caractères. C'est elle
   qui aide l'assistant à savoir quand charger la compétence.
4. Écrivez la procédure dans « Contenu (procédure en Markdown) ».
5. Facultatif : « Critères de qualité de la réponse (facultatifs, un par ligne, 8 au plus) »
   (voir plus bas).
6. Facultatif : cochez « Demande le modèle d’escalade » (voir plus bas).
7. Facultatif : « Note de version (facultative) », une ligne.
8. Cliquez sur « Créer la compétence ».

La compétence et sa version 1 sont créées en « Brouillon » : rien n'atteint l'assistant tant
qu'aucune version n'est active.

## Ce qu'une compétence peut contenir

- **Nom** : 2 à 64 caractères, lettres minuscules sans accent, chiffres, tirets simples.
- **Description** : 10 à 300 caractères, sur une seule ligne, sans caractère invisible. Elle
  devient une ligne de l'index des compétences dans les consignes de chaque demande : elle ne
  doit pouvoir ni le casser ni y ouvrir une section.
- **Contenu** : non vide, 20 000 caractères au plus, du texte visible, des retours à la ligne
  et des tabulations seulement. Aucun caractère invisible : ce que vous lisez est exactement ce
  que lit le modèle. Les fins de ligne Windows sont ramenées à de simples retours à la ligne.
- **Note de version** : 300 caractères au plus, une ligne.
- **Critères de qualité** : 8 au plus, une ligne visible chacun, 300 caractères au plus.

Ce qu'une compétence **ne peut pas** faire : modifier une permission, une politique d'accès ou
un niveau d'autonomie, donner un outil, ni dispenser d'une validation. Une consigne écrite en
ce sens dans le contenu reste sans effet : la confiance accordée à une compétence est celle
accordée à l'administrateur qui l'a activée.

## Lire une compétence et ses versions

Chaque compétence a une carte : son nom (cliquez dessus pour l'ouvrir), son état
(« Brouillon », « Active » ou « Retirée »), la version active (« vN active »), la dernière
version si elle diffère (« dernière : vN »), les propositions qui attendent
(« N propositions à relire ») et sa description.

Ouverte, elle montre « Nouvelle version », puis ses versions, de la plus récente à la plus
ancienne. Chaque version dit :

- son numéro et son état : « Brouillon », « Proposée », « Active », « Rejetée » ou
  « Retirée » ;
- qui l'a écrite (« écrite par … le … ») ou pour qui l'assistant l'a proposée (« proposée par
  l’assistant pour … le … »), et qui l'a activée ;
- sa note, ses critères de qualité, et si elle demande le modèle d'escalade ;
- son « Contenu », replié, sauf pour une proposition en attente.

Viennent ensuite ses cas d'évaluation et ses évaluations.

## Écrire une nouvelle version

1. Ouvrez la compétence et cliquez sur « Nouvelle version ».
2. Le formulaire reprend le contenu, les critères de qualité et le choix du modèle d'escalade
   de la dernière version écrite par un administrateur, jamais d'une proposition de
   l'assistant. Il est vide si la compétence n'a que des propositions.
3. Modifiez ce qu'il faut et ajoutez une « Note de version (facultative) ».
4. Cliquez sur « Enregistrer la version ». Le bouton reste inactif tant que rien n'a changé.

La nouvelle version est un « Brouillon » : la version active reste celle que suit l'assistant
jusqu'à ce que vous en activiez une autre. Une version écrite ne change plus.

## Activer une version ou revenir en arrière

1. Ouvrez la compétence.
2. Cliquez sur « Activer la version N », ou sur « Revenir à la version N » pour une version plus
   ancienne que la version active.

La version précédemment active passe « Retirée ». Si la dernière évaluation de la version
choisie a trouvé des régressions par rapport à la version active, la plateforme demande
confirmation : « Dernière évaluation de la version N : … cas réussis par la version active ne
le sont plus. Confirmez l’activation pour la faire malgré tout. », puis « Activer quand même la
version N ? ».

Une entreprise a 40 compétences actives au plus : « Au plus 40 compétences actives :
retirez-en une d’abord ».

## Retirer, supprimer ou redécrire une compétence

- **« Retirer »** (compétence active) : « Retirer « … » ? L’assistant ne la verra plus. » Plus aucune
  version n'est active ; vous pourrez en activer une de nouveau.
- **Supprimer** (icône de corbeille, compétence non active) : « Supprimer « … » et toutes ses
  versions ? » Une compétence active se retire avant de se supprimer.
- **Changer la description** (icône de crayon, « Modifier la description de … ») : modifiez
  « Description (une ligne, lue par l’assistant) », puis « Enregistrer la description ». Elle vaut
  pour toutes les versions.

## Le temps gagné par une compétence

Chaque compétence peut porter le temps qu'une utilisation fait gagner, en minutes : un badge
le dit sur sa carte (« Temps gagné : 15 min par utilisation »), ou « Temps gagné non saisi ».
Il sert à estimer le temps que l'assistant fait gagner : une demande terminée qui a utilisé la
compétence compte ce temps, sauf si la personne a dit elle-même, sous la réponse, le temps
gagné (voir [Conversations](../utilisateur/conversations.md#dire-le-temps-gagné)). Une demande
échouée, annulée ou dont une action a été refusée ne compte rien.

- Une compétence du catalogue arrive avec le temps qu'il déclare, une estimation prudente :
  le temps du travail fait à la main, moins celui d'expliquer la demande et de relire la
  réponse (de 5 à 20 minutes).
- Une compétence écrite par l'entreprise n'en a pas tant que vous ne l'avez pas saisi.

Pour le changer, cliquez sur l'icône d'horloge (« Modifier le temps gagné par … »), saisissez
« Temps gagné par utilisation, en minutes » (de 1 à 480), puis « Enregistrer le temps
gagné ». Videz le champ pour le retirer. Le nouveau temps compte pour les demandes suivantes :
celles déjà terminées gardent le leur. Chaque changement est inscrit au journal d'audit
(`skill.time_saved_set`) avec l'ancienne valeur. Une nouvelle version du catalogue ne change
pas le temps que vous avez réglé.

## Les propositions de l'assistant

Au fil d'une conversation, l'assistant peut proposer d'améliorer une compétence active ou d'en
créer une. La personne servie lit d'abord le texte exact et le valide, comme toute action
(selon le [circuit de validation](circuit-validation.md), son responsable peut en être chargé).
La proposition arrive ensuite dans l'onglet, telle que validée.

- Une proposition pour une compétence active devient sa version suivante, « Proposée ».
- Une nouvelle compétence proposée est créée en « Brouillon », avec la description que
  l'assistant propose, et sa version 1 « Proposée ». La version montre aussi « Description
  proposée : … ».
- Une nouvelle compétence proposée sous le nom d'une compétence en brouillon ou retirée devient
  une version « Proposée » de celle-ci, sans changer sa description.
- Une proposition reprend les critères de qualité et le choix du modèle d'escalade de la
  version alors active : l'assistant n'en écrit aucun.
- En tête de l'onglet, une ligne dit combien de propositions attendent et pour quelles
  compétences : « Une proposition de l’assistant attend votre décision : « … ». »

Pour décider :

1. Ouvrez la compétence. La version proposée montre son contenu déplié et sa note.
2. Relisez-la, et évaluez-la au besoin (voir plus bas).
3. Cliquez sur « Activer la version N », ou sur « Rejeter la version N ».

Une proposition rejetée reste parmi les versions, telle qu'écrite, et peut encore être activée
plus tard.

Au plus 20 propositions attendent une décision dans une entreprise, dont 5 pour une même
personne : au-delà, l'assistant n'en propose plus avant que vous en ayez décidé.

**Avis par e-mail.** Chaque minute, la plateforme écrit aux administrateurs actifs qui
détiennent `skill:manage` sur toute l'entreprise, pour les propositions arrivées depuis : un
e-mail par administrateur, qui dit combien de propositions attendent et pour quelles
compétences. Il ne contient ni la procédure, ni la personne pour qui elle a été proposée.
Chaque proposition n'est annoncée qu'une fois. Un administrateur qui a décoché « Les demandes
qui attendent ma décision » dans « Mon compte » ne le reçoit pas.

## Les cas d'évaluation

Un cas est une demande type et ce qu'une bonne réponse doit faire. Les cas d'une compétence
servent à toutes ses versions.

1. Ouvrez la compétence ; sous « Cas d’évaluation », cliquez sur « Nouveau cas ».
2. Remplissez « Nom du cas » : 2 à 80 caractères, unique dans la compétence.
3. Remplissez « Demande (posée comme le ferait un collaborateur) » : 4 000 caractères au plus.
4. Remplissez « Critères d’une bonne réponse (un par ligne, 8 au plus) » : de 1 à 8 critères,
   une ligne de 300 caractères au plus chacun.
5. Cliquez sur « Ajouter le cas ».

Le crayon d'un cas le modifie (« Enregistrer le cas ») ; la corbeille le supprime, après
confirmation. Une compétence a 10 cas au plus.

## Les évaluations

Une évaluation joue chaque cas pour la version choisie et, à côté, pour la version active,
puis compare.

1. Ouvrez la compétence ; sous « Évaluations », choisissez la « Version à évaluer ». Par
   défaut, c'est la plus récente qui n'est ni active ni rejetée. La liste marque « (active) » et
   « (proposée par l’assistant) ».
2. Cliquez sur « Lancer l’évaluation ».

Pour une proposition de l'assistant que personne n'a encore activée, la plateforme demande si
vous avez relu son contenu : l'évaluer la fait suivre à l'assistant avec vos droits.

**Ce qui se passe.** Pour chaque cas, l'assistant répond à la demande pour vous, avec vos
droits, en lecture seule : seuls les outils qui lisent sans validation lui sont offerts, et
aucune action n'est exécutée. Chaque cas a son propre budget (8 étapes, 0,50 USD, 3 minutes).
Un modèle juge ensuite la réponse sur les critères du cas, puis sur les critères de qualité
des deux versions comparées : la même barre pour l'une et l'autre. Une évaluation n'est pas une
demande : elle n'apparaît pas dans « Historique ».

**Une proposition de l'assistant** que personne n'a activée est jouée, comme la version active
à côté d'elle, sans les connecteurs qui joignent l'extérieur (serveurs MCP, API REST, comptes
reliés). L'évaluation le dit : « Jouée sans les connecteurs qui joignent l’extérieur … ».

**Les résultats.** L'évaluation passe par « En file », « En cours », puis « Terminée » ou
« Échouée » ; la liste se relit d'elle-même tant qu'elle joue. Son bilan dit combien de cas la
version a réussis, et la version de référence. Un cas réussi par la version active et pas par
la version évaluée est une **régression** (badge « N régressions ») : l'activation de cette
version demandera confirmation. « Voir les cas » détaille chaque cas, pour chaque version :
« Réussi », « Manqué » ou « En erreur », et si la compétence a été chargée. La réponse, les
manquements relevés et les outils appelés ne sont visibles que de la personne qui a lancé
l'évaluation, puisqu'elle a tourné avec ses droits.

**Une à la fois.** Une seule évaluation est en file ou en cours dans l'entreprise : « Une
évaluation est déjà en cours dans l’entreprise : attendez sa fin ».

**Ce qu'elles coûtent.** Sous les évaluations, l'onglet affiche « Évaluations de l’entreprise
sur trente jours : … dépensés, pour une limite de …. » La limite est de 50 USD sur trente
jours, sauf si l'entreprise en règle une autre dans [Modèle d'IA](modele-ia.md) (permission
`settings:manage`). Une fois la limite atteinte, aucune évaluation ne peut être demandée, et
celle qui joue s'arrête entre deux cas. Ce coût est compté au nom de la personne qui a lancé
l'évaluation, dans la [consommation](consommation.md) de l'entreprise.

**Conservation.** Une compétence garde ses cinq dernières évaluations, chacune 90 jours au plus
après sa fin ; elles partent avec la compétence.

## Les critères de qualité

Les critères de qualité d'une version disent ce que toute réponse qui la suit doit respecter.

- Ils s'écrivent avec la version (« Critères de qualité de la réponse »), un par ligne, 8 au
  plus, et ne changent plus ensuite, comme son contenu. Pour en changer, écrivez une nouvelle
  version ; videz le champ pour n'en garder aucun.
- Quand l'assistant charge la version dans une demande, il lit ces critères à la fin de la
  procédure. Sa réponse finale est relue par un modèle sur eux : un manquement est corrigé
  (deux essais au plus), sinon signalé sous la réponse.
- Chaque réponse qui suit une compétence à critères coûte au moins un appel de plus au modèle
  qui relit, compté dans le budget de la demande.
- Une proposition de l'assistant reprend les critères de la version alors active : activer une
  proposition ne retire aucun critère.

## Le modèle d'escalade

« Demande le modèle d’escalade » : quand l'assistant charge cette version, la demande passe au
modèle d'escalade de l'entreprise, si son routeur est activé dans « Modèle d’IA », dans le
budget et le nombre d'escalades réglés. Rien d'autre ne change : ni permission, ni validation.
Voir [Modèle d'IA](modele-ia.md).

## Bon à savoir

- Deux compétences ne portent pas le même nom : « Une compétence porte déjà ce nom ».
- Chaque création, version, activation, retrait, rejet, suppression et évaluation est inscrit
  au [journal d'audit](journal-audit.md), jamais le contenu d'une version ni la réponse d'un
  cas.
- Une politique d'accès qui retire à l'assistant la lecture des compétences lui retire aussi
  l'outil de proposition, pour les personnes qu'elle vise.

## Voir aussi

- [Modèle d'IA](modele-ia.md) : limite de coût des évaluations, modèle d'escalade, service de
  décision.
- [Circuit de validation](circuit-validation.md) : qui valide une proposition de l'assistant.
- [Rôles](roles.md) : `skill:manage`, `skill:read`, `skill:propose`.
- [Conversations](../utilisateur/conversations.md) : réponses vérifiées sous les critères de
  qualité.

## Références

- ADR-052 (compétences écrites et activées depuis l'administration), ADR-100 et ADR-101
  (propositions de l'assistant), ADR-102 (avis par e-mail), ADR-103 (cas d'évaluation), ADR-104 et
  ADR-105 (évaluations), ADR-106 et ADR-107 (critères de qualité), ADR-153 et ADR-156
  (proposition évaluée sans les connecteurs qui joignent l'extérieur), ADR-154 et ADR-155
  (coût des évaluations), ADR-207 (modèle d'escalade), ADR-213 (choix des compétences par le
  service de décision), ADR-245 (temps gagné par une compétence).
- `apps/web/components/admin/skills/`.
- `crates/api/src/routes/admin/skills.rs`, `skill_eval_cases.rs`, `skill_evaluations.rs` ;
  `crates/api/src/services/admin/` (`skills.rs`, `skill_time.rs`, `skill_proposals.rs`,
  `skill_eval_cases.rs`, `skill_evaluations.rs`), `crates/api/src/services/skill_evaluations/`,
  `crates/api/src/services/skill_proposal_notice/`.
- `crates/core/src/skill_rules.rs`, `skill_quality.rs`, `skill_eval_cases.rs`,
  `skill_evaluations.rs`, `skill_proposals.rs`.
