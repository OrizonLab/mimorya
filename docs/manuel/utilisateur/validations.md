# Validations

L'écran « Validations » réunit les actions que l'assistant souhaite réaliser pour vous, ou
pour les personnes dont vous validez les actions, et qui attendent un accord. Vous y
validez ou refusez chaque action, suivez celles qu'un responsable doit décider, déclarez
votre absence et retrouvez l'historique de vos décisions. Les paramètres validés sont
exécutés tels quels : rien ne peut les changer entre votre décision et l'exécution.

## Qui y a accès

- Tout le monde : chacun valide les actions faites pour lui, sans autre permission que
  celle d'utiliser l'assistant (`agent:use`). Sans elle, la carte dit « Vous n’avez plus
  accès à l’assistant : cette demande ne peut pas être décidée. »
- `approval:decide` (« Valider les actions de son périmètre ») : quand votre entreprise
  confie certaines actions à un responsable (onglet « Circuit de validation » de
  l'administration), vous décidez celles des personnes de votre périmètre. Le responsable
  désigné est celui de l'unité principale de la personne, ou de l'unité la plus proche
  au-dessus, qui détient cette permission sur elle.
- La section « Absence » s'affiche pour qui détient `approval:decide`, pour qui a une
  absence déclarée, et pour qui remplace un collègue absent.
- L'assistant ne peut jamais valider lui-même : `approval:decide` ne lui est jamais
  confiée.
- Le nombre affiché à côté de « Validations » dans le menu compte seulement les actions
  que vous pouvez décider. Il est suivi d'un « + » (par exemple « 100+ ») quand la liste ne
  montre que les plus récentes : il y en a au moins autant.

## Quand l'assistant demande une validation

Chaque outil a un risque, affiché sur la carte. Au niveau d'autonomie par défaut,
« Exécution après validation » :

| Risque             | Ce que fait la plateforme          |
| ------------------ | ---------------------------------- |
| « Lecture »        | L'outil s'exécute sans validation. |
| « Brouillon »      | L'outil s'exécute sans validation. |
| « Modification »   | L'action attend une validation.    |
| « Impact externe » | L'action attend une validation.    |
| « Irréversible »   | L'action attend une validation.    |

Le niveau appliqué à une demande se lit dans son détail, dans « Historique »
(« Autonomie ») ; les autres niveaux sont décrits dans
[Circuit de validation](../administration/circuit-validation.md).

La raison de la demande s'affiche sous la carte, par exemple :

- « Action modifiant des données », « Action à impact externe », « Action irréversible » ;
- « Cet outil exige une validation humaine » : l'outil exige une validation dès que le
  niveau d'autonomie le laisse s'exécuter, et personne ne peut lever cette exigence. C'est le cas
  pour envoyer un e-mail ou créer un rendez-vous en votre nom (Microsoft 365, Google
  Workspace, messagerie de l'entreprise) et pour proposer une compétence aux
  administrateurs (« Proposer aux administrateurs des compétences la nouvelle compétence
  « … » ») : vous lisez son texte exact avant qu'il parte ;
- « Validation demandée par le service de décision : … » ou « … · Signalé par le service
  de décision : … » : là où l'entreprise a rendu cet usage actif, le service de décision a relevé un
  signal (destinataire externe, montant élevé, données personnelles, action
  irréversible) ;
- « Validation demandée : cette demande a lu un contenu externe qui contient, ou peut
  contenir, des instructions destinées à l’IA » ou « … · Contenu externe suspect lu pendant
  cette demande » :
  la demande a lu un contenu qui semble vouloir donner des ordres à l'assistant ;
- « Validation demandée : cette conversation a lu plus tôt un contenu externe… » ou « … ·
  Contenu externe suspect lu plus tôt dans cette conversation » : une demande précédente de
  la même conversation a lu un tel contenu, que sa réponse a pu reprendre. Chaque action de
  la suite de cette conversation attend une validation ; une nouvelle conversation repart
  sans. Pour une mission, la raison dit « cette mission a lu plus tôt » ou « … dans cette
  mission » : une de ses étapes précédentes l'a lu.

Une demande dont une action attend une validation est en pause, et sa conversation reste
bloquée jusqu'à la décision.

## Valider ou refuser une action

1. Ouvrez « Validations » dans le menu, ou la conversation de la demande : la même carte
   y apparaît.
2. Lisez la carte « Validation requise » : le risque, le résumé de l'action et, en
   dépliant « Paramètres exacts qui seront exécutés », ce qui sera réellement envoyé.
3. Sous la carte, la ligne « Demandée le … » donne la raison, l'échéance (« expire le
   … ») et, pour vos propres demandes, le lien « voir la demande » vers le détail de la
   demande dans [Historique](historique.md).
4. Ajoutez au besoin un « Commentaire (facultatif) », 500 caractères au plus.
5. Cliquez sur « Valider » ou sur « Refuser ».

Ensuite :

- **validée**, l'action est exécutée avec exactement les paramètres affichés, puis la
  demande reprend, avec les droits de la personne pour qui l'assistant agit, relus à cet
  instant ;
- **refusée**, l'action n'est pas exécutée. L'assistant l'apprend, avec votre commentaire
  s'il y en a un, et poursuit sans elle ;
- si une étape a demandé plusieurs validations, la demande reprend une fois toutes
  décidées ;
- la décision est enregistrée dans le journal d'audit, au nom de qui l'a prise.

## Suivre une action confiée à votre responsable

Si votre entreprise confie certaines actions à un responsable, la carte de votre demande
dit « En attente de la validation de … ». Elle ne vous propose pas de la valider : seul
votre responsable le peut. Vous pouvez en revanche :

1. cliquer sur « Retirer la demande ».

L'action n'est pas exécutée et l'assistant poursuit sans elle. C'est aussi le moyen de
débloquer une conversation quand la carte dit « Plus personne ne peut valider cette
demande : retirez-la pour que l’assistant poursuive sans exécuter l’action. » Retirer
suppose que vous puissiez encore utiliser l'assistant.

Si aucun responsable ne peut décider au moment où l'assistant demande l'action, elle est
refusée aussitôt (« Aucun responsable habilité à valider cette action ») et l'assistant
poursuit sans elle.

## Décider les actions de votre équipe

Comme responsable :

1. Ouvrez « Validations ». Les actions des personnes de votre périmètre portent « Pour … »
   avec leur nom.
2. Lisez l'action et ses paramètres exacts. Vous ne voyez pas la demande de la personne
   ni sa conversation : seulement l'action à décider.
3. Cliquez sur « Valider » ou « Refuser », avec un commentaire si besoin.

Si un relais d'envoi d'e-mails est configuré, vous recevez un e-mail quand une demande
vous attend, puis un rappel la veille de son échéance. Ces e-mails ne contiennent ni
l'action ni ses paramètres : ils vous renvoient vers « Validations », où votre droit est
vérifié. Vous pouvez les refuser dans [Mon compte](mon-compte.md) (« Les demandes qui
attendent ma décision »).

Votre droit est vérifié à l'affichage et à chaque décision : si vous l'avez perdu, les
demandes en attente de cette personne disparaissent de votre page, paramètres compris.

## Déclarer son absence

Pendant une absence, un collègue que vous désignez décide à votre place les demandes qui
vous attendent comme responsable, à condition qu'il détienne lui-même le droit de valider
les actions des personnes concernées : le désigner ne lui en donne aucun.

1. Dans la section « Absence », choisissez votre « Remplaçant ». La liste propose les
   collègues actifs qui détiennent `approval:decide`.
2. Choisissez « Du » (aujourd'hui : l'absence commence tout de suite) et « Au (inclus) ».
   Une absence dure au plus 90 jours.
3. Cliquez sur « Déclarer mon absence ».

La section dit alors « … vous remplace du … au … », et que les demandes qui vous
attendent lui sont présentées, avec leurs e-mails. Vous pouvez toujours les décider
vous-même : la première décision l'emporte. « Mettre fin à l’absence » y met fin tout de
suite.

- Une seule absence à la fois : pour en changer, mettez fin à la première, puis déclarez
  la nouvelle.
- Si personne ne peut vous remplacer, la section dit « Aucun collègue ne détient le droit
  de valider des actions : personne ne peut vous remplacer. »
- Un administrateur des comptes peut déclarer votre absence pour vous. La section le
  dit : « Absence déclarée pour vous par …, depuis l’administration. »
- Messages possibles : « Désignez un collègue : vous ne pouvez pas vous remplacer
  vous-même. », « La fin de l’absence doit être à venir. », « La fin de l’absence doit
  suivre son début. », « Une absence déclarée dure au plus 90 jours : déclarez la suite
  plus tard. », « Ce collègue n’existe pas ou son compte n’est pas actif. »

## Remplacer un collègue absent

Quand un collègue vous a désigné, la section « Absence » dit « Vous remplacez … du … au
… : ses demandes que vous avez le droit de valider s’affichent ci-dessous. »

- Ces demandes portent « En l’absence de … ». Vous les décidez comme les vôtres.
- Vous ne voyez que celles que vous avez le droit de valider, et pas ce que l'absent a
  déjà décidé.
- Pendant l'absence, l'e-mail d'une nouvelle demande et le rappel de la veille vous sont
  envoyés à vous, et non à l'absent, pour les demandes que vous pouvez décider.
- Le remplacement ne se transmet pas : le remplaçant d'un remplaçant ne décide pas pour le
  premier absent.

## Échéances

- Une demande de validation expire 7 jours après sa création. L'échéance s'affiche sous
  la carte (« expire le … »).
- Passée l'échéance, la demande devient « Expirée » et l'assistant poursuit sans
  l'action : aucune conversation ne reste bloquée plus d'une semaine.
- Un responsable (ou son remplaçant) reçoit un rappel par e-mail 24 heures avant
  l'échéance. La personne qui décide ses propres demandes n'en reçoit pas : elle les voit
  dans sa conversation.

## Historique

Sous les demandes en attente, la carte « Historique » liste celles qui n'attendent plus,
la plus récente en haut : l'action, son risque, son état et la date de la décision. Une
ligne précise « Pour …, décidée par … » quand un responsable a décidé, ou « Retirée par
… » quand la personne a retiré une demande confiée à son responsable.

Les états d'une demande de validation, ici et dans [Historique](historique.md) :

| État           | Signification                                                                                                    |
| -------------- | ---------------------------------------------------------------------------------------------------------------- |
| « En attente » | La demande attend une décision.                                                                                  |
| « Validée »    | L'action a été validée.                                                                                          |
| « Refusée »    | L'action a été refusée ou retirée.                                                                               |
| « Expirée »    | Personne n'a décidé avant l'échéance.                                                                            |
| « Annulée »    | La demande s'est arrêtée avant la décision (arrêt d'une mission, étape perdue lors d'un redémarrage du serveur). |

La page montre vos 100 demandes les plus récentes, celles qui attendent une décision
d'abord : une demande en attente n'est jamais laissée de côté pour une demande décidée.
Quand il y en a davantage, elle le dit en bas : « Seules les 100 validations les plus
récentes sont listées, celles qui attendent une décision d'abord ; les plus anciennes ne le
sont pas. » Quand rien n'attend, elle affiche
« Aucune action en attente de validation ».

## Bon à savoir

- **Rien ne change entre la validation et l'exécution** : si un administrateur modifie ou
  désactive l'outil entre-temps, l'action validée n'est pas exécutée et l'assistant en
  est informé.
- **Messages fréquents** :
  - « Cette demande a déjà été traitée » : quelqu'un d'autre (vous dans un autre onglet,
    votre remplaçant, l'expiration) a décidé avant vous ;
  - « La demande de l’assistant est terminée : cette action ne peut plus être décidée. » ;
  - « La demande de validation est en cours de préparation : réessayez dans un instant. » ;
  - « Demande de validation introuvable » : la demande n'existe pas ou ne vous concerne
    pas.
- **Tâches planifiées, missions et déclencheurs** : leurs actions attendent votre
  validation dans leur conversation. Vous pouvez en être prévenu par e-mail (« Mes tâches
  planifiées, missions et déclencheurs qui attendent ma validation », dans
  [Mon compte](mon-compte.md)).
- **Depuis une messagerie** : certaines actions se valident aussi depuis Slack, Telegram
  ou Teams (voir [Messageries instantanées](messageries-instantanees.md)) ; chaque action
  y montre la même raison qu'ici, après « Pourquoi : ».

## Voir aussi

- [Conversations](conversations.md) : la carte de validation dans la conversation.
- [Historique](historique.md) : le détail d'une demande et de ses validations.
- [Mon compte](mon-compte.md) : choisir les e-mails reçus.
- [Circuit de validation (administration)](../administration/circuit-validation.md) :
  quels risques vont au responsable.
- [Utilisateurs (administration)](../administration/utilisateurs.md) : déclarer
  l'absence d'un collaborateur empêché.

## Références

- ADR-059 (validation par un responsable), ADR-060 (responsable prévenu par e-mail),
  ADR-061 (expiration des demandes), ADR-062 (relance la veille), ADR-071 (délégation
  pendant une absence), ADR-072 (avis au remplaçant), ADR-073 (absence déclarée dans
  « Validations »), ADR-078 et ADR-079 (absence déclarée par l'administrateur), ADR-082
  (auteur d'une tâche planifiée prévenu), ADR-094 (e-mails choisis), ADR-100 (compétences
  proposées par l'assistant), ADR-129, ADR-136 et ADR-141 (validations dans les
  messageries), ADR-213 (service de décision, D5 et D6), ADR-252 (raison dite dans les
  messageries), ADR-257 (contenu suspect lu plus tôt dans la conversation ou la mission).
