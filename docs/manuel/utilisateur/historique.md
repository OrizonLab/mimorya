# Historique

L'écran « Historique » montre ce que l'assistant a fait pour vous : chaque demande, ses
étapes, les outils qu'il a appelés, les validations qu'il a demandées et ce qu'elle a
coûté. Il sert à comprendre ce que l'assistant a fait, à vérifier une action et à suivre
la dépense de vos demandes. Il s'appelait « Opérations » : ses anciennes adresses
(`/operations`, `/operations/…`), dans un e-mail déjà reçu par exemple, mènent ici.

## Qui y a accès

- L'entrée « Historique » du menu est visible de tous, sans permission particulière.
- Vous n'y voyez que les demandes faites pour vous : celles de vos conversations, y
  compris celles écrites depuis Slack, Telegram ou Teams, de vos tâches planifiées, de
  vos déclencheurs et de vos missions. Personne d'autre ne voit les vôtres ici ; une
  demande d'un autre répond « Demande introuvable ».

## Consulter la liste des demandes

1. Cliquez sur « Historique » dans le menu.
2. Chaque ligne montre, de gauche à droite : votre demande (son texte), son état, le
   nombre d'outils appelés (« … outil(s) »), son coût estimé et sa date.
3. Cliquez sur une ligne pour ouvrir son détail.

La liste montre vos 50 demandes les plus récentes ; quand il y en a de plus anciennes, elle
le dit dessous : « Seules vos 50 demandes les plus récentes sont listées ; les plus anciennes
ne le sont pas. » Les assistants spécialisés n'y figurent
pas : ils se retrouvent dans le détail de la demande qui les a lancés. Sans aucune demande,
la page affiche « Rien pour le moment ».

| État                   | Signification                                                        |
| ---------------------- | -------------------------------------------------------------------- |
| « En file »            | La demande attend qu'un processus du serveur la prenne.              |
| « En cours »           | L'assistant travaille.                                               |
| « Validation requise » | Une action attend une décision (voir [Validations](validations.md)). |
| « Terminée »           | L'assistant a répondu.                                               |
| « Échec »              | La demande n'a pas abouti ; le détail dit pourquoi.                  |
| « Annulée »            | La demande a été arrêtée (par exemple avec sa mission).              |

## Lire le détail d'une demande

Le détail s'intitule « Détail de la demande ». En haut à droite, « Ouvrir la
conversation » mène à la conversation de la demande.

Le premier cadre reprend votre demande, puis :

| Libellé                       | Contenu                                                                                    |
| ----------------------------- | ------------------------------------------------------------------------------------------ |
| « Statut »                    | L'état de la demande (tableau ci-dessus).                                                  |
| « Autonomie »                 | Le niveau d'autonomie appliqué, par exemple « Exécution après validation ».                |
| « Étapes / outils »           | Le nombre d'appels au modèle, puis le nombre d'appels d'outils.                            |
| « Coût estimé »               | Ce que la demande coûte à votre entreprise, en dollars US (voir « Comprendre le coût »).   |
| « Texte lu / écrit (unités) » | Le volume de texte lu puis écrit par le modèle, en unités de texte (fragments de mots).    |
| « Début », « Fin »            | Les dates et heures de début et de fin.                                                    |
| « Vérification »              | « Réussie », « Points non vérifiés », ou « — » sans réponse vérifiée (en cours, en échec). |

Une demande en échec affiche en plus sa raison, par exemple « Arrêt : budget de coût
atteint ».

### Outils utilisés

Le tableau « Outils utilisés » liste chaque appel d'outil, dans l'ordre :

- « Heure » : l'heure de l'appel ;
- « Outil » : le nom technique de l'outil (par exemple `memory_search`,
  `document_search`, `delegate_task`) ;
