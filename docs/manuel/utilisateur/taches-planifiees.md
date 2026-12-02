# Tâches planifiées

Une tâche planifiée est une demande que l'assistant traite pour vous, seul, les jours de la
semaine et à l'heure que vous choisissez : « chaque lundi à 8 h, fais le point sur les
interventions de la semaine ». Chaque occurrence part dans une nouvelle conversation, à
votre nom et avec vos droits au moment où elle part. L'onglet « Tâches planifiées »
d'[Automatisations](automatisations.md) sert à les créer, à suivre ce qu'est devenue la
dernière occurrence, à les modifier, à les mettre en pause et à les supprimer.

## Qui y a accès

- L'onglet « Tâches planifiées » est montré à tout le monde. Chacun n'y voit que ses
  propres tâches : celles d'un collègue n'apparaissent jamais, pas même à un
  administrateur.
- Créer une tâche, reprendre une tâche en pause ou modifier une tâche active demande la
  permission `agent:use` (« Converser avec l’assistant »). Sans elle, la carte « Nouvelle
  tâche » affiche « Vous n’avez pas le droit d’utiliser l’assistant : vous ne pouvez pas
  planifier de tâche. » à la place du formulaire.
- Mettre en pause, supprimer et modifier une tâche en pause ne demandent aucune
  permission : qui a perdu `agent:use` peut toujours arrêter ses tâches.

## Créer une tâche planifiée

1. Ouvrez « Automatisations » dans le menu, puis l'onglet « Tâches planifiées ».
2. Dans la carte « Nouvelle tâche », remplissez « Intitulé » (une ligne, 120 caractères au
   plus, par exemple « Point du lundi »).
3. Écrivez dans « Demande à l’assistant » ce que l'assistant doit faire, comme vous l'écririez
   dans une conversation (4 000 caractères au plus).
4. Sous « Jours », cochez les jours de la semaine (« Lun » à « Dim »). Le formulaire
   propose du lundi au vendredi.
5. Choisissez l'« Heure » (heures et minutes).
6. Vérifiez le « Fuseau horaire ». Le formulaire propose celui de votre navigateur (par
   exemple `Europe/Paris`) ; la liste contient tous les fuseaux qu'il connaît.
7. Cliquez sur « Planifier ».

La tâche apparaît dans la liste avec le badge « Active ». Sa carte dit quand elle part, en
toutes lettres (« Du lundi au vendredi à 8 h 00 », « Tous les jours à 7 h 30 » ou « Chaque
lundi et jeudi à 9 h 15 »), son fuseau entre parenthèses, puis « Prochaine occurrence : » avec
la date et l'heure, lues dans ce fuseau.

La création est inscrite au journal d'audit de l'entreprise avec les jours, l'heure, le
fuseau et l'état de la tâche, jamais le texte de la demande.

## Ce qui se passe à l'heure prévue

1. Chaque minute, la plateforme cherche les tâches dont l'heure est venue.
2. L'occurrence part comme une demande de votre part, dans une nouvelle conversation
   intitulée comme la tâche. Elle apparaît dans vos « Conversations ».
3. L'assistant travaille avec vos droits tels qu'ils sont à ce moment, et le niveau
   d'autonomie de votre entreprise. Les actions qui demandent une validation suivent le
   circuit habituel : elles vous attendent dans « Validations », ou attendent votre
   responsable.
4. La carte de la tâche note ce qu'est devenue l'occurrence : « Dernière occurrence, le … »
   suivi d'un badge, et le lien « Ouvrir la conversation du dernier lancement ».

Une occurrence ne part qu'une fois, même si plusieurs serveurs de la plateforme tournent
ensemble.

## Lire ce qu'est devenue la dernière occurrence

Le badge de « Dernière occurrence » prend l'une de ces valeurs :

| Badge                       | Signification                                                                                                                                                     |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| « Lancée »                  | La demande est partie ; le lien ouvre sa conversation.                                                                                                            |
| « Précédente non terminée » | La demande lancée par une occurrence précédente était encore en cours ou attendait une validation : celle-ci n'est pas partie.                                    |
| « Non rattrapée »           | Le service était arrêté à l'heure prévue et n'a pas pu lancer l'occurrence dans l'heure qui suivait : elle est abandonnée.                                        |
| « Refusée »                 | Votre compte ne pouvait pas agir à l'heure prévue (compte désactivé, mot de passe provisoire à remplacer, permission `agent:use` retirée, entreprise suspendue…). |
| « Échec »                   | Le démarrage a échoué (par exemple, aucun modèle n'était disponible) ; la tâche repart à son heure suivante.                                                      |

Sous le badge, la plateforme écrit la raison en français, par exemple : « La demande d’une
précédente occurrence n’était pas terminée (en cours ou en attente de validation) :
celle-ci n’a pas été lancée. »

## Valider ce que la tâche demande

Quand la demande lancée par la tâche attend votre validation :

1. Ouvrez « Validations », ou cliquez sur « Ouvrir la conversation du dernier lancement »
   dans la carte de la tâche.
2. Lisez l'action et ses paramètres, puis validez-la ou refusez-la (voir
   [Validations](validations.md)).

