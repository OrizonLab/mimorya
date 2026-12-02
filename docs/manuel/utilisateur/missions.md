# Missions

Une mission est un travail plus long qu'une simple question, que l'assistant mène en
arrière-plan, étape par étape, avec vos droits au moment de chaque étape. Vous lui donnez un objectif et
des critères de réussite ; chaque étape a un budget limité et se termine par un point
d'étape dont repart la suivante ; la réponse finale est relue au regard de vos critères.
L'onglet « Missions » d'[Automatisations](automatisations.md) sert à confier une mission, à
suivre où elle en est et à l'arrêter.

## Qui y a accès

- L'onglet « Missions » n'apparaît qu'avec la permission `mission:read` (« Suivre les
  missions »). Elle sert aussi à arrêter ses missions.
- Confier une mission demande en plus `mission:create` (« Confier des missions ») et
  `agent:use` (« Converser avec l’assistant »). Sans l'une d'elles, la carte « Nouvelle
  mission » affiche « Vous n’avez pas le droit de confier des missions à l’assistant. »
- Chacun ne voit que ses propres missions. La mission d'un autre est introuvable, même
  pour un administrateur.

## Confier une mission

1. Ouvrez « Automatisations » dans le menu, puis l'onglet « Missions ».
2. Dans la carte « Nouvelle mission », remplissez « Intitulé » (une ligne, 120 caractères
   au plus, par exemple « Suivi des interventions de la semaine »).
3. Décrivez dans « Objectif » ce que l'assistant doit accomplir (4 000 caractères au
   plus).
4. Dans « Critères de réussite (un par ligne, 8 au plus) », écrivez de un à huit critères,
   un par ligne, de 300 caractères au plus chacun. Ce sont eux que la relecture vérifiera :
   écrivez-les vérifiables (« Chaque intervention non terminée est nommée »).
5. Cliquez sur « Confier la mission ».

La mission apparaît en tête de liste avec le badge « En cours ». La plateforme ouvre une
conversation à son nom et lance la première étape.

## Comment avance une mission

1. **Première étape** : l'assistant reçoit la mission telle que vous l'avez écrite
   (objectif et critères). Dans la conversation, ce message porte le badge « Mission
   confiée ».
2. **Fin d'une étape** : quand le budget de l'étape est atteint, l'assistant écrit un
   point d'étape (ce qui est fait, ce qui reste à faire, la prochaine action). Ce message
   porte le badge « Point d’étape ».
3. **Étape suivante** : la plateforme la lance aussitôt, par une note centrée dans la
   conversation (« Étape 2 de la mission (sur 6 au plus) : reprends à partir de ton
   dernier point d’étape. »). L'assistant repart de la mission, des points d'étape et des
   sources déjà trouvées.
4. **Fin de la mission** : quand l'assistant donne sa réponse finale, la mission est
   « Terminée ». La réponse s'affiche dans la carte, avec le résultat de sa relecture.

Chaque étape dispose au plus de 24 appels au modèle, de 15 minutes et de 3 USD, dans la
limite de ce qui reste à la mission.

## Suivre une mission

La carte de chaque mission montre :

- son badge d'état ;
- « Confiée le … · étape N sur M au plus · coût estimé … sur … au plus » ;
- son objectif et ses « Critères de réussite : » ;
- sa réponse finale et le résultat de la relecture, une fois terminée ;
- la raison de son arrêt, si elle s'est arrêtée sans réponse ;
- le lien « Suivre dans la conversation », qui montre chaque étape en direct.

La page se met à jour seule toutes les 10 secondes tant qu'une mission est en cours ; sa
conversation, elle, suit l'étape en cours en direct.

| Badge                        | Signification                                                                                         |
| ---------------------------- | ----------------------------------------------------------------------------------------------------- |
| « En cours »                 | Une étape travaille, ou attend son tour.                                                              |
| « En attente de validation » | L'étape en cours attend une validation : la mission reprend quand elle est donnée.                    |
| « Terminée »                 | L'assistant a donné sa réponse finale.                                                                |
| « Inachevée »                | Les limites de la mission sont atteintes, ou une étape a échoué : la raison est écrite dans la carte. |
| « Arrêtée »                  | Vous l'avez arrêtée.                                                                                  |

La relecture de la réponse finale se lit à son badge :

- « Critères vérifiés » : un relecteur a jugé que la réponse remplit les critères ;
- « Points non vérifiés » : des manquements restent ;
- « Critères non contrôlés (relecture indisponible) » : la réponse n'a pas pu être jugée
  (relecteur en échec ou sans verdict exploitable). Elle n'est alors jamais dite conforme.

## Valider ce qu'une étape demande

Quand une étape attend votre validation, la mission passe « En attente de validation ».

1. Ouvrez « Validations », ou cliquez sur « Suivre dans la conversation ».
2. Lisez l'action et ses paramètres, puis validez-la ou refusez-la (voir
   [Validations](validations.md)).