- « Résultat » : « Réussi », « Échec », « Refusé » (la plateforme a refusé l'appel),
  « Validation demandée » ou « Rejeté » (l'action soumise à validation n'a pas été
  exécutée : refusée, retirée, expirée, ou son outil modifié ou désactivé entre-temps) ;
- « Détail » : le résumé du résultat ou la raison du refus, et la durée de l'appel en
  millisecondes.

Sans aucun appel, le tableau affiche « Aucun outil utilisé. »

### Validations

Si la demande a demandé des validations, la section « Validations » liste chaque action,
son risque et son état (« En attente », « Validée », « Refusée », « Expirée »,
« Annulée »). On les décide sur la page [Validations](validations.md), pas ici.

## Suivre les assistants spécialisés

Pour une demande large, l'assistant peut confier des tâches à des assistants spécialisés
(les « sous-agents » des décisions d'architecture), chacun d'un profil : « Recherche »,
« Analyse », « Planification » ou « Contrôle qualité ». Dans la conversation, la délégation
apparaît comme une étape (par exemple « Assistant spécialisé « Recherche » : résumé
rendu »).

1. Dans le détail de la demande, la section « Assistants spécialisés » liste ceux qu'elle a
   lancés, dans l'ordre : profil, tâche confiée, état, outils et coût.
2. Cliquez sur une ligne pour ouvrir son détail, intitulé par exemple « Assistant
   spécialisé « Recherche » ». Il a le même résumé et le même tableau des outils.
3. « Demande d’origine », en haut à droite, ramène à la demande qui l'a lancé.

Ce qu'un assistant spécialisé peut faire :

- il agit avec vos droits, jamais plus que la demande qui l'a lancé ;
- il n'utilise que des outils de lecture qui ne demandent pas de validation : il ne peut
  ni modifier, ni envoyer, ni mémoriser, ni déléguer à son tour, ni vous demander de
  validation ;
- une demande lance au plus trois assistants spécialisés par étape, qui travaillent en parallèle ;
- chacun reçoit une part de ce qui reste du budget de la demande, dans une limite propre
  (8 étapes, 5 minutes, 1 USD) ;
- son résumé et ses sources reviennent à la demande, dont la réponse peut les citer.

## Comprendre le coût

- Le coût est une estimation en dollars US de ce que les appels au modèle de la demande
  coûtent à votre entreprise : aux prix connus de la plateforme quand l'entreprise utilise
  sa propre clé, ou au montant refacturé quand le modèle est fourni par l'exploitant de la
  plateforme.
- La section « Assistants spécialisés » le rappelle : « Une fois leur tâche rendue, leur coût est
  compris dans celui de la demande. » N'additionnez donc pas les lignes : vous compteriez
  deux fois.
- Le coût d'une demande comprend aussi, une fois faits, les appels qui la suivent en
  arrière-plan : la relecture qui en tire une leçon et la mise à jour du résumé de la
  conversation.
- Une demande s'arrête d'elle-même au-delà de 16 étapes, 10 minutes, 3 USD, ou de 600 000
  unités de texte lues ou 60 000 écrites (« Arrêt : volume de texte maximal atteint »). Une étape de mission a ses propres limites (voir
  [Missions](missions.md)).
- La consommation de toute l'entreprise se lit dans l'administration (voir
  [Consommation](../administration/consommation.md)).

## Bon à savoir

- « Comment ça marche ? », sous le titre de l'écran, résume ce qu'il montre ; cliquez dessus,
  ou appuyez sur Entrée, pour l'ouvrir.

- La liste ne se met pas à jour toute seule : rechargez la page pour voir une demande
  qui vient de finir. Le suivi en direct se fait dans la conversation.
- Chaque appel d'outil est aussi enregistré dans le journal d'audit de l'entreprise.
- Le coût d'une vérification d'une mémoire par le service de décision, là où l'entreprise
  l'a réglée, n'est pas compris dans le coût affiché : il est compté dans la consommation
  de l'entreprise.
- Une demande lancée par une tâche planifiée, un déclencheur ou une mission a sa
  conversation, comme les autres : « Ouvrir la conversation » y mène.

## Voir aussi

- [Conversations](conversations.md) : le suivi en direct d'une demande.
- [Validations](validations.md) : décider les actions en attente.
- [Missions](missions.md) : les demandes longues en plusieurs étapes.
- [Consommation (administration)](../administration/consommation.md) : la consommation
  de toute l'entreprise.

## Références

- ADR-035 (droits relus à chaque étape), ADR-053 (reprise après un arrêt du service),
  ADR-085 (file d'attente des demandes), ADR-098 (sous-agents), ADR-099 (sous-agents dans
  l'ancien écran « Opérations »), ADR-208 (fourniture du modèle), ADR-212 (ce que
  l'entreprise paie), ADR-213 (service de décision), ADR-229 (« Historique », assistants
  spécialisés).