Tant que cette demande attend, les occurrences suivantes ne partent pas : elles sont
notées « Précédente non terminée ».

Si vous avez gardé l'e-mail « Mes tâches planifiées, missions et déclencheurs qui attendent
ma validation » (dans « Mon compte », section « E-mails reçus »), la plateforme vous écrit
« Votre tâche planifiée « … » attend votre validation ». L'e-mail donne le nombre d'actions,
leurs risques, l'échéance et le lien vers la conversation, jamais les actions ni leurs
paramètres. Une demande que votre responsable doit valider est annoncée à lui, pas à vous.
Aucun e-mail ne part si l'exploitant de la plateforme n'a pas configuré l'envoi d'e-mails.

## Modifier une tâche

1. Dans la carte de la tâche, cliquez sur « Modifier ».
2. Changez l'intitulé, la demande, les jours, l'heure ou le fuseau.
3. Cliquez sur « Enregistrer », ou sur « Annuler » pour fermer le formulaire sans rien
   changer.

Si vous ne changez ni les jours, ni l'heure, ni le fuseau, la prochaine occurrence reste
la même, même si elle est déjà due. Sinon, elle est recalculée à partir du nouvel horaire.
Les refus de la plateforme s'affichent sous le formulaire, tels qu'elle les écrit.

## Mettre en pause et reprendre

- Cliquez sur « Mettre en pause » : le badge devient « En pause » et plus aucune
  occurrence ne part.
- Cliquez sur « Reprendre » pour la relancer : la prochaine occurrence est recalculée à
  partir de maintenant. Reprendre demande la permission `agent:use`.

## Supprimer une tâche

Cliquez sur « Supprimer » dans la carte de la tâche. La tâche disparaît aussitôt, sans
demande de confirmation. Les conversations qu'elle a ouvertes restent dans vos
« Conversations ».

## Bon à savoir

- **Vingt tâches au plus** par personne. À vingt, la carte « Nouvelle tâche » affiche
  « Vous avez 20 tâches planifiées, le maximum : supprimez-en une d’abord. »
- **Une fois par jour au plus** : une tâche part au plus une fois par jour coché, à une
  seule heure. Il n'existe pas d'expression de type cron.
- **Heure d'été et d'hiver** : une heure que le passage à l'heure d'été saute (par exemple
  2 h 30 en France) part dès qu'elle existe de nouveau ; une heure que le retour à l'heure
  d'hiver répète part la première fois.
- **Pas de rattrapage** : une occurrence manquée parce que le service était arrêté part
  encore si le service redémarre dans l'heure ; au-delà, elle est notée « Non rattrapée »
  et la tâche attend son heure suivante.
- **Compte désactivé** : à l'heure prévue, la tâche se met en pause d'elle-même au lieu
  d'être refusée chaque jour. Une fois votre compte rétabli, cliquez sur « Reprendre ».
- **Vos droits au moment où elle part** : la tâche ne garde pas les droits que vous aviez en la
  créant. Si une permission vous est retirée, l'assistant ne l'a plus pour vos tâches.
- **Caractères invisibles** : la plateforme retire les caractères invisibles de
  l'intitulé et de la demande, pour que l'assistant lise exactement ce que vous voyez.
- **Messages d'erreur du formulaire** : « Choisissez au moins un jour de la semaine. »,
  « L’heure s’écrit HH:MM, de 00:00 à 23:59. », « Fuseau horaire inconnu. »,
  « L’intitulé compte de 1 à 120 caractères. », « La demande compte de 1 à 4 000
  caractères. »
- **Vos données** : une tâche et sa demande sont gardées tant que vous les gardez. Elles
  partent avec la tâche ou avec votre compte, et figurent dans l'export de vos données
  (« Mon compte », section « Mes données »).

## Exemples

- Intitulé « Point du lundi », demande « Fais le point sur les interventions de la semaine
  et signale les retards. », chaque lundi à 8 h 00. C'est l'exemple du formulaire ; les
  interventions sont celles de l'entreprise de démonstration (données fictives). Dans
  votre entreprise, l'assistant n'utilise que les connecteurs et les outils auxquels vos
  droits donnent accès.

## Voir aussi

- [Conversations](conversations.md) : la conversation ouverte par chaque occurrence.
- [Validations](validations.md) : valider ou refuser ce qu'une occurrence demande.
- [Déclencheurs](declencheurs.md) : une demande lancée par un autre système, et non à heure
  fixe.
- [Missions](missions.md) : un travail plus long, mené en plusieurs étapes.
- [Mon compte](mon-compte.md) : les e-mails que vous recevez.

## Références

- ADR-080 (tâches planifiées, l'API), ADR-081 (écran des tâches planifiées), ADR-082
  (l'auteur prévenu quand la demande attend sa validation), ADR-094 (e-mails reçus),
  ADR-109 (conversation ouverte avec le premier tour).