L'étape reprend ensuite, et la mission avec elle. Une demande que votre responsable doit
valider est annoncée à lui.

Si vous avez gardé l'e-mail « Mes tâches planifiées, missions et déclencheurs qui attendent
ma validation » (« Mon compte », section « E-mails reçus »), la plateforme vous écrit
« Votre mission « … » attend votre validation », une fois par pause, sans les actions ni
leurs paramètres.

## Être prévenu de la fin d'une mission

Avec l'e-mail « La fin de mes missions » coché dans « Mon compte », la plateforme vous
écrit une fois quand une mission se termine : « Votre mission « … » est terminée » ou
« Votre mission « … » s’est arrêtée inachevée ». L'e-mail dit si la réponse a été
vérifiée au regard des critères et mène à « Missions » ; il ne contient ni la réponse ni
la raison de l'arrêt. Aucun e-mail ne part pour une mission que vous avez arrêtée vous-même, ni si
l'exploitant de la plateforme n'a pas configuré l'envoi d'e-mails.

## Arrêter une mission

1. Dans la carte d'une mission « En cours » ou « En attente de validation », cliquez sur
   « Arrêter ».
2. Confirmez : « Arrêter « … » ? L’étape en cours est abandonnée. »

L'étape en cours est annulée, avec ses demandes de validation en attente, et ses
assistants spécialisés s'arrêtent avec elle. Le badge devient « Arrêtée » et la carte dit « Mission
arrêtée à la demande de son auteur. » ; la conversation le dit aussi quand une étape était
en cours. Une mission terminée,
inachevée ou déjà arrêtée ne s'arrête plus : la plateforme répond « Cette mission est déjà
terminée. »

## Bon à savoir

- **Trois missions en cours au plus** par personne. Au-delà, la carte affiche « Vous avez
  déjà 3 missions en cours : attendez la fin de l’une d’elles, ou arrêtez-la. »
- **Limites d'une mission** : six étapes et 12 USD au plus, sauf si votre entreprise a
  réglé les siennes (entre 1 et 20 étapes, entre 1 et 60 USD ; voir
  [Modèle d'IA](../administration/modele-ia.md)). Une mission garde les limites du jour
  où elle est confiée : un changement ne touche pas les missions en cours.
- **Limites atteintes** : la mission s'arrête « Inachevée » avec la raison « Les limites
  de la mission sont atteintes (étapes ou coût) : elle s’arrête inachevée. Son dernier
  point d’étape dit où elle en est. » Lisez ce point dans la conversation pour reprendre
  le travail.
- **Coût réel** : le coût affiché est une estimation. Une mission peut dépasser
  légèrement ses limites : l'appel qui franchit le budget d'une étape, son point d'étape
  et la relecture finale s'y ajoutent.
- **Vos droits à chaque étape** : retirer `mission:create` empêche d'en confier de nouvelles,
  pas de poursuivre celles en cours. Retirer `agent:use`, ou désactiver le compte, fait
  échouer l'étape en cours, donc la mission.
- **Refus à la création** : la plateforme refuse une mission si aucun modèle n'est
  disponible ou si votre entreprise est suspendue, et l'affiche sous le formulaire. Les
  critères hors bornes sont refusés avec « Indiquez de 1 à 8 critères de réussite, de 300
  caractères au plus chacun : la réponse finale est vérifiée au regard de chacun. »
- **Missions listées** : la page montre vos cent missions les plus récentes, de la plus
  récente à la plus ancienne.
- **Vos données** : vos missions figurent dans l'export de vos données (« Mon compte »,
  section « Mes données »).

## Exemples

- Intitulé « Suivi des interventions de la semaine », objectif « Relis les comptes rendus
  de la semaine, repère les interventions non terminées et propose leur suivi. », critère
  « Chaque intervention non terminée est nommée ». C'est l'exemple du formulaire ; les
  interventions sont celles de l'entreprise de démonstration (données fictives).

## Voir aussi

- [Conversations](conversations.md) : suivre les étapes d'une mission dans sa conversation.
- [Validations](validations.md) : valider ce qu'une étape demande.
- [Opérations](historique.md) : le détail de chaque exécution et son coût.
- [Tâches planifiées](taches-planifiees.md) : une demande courte, répétée à heure fixe.
- [Mon compte](mon-compte.md) : les e-mails que vous recevez.
- [Modèle d'IA](../administration/modele-ia.md) : les limites des missions réglées par
  l'entreprise.

## Références

- ADR-089 (missions longues, étapes enchaînées), ADR-090 (page « Missions »), ADR-091
  (l'auteur prévenu par e-mail), ADR-092 (verdict de relecture), ADR-093 (limites réglées
  par l'entreprise), ADR-094 (e-mails reçus), ADR-098 (sous-agents arrêtés avec l'étape), ADR-229 (onglet d'« Automatisations »).
