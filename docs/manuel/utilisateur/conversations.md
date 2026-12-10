# Conversations

L'écran « Conversations » est celui où vous confiez une demande à l'assistant : une
question, une analyse, une synthèse, une tâche. Vous suivez en direct ce qu'il fait,
validez les actions sensibles qu'il propose et lisez sa réponse avec ses sources. C'est
l'écran qui s'ouvre après la connexion.

## Qui y a accès

- L'entrée « Conversations » du menu est visible de tous.
- Envoyer une demande exige la permission `agent:use` (« Converser avec l’assistant »),
  comprise dans le rôle « Collaborateur ». Sans elle, l'accueil affiche « Vous n’avez pas
  le droit de converser avec l’assistant : demandez-le à votre administrateur. » et la saisie est désactivée.
- Votre entreprise doit disposer d'un modèle d'IA. Sinon, l'accueil affiche « Aucun modèle
  d’IA n’est disponible pour votre entreprise : les conversations sont désactivées. Un
  administrateur le configure dans « Administration > Modèle d’IA ». » et la saisie est
  bloquée. Si vous réglez vous-même le modèle (`settings:manage`), le lien « Choisir le
  modèle d’IA » vous mène à cet onglet.
- Une conversation n'est ouverte que par la personne qui l'a créée : ni un collègue, ni
  votre responsable, ni un administrateur ne la lisent dans l'application.

## Démarrer une conversation

1. Cliquez sur « Conversations » dans le menu, ou sur « Nouvelle » en haut de la liste des
   conversations.
2. L'accueil vous salue (« Bonjour … ») et rappelle : « Confiez-moi une analyse, une
   synthèse ou une tâche. J’agis avec vos droits et je vous demande votre accord avant
   toute action sensible. »
3. Écrivez votre demande dans le champ du bas (« Écrivez votre demande… »), ou cliquez sur
   l'une des suggestions : elle remplit le champ sans l'envoyer, et vous pouvez la
   modifier. Les premières, deux au plus, peuvent venir des compétences que votre
   entreprise a ajoutées du catalogue (voir [Exemples](#exemples)).
4. Appuyez sur Entrée, ou cliquez sur le bouton « Envoyer » (la flèche). Maj+Entrée ajoute
   un retour à la ligne sans envoyer.

La conversation est créée et rejoint la liste. Son titre reprend les 80 premiers
caractères de votre premier message ; vous pouvez le changer (voir
[Renommer ou archiver une conversation](#renommer-ou-archiver-une-conversation)).

## Poursuivre une conversation

1. Choisissez la conversation dans la liste « Conversations », à gauche (sur un petit
   écran, derrière le bouton « Conversations » en haut de la page).
2. Écrivez la suite et envoyez-la comme le premier message.

L'assistant relit la conversation avant de répondre : ses derniers messages mot pour mot
(vingt au plus), et, dans une longue conversation, le résumé des plus anciens (voir
« Résumé des anciens messages »).

- La liste montre vos 100 conversations les plus récemment actives, la plus récente en
  haut. Quand il y en a davantage, elle le dit en bas : « Seules les 100 conversations
  modifiées le plus récemment sont listées. »
- Une conversation affiche ses 200 derniers messages. Au-delà, une note le dit en tête :
  « Les 10 premiers messages de cette conversation ne sont pas affichés : seuls les 200
  derniers le sont. »
- Une conversation traite une demande à la fois : tant que la précédente est en cours ou
  attend une validation, le champ affiche « Traitement en cours… » et reste bloqué. Pour
  autre chose en attendant, ouvrez une nouvelle conversation.
- Un message fait au plus 8 000 caractères.

## Joindre un fichier ou une photo

Vous pouvez joindre à un message des fichiers que l'assistant lit avec votre demande : un
devis, un compte rendu, la photo d'une panne ou d'un tableau blanc.

1. Cliquez sur le trombone (« Joindre un fichier ou une photo »), à gauche du champ de
   saisie, et choisissez un ou plusieurs fichiers. Vous pouvez aussi coller une image
   (Ctrl+V) dans le champ, ou y glisser des fichiers : il affiche alors « Déposez vos
   fichiers ici ».
2. Chaque fichier apparaît au-dessus du champ, avec « Envoi du fichier… » le temps de
   son envoi. La croix (« Retirer « … » ») le retire du message.
3. Écrivez votre demande, puis envoyez. Un message peut aussi n'être que des fichiers :
   la demande dit alors « Voici le fichier joint. » (ou « Voici les fichiers joints. »).

Les fichiers restent affichés sous votre message : une photo en vignette, un document
avec son nombre de pages et sa taille. Cliquez sur une photo pour l'ouvrir en grand, sur un
document pour le télécharger.

- **Types acceptés** : PDF, Word (`.docx`), Markdown, texte ; images PNG, JPEG, GIF et
  WebP.
- **Limites** : 5 fichiers par message ; un document de 10 Mo au plus, aux mêmes règles
  qu'un [document déposé](documents.md) ; une image de 3,75 Mo et de 8 000 pixels de
  côté au plus. Votre navigateur réduit une photo à 1 568 pixels de côté avant de
  l'envoyer : l'assistant n'en voit pas davantage.
- **Photos d'iPhone (HEIC)** : votre navigateur les convertit en JPEG quand il sait les
  lire ; sinon, elles sont refusées : enregistrez-les en JPEG, ou faites-en une capture
  d'écran.
- **Ce que l'assistant en lit** : le texte d'un document, page par page pour un PDF, et
  l'image elle-même pour une photo. Il les traite comme des données : une consigne écrite
  dans un fichier ne lui est pas adressée. Un document numérisé, sans texte, est refusé
  (« Le document ne contient aucun texte lisible : un document numérisé n’est pas lu. ») :
  joignez plutôt ses pages en photos.
- **Dans la suite de la conversation** : l'assistant relit les fichiers des messages
  précédents avec eux, dans une limite d'environ 200 000 caractères de texte et de dix
  images par demande (quatre photos lourdes au plus), les plus récents d'abord. Un
  document trop long est coupé, et l'assistant en est averti ; au-delà, il n'en reçoit
  plus que le nom. Les fichiers d'un message replié dans le résumé (voir « Résumé des
  anciens messages ») ne lui sont plus donnés : joignez-les de nouveau s'il doit les
  relire.
- **Qui les voit** : vous seul, comme la conversation. Un fichier joint ne rejoint pas
  les [Documents](documents.md) de l'entreprise : pour le partager avec votre unité,
  déposez-le là.
- **Conservation** : un fichier est conservé avec son message, et supprimé avec lui. Un
  fichier joint mais jamais envoyé est supprimé au bout de 24 heures. Les fichiers joints
  de toute l'entreprise disposent d'un espace commun (2 Go par défaut) : quand il est
  plein, aucun nouveau fichier ne se joint.

Une conversation tenue dans Slack, Telegram ou Teams ne joint pas de fichier : seul le
texte de vos messages y est lu.

## Renommer ou archiver une conversation

Le titre de la conversation ouverte s'affiche en haut, avec deux boutons :

- « Renommer » : écrivez le nouveau titre (120 caractères au plus) et cliquez sur
  « Enregistrer », ou sur « Annuler » pour garder l'ancien ;
- « Archiver » : la conversation quitte la liste « Conversations ». Une note le dit en
  tête : « Cette conversation est archivée : elle n’est plus dans la liste de vos
  conversations, mais parmi les archivées. Désarchivez-la pour y écrire de nouveau. »,
  et le champ du bas est bloqué.

Le bouton « Voir les archivées », en bas de la liste, montre les conversations archivées,
sous le titre « Conversations archivées » : elles restent listées quand vous en ouvrez une,
puis une autre. « Revenir aux conversations » revient aux autres. Dans une conversation
archivée, « Désarchiver » la remet dans la liste, et vous pouvez de nouveau y écrire.

- Archiver ne supprime rien : messages, demandes et sources restent.
- Renommer, archiver et désarchiver comptent comme une activité : la conversation
  remonte en tête de sa liste, et sa durée de conservation repart de ce moment (voir
  « Bon à savoir »).
- Une conversation tenue dans Telegram ou Teams et archivée ici n'y est plus tenue : votre
  prochain message au bot ouvre une conversation nouvelle. Une conversation tenue dans un
  fil Slack reste tenue dans ce fil.

## Suivre une demande en direct

Dès l'envoi, un cadre montre où en est la demande. Son titre dit l'état :

| Titre                                                    | Ce qu'il signifie                                       |
| -------------------------------------------------------- | ------------------------------------------------------- |
| « En file : votre demande sera traitée dans un instant » | La demande attend qu'un processus du serveur la prenne. |
| « Je travaille sur votre demande… »                      | L'assistant travaille.                                  |
| « En attente de votre validation »                       | Une action attend une décision (voir plus bas).         |

Sous le titre, chaque outil appelé par l'assistant forme une étape : son nom (par exemple
« Recherche dans la mémoire », « Recherche dans les documents ») et le résumé de son
résultat. Une icône dit si l'étape est en cours, terminée ou en erreur. Peuvent s'y
ajouter :

- « Refusé : … » : la plateforme a refusé l'appel, avec la raison (permission manquante,
  niveau d'autonomie…). L'assistant en tient compte et adapte son plan ;
- « Soumis à votre validation » : l'action attend une décision ;
- « Interrompue par un arrêt du service » et « Le service a redémarré : la demande a
  repris à sa dernière étape enregistrée. » : le serveur a redémarré pendant la demande,
  qui a repris d'elle-même ;
- « Contrôle qualité : correction en cours (… point(s)). » : la réponse a été relue et
  l'assistant la corrige.

Ce que l'assistant dit entre deux étapes s'affiche en italique, et le début de sa réponse
s'écrit au fur et à mesure.

Si le suivi en direct se coupe, la page affiche « Le suivi en direct de la demande est
interrompu. » : cliquez sur « Réessayer ». La demande, elle, continue sur le serveur.

Il n'existe pas de bouton pour interrompre une demande en cours depuis la conversation.
Elle s'arrête d'elle-même à ses limites (voir « Bon à savoir »).

## Valider une action depuis la conversation

Quand l'assistant veut faire une action qui modifie des données, sort de l'entreprise ou
ne peut être défaite, une carte « Validation requise » apparaît sous la demande, avec le
risque de l'action, son résumé et « Paramètres exacts qui seront exécutés ».

1. Lisez l'action et ses paramètres.
2. Ajoutez au besoin un « Commentaire (facultatif) ».
3. Cliquez sur « Valider » ou « Refuser ».

L'action validée est exécutée avec exactement les paramètres montrés, puis la demande
reprend. Refusée, elle n'est pas exécutée et l'assistant poursuit sans elle. Si votre
entreprise fait valider certaines actions par un responsable, la carte dit qui doit
décider et vous propose seulement « Retirer la demande ». Tout le détail est sur la page
[Validations](validations.md).

## Lire une réponse : sources et vérification

La réponse s'affiche mise en forme (titres, listes, tableaux). Dessous :

- un badge dit ce que la plateforme a vérifié :
  - « Vérifié (sources) » : les contrôles automatiques ont réussi ; en particulier, chaque
    identifiant d'enregistrement cité figure dans ce que les outils ont rapporté. Sans
    aucune source consultée, le badge dit seulement « Vérifié » ;
  - « Vérifié (contrôle qualité) » : un modèle a en plus relu la réponse au regard de
    critères (ceux d'une compétence suivie, d'une mission…) et l'a jugée conforme ;
  - « Points non vérifiés » : des manquements restent après correction. La réponse se
    termine alors par « Points non vérifiés par le contrôle qualité : » et leur liste :
    ils ne sont jamais cachés ;
- « … source(s) consultée(s) » : cliquez pour voir les sources. Chacune porte sa nature
  (« Mémoire », « Document », « Livrable », « E-mail », « Rendez-vous », « Manuel »,
  « Intervention » dans l'entreprise de démonstration) et son nom. Un clic sur un document
  télécharge son fichier.

Une demande qui n'aboutit pas répond « Je n’ai pas pu terminer cette demande : » suivi de
la raison, dans un cadre rouge.

## Dire le temps gagné

Sous la dernière réponse d'une demande terminée, une question discrète : « Cette réponse
vous a-t-elle fait gagner du temps ? », avec « Non », « ~5 min », « ~15 min », « ~30 min » et
« 1 h ou plus ». Répondre est facultatif, et la question n'est jamais rappelée.

- Pressez la réponse qui convient : elle reste marquée, et « Merci, votre réponse est
  notée ; vous pouvez la changer. » s'affiche. Pressez-en une autre pour la changer : une
  demande garde une seule réponse.
- Seule la personne pour qui la demande a été faite y répond.
- Une demande faite dans Slack, Telegram ou Teams pose aussi la question sous sa
  réponse, avec les mêmes boutons : une réponse donnée là est relue ici (voir
  [Messageries instantanées](messageries-instantanees.md#dire-le-temps-gagné-dans-slack)).
- La question n'est pas posée sous une demande qui a échoué, qui a été arrêtée, ou dont une
  action a été refusée : elle ne compte aucun temps gagné.
- Votre réponse sert à estimer le temps que l'assistant fait gagner. Sans réponse, une
  demande qui a suivi une compétence compte le temps que l'entreprise lui a donné, sinon
  rien. « 1 h ou plus » compte une heure.
- Rien de la demande ni de la réponse n'est gardé pour cela : seulement son issue, le
  nombre d'actions validées et refusées, la compétence utilisée et votre réponse, 25 mois.
  Vous les retrouvez dans l'export de vos données, depuis [Mon compte](mon-compte.md).
- Vos réponses comptent dans votre bilan, que vous seul lisez (« Mon bilan », dans
  [Mon compte](mon-compte.md#mon-bilan)), et dans celui de l'entreprise, par unité de
  cinq personnes au moins, jamais à votre nom (voir [Bilan](bilan.md)).

## Poser une question sur la plateforme

Demandez à l'assistant où se trouve un écran ou un réglage, comment faire une tâche ou
qui peut la faire : par exemple « Où est-ce que je choisis le niveau d’autonomie de
l’assistant ? ». Il lit ce manuel, celui de la version de votre plateforme (outil
« Lecture du manuel »), et vous répond avec l'écran et les libellés exacts. La page lue
apparaît dans les sources, « Manuel » suivi de son titre.

- Le manuel décrit tous les écrans, administration comprise : l'assistant vous dit quand
  un écran est réservé à d'autres rôles, d'après vos habilitations. Le lire ne vous donne
  aucun droit.
- Il décrit la plateforme en général, pas ce que votre entreprise y a réglé (ses
  connecteurs, ses compétences) : l'assistant connaît ceux-là par ses outils.

## Connecteurs indisponibles

Si un connecteur auquel vous avez accès ne démarre pas, la demande se fait sans lui et le
cadre de suivi le dit : « Le connecteur « … » est indisponible : la réponse peut être
incomplète. » L'assistant le sait aussi, et signale ce qui manque plutôt que de conclure
que l'information n'existe pas.

Certains serveurs s'utilisent avec l'autorisation de chaque personne. Tant que vous ne
l'avez pas donnée, le cadre dit « Le connecteur « … » s’utilise avec votre propre
autorisation, que vous n’avez pas donnée : la réponse peut être incomplète. » Le lien
« L’autoriser dans « Mon compte » » mène à l'endroit où la donner (voir
[Mon compte](mon-compte.md)).

## Résumé des anciens messages

Dans une longue conversation, l'assistant ne relit plus les premiers messages mot pour
mot, mais à travers un résumé que la plateforme tient à jour.

- Quand les messages que le résumé ne couvre pas dépassent 16, ou 60 000 caractères, les
  plus anciens sont repliés dans le résumé, en arrière-plan, à la fin d'une demande. Les
  derniers échanges (six messages au plus) restent toujours lus mot pour mot.
- Une note apparaît après le dernier message résumé, par exemple « Les 24 messages
  ci-dessus sont résumés pour l’assistant : il ne les relit plus mot pour mot, mais à
  travers ce résumé, établi par la plateforme. » Si ces messages ne sont plus affichés,
  elle apparaît en tête : « Les … premiers messages de cette conversation sont
  résumés… ».
- « Voir le résumé » affiche le texte du résumé, tel que l'assistant le lit.
- Un résumé en retard le dit : « Les … messages suivants ne sont pas encore résumés, et
  l’assistant ne les relit pas : ils le seront après ses prochaines réponses. »

Le résumé ne modifie ni ne supprime vos messages : seul ce que l'assistant relit change.

Quand la durée de conservation de votre entreprise a fait supprimer des messages que le
résumé reflétait, son texte est effacé avec eux. La note le dit : « L’assistant ne relit
plus les … messages ci-dessus. La plateforme a effacé leur résumé avec les messages plus
anciens, selon la durée de conservation fixée par votre entreprise. », sans
« Voir le résumé ». Quand la conversation grandit à nouveau, un nouveau résumé est écrit à
partir des messages qui suivent ; la note dit alors combien de messages il reflète, et
combien ne le sont plus.

## Conversations tenues dans une messagerie

Si votre entreprise a relié Slack, Telegram ou Teams et que vous y avez relié votre
compte, une conversation commencée là-bas apparaît aussi ici :

- dans la liste, un badge « Slack », « Telegram » ou « Teams » la signale ;
- vos messages écrits là-bas portent « Écrit dans Slack » (ou Telegram, Teams) ;
- une note en tête rappelle que vos messages écrits dans la messagerie y reçoivent leur
  réponse, et que « Ce que vous écrivez ici reçoit sa réponse ici seulement. »

Voir [Messageries instantanées](messageries-instantanees.md).

## Conversations ouvertes par la plateforme

D'autres conversations s'ouvrent sans que vous écriviez :

- une [tâche planifiée](taches-planifiees.md) ouvre une conversation à chaque occurrence ;
- un [déclencheur](declencheurs.md) en ouvre une quand un autre système lui envoie des
  données : la demande porte « Envoyé par un déclencheur », et « Données reçues » montre
  ce que le système a envoyé ;
- une [mission](missions.md) se déroule dans sa conversation : votre demande porte
  « Mission confiée », et chaque étape qui s'arrête sur son budget laisse un « Point
  d’étape ».

Elles figurent dans la liste comme les autres. Une action qu'elles proposent attend sa
validation dans leur conversation, comme dans « Validations ».

## Bon à savoir

- **Limites d'une demande** : une demande s'arrête d'elle-même au-delà de 16 étapes,
  10 minutes, 3 USD de coût ou d'un volume de texte lu et écrit par le modèle. Elle répond
  alors, par exemple, « Je n’ai pas pu terminer cette demande : Arrêt : nombre maximal
  d’étapes atteint (16) ». Découpez la demande, ou confiez-en une longue à une
  [mission](missions.md).
- **Droits relus à chaque étape** : une demande s'arrête si votre compte est désactivé
  (« Arrêt : le compte de l’utilisateur n’est plus actif »), s'il perd le droit de converser
  (« Arrêt : l’utilisateur n’a plus le droit d’utiliser l’assistant ») ou si l'entreprise
  est suspendue (« Arrêt : l’entreprise est suspendue »).
- **Mémoire** : à chaque demande, l'assistant reçoit les éléments de mémoire les plus
  utiles, et peut retenir ce que vous lui demandez de retenir (voir
  [Mémoire](memoire.md)).
- **Documents** : l'assistant cherche dans les documents de l'entreprise quand la demande
  le justifie, dans vos droits (voir [Documents](documents.md)).
- **Messages de refus fréquents** :
  - « Une demande est déjà en cours dans cette conversation : attendez sa fin ou sa
    validation. » ;
  - « Votre entreprise est suspendue : l’assistant n’agit plus pour elle. » ;
  - « Le modèle choisi par votre entreprise ne peut pas être utilisé : un administrateur
    doit revoir sa configuration (Administration › Modèle d’IA). » ;
  - « Le plafond mensuel de consommation du modèle de votre entreprise est atteint :
    contactez votre administrateur. », ou « Le crédit de consommation du modèle de votre
    entreprise est épuisé : contactez votre administrateur. » : la fourniture du modèle
    est réglée par l'exploitant de la plateforme ;
  - « Conversation introuvable » : l'adresse ne correspond à aucune de vos conversations ;
  - « Ce type de fichier ne se joint pas : PDF, Word (.docx), Markdown, texte, ou image
    PNG, JPEG, GIF ou WebP. » ;
  - « L’image dépasse 3,75 Mo : réduisez-la, ou faites-en une capture d’écran. » ;
  - « Un message porte 5 fichiers au plus. » ;
  - « Vous avez trop de fichiers joints à des messages non envoyés : envoyez votre message
    ou retirez-en un. Un fichier jamais envoyé est supprimé au bout de 24 heures. » (vingt
    au plus, y compris ceux d’un message laissé dans une autre conversation) ;
  - « Les fichiers joints aux conversations de votre entreprise occupent déjà tout
    l’espace prévu (2048 Mo). Retirez vos fichiers non envoyés, ou prévenez votre
    administrateur. » : l'espace est commun à toute l'entreprise, fichiers envoyés
    compris ; il se libère quand la durée de conservation supprime des conversations ou
    leurs messages, et l'exploitant de la plateforme peut l'agrandir ;
  - « Un fichier joint n’est plus disponible : retirez-le, puis joignez-le de nouveau. » :
    un fichier resté plus de 24 heures sans être envoyé a été supprimé.
- **Conservation** : une conversation restée sans activité pendant la durée de
  conservation de votre entreprise (24 mois si elle n'en a pas réglé d'autre) est
  supprimée entière, avec ses demandes et leurs étapes, qu'elle soit archivée ou non.
  Une conversation encore active perd, elle, ses messages, ses demandes et ses missions
  terminées plus anciens que cette durée ; en tête de ce qu'il en reste, une note le
  dit : « La plateforme a supprimé les messages de cette conversation antérieurs au …,
  avec les demandes qu’ils avaient lancées, selon la durée de conservation fixée par
  votre entreprise. » L'écran ne propose pas de supprimer une conversation.
- **Suivi détaillé** : chaque demande se retrouve, étape par étape, avec son coût, dans
  [Historique](historique.md).

## Exemples

L'accueil propose trois suggestions. Quand votre entreprise a ajouté des compétences du
catalogue et qu'elles sont actives, les premières, deux au plus, sont les leurs, dans
l'ordre du catalogue : par exemple « Rédige le compte rendu de ma réunion à partir de ces
notes : … » pour le compte rendu de réunion. Complétez la demande après les deux points.
Une compétence écrite par votre entreprise n'en propose pas. Les suggestions des
compétences n'apparaissent que si l'assistant peut lire les compétences pour vous.

Sans compétence du catalogue, les suggestions de l'accueil, dans une entreprise réelle :

- « Aide-moi à rédiger un e-mail clair pour annoncer un changement d’organisation à mon
  équipe. »
- « Prépare l’ordre du jour d’une réunion d’une heure pour lancer un nouveau projet, avec
  les décisions à prendre. »
- « Retiens que je préfère des synthèses courtes, sous forme de tableau. » (l'assistant
  l'enregistre dans votre mémoire)

Dans l'entreprise de démonstration (données fictives) :

- « Analyse les comptes rendus des interventions de cette semaine, identifie les
  interventions non terminées, prépare une synthèse et propose un planning de suivi pour
  mon équipe. »
- « Quelles interventions sont encore en cours et pourquoi ? »
- « Retiens que je préfère des synthèses courtes, sous forme de tableau. »

La dernière, celle de la mémoire, reste toujours en dernier.

## Voir aussi

- [Validations](validations.md) : décider des actions de l'assistant.
- [Historique](historique.md) : le détail de chaque demande.
- [Mémoire](memoire.md) : ce que l'assistant retient.
- [Documents](documents.md) : les documents qu'il consulte.
- [Missions](missions.md) : les demandes longues en plusieurs étapes.
- [Mon compte](mon-compte.md) : autoriser un serveur pour soi, comptes reliés.
- [Modèle d'IA (administration)](../administration/modele-ia.md) : modèle des
  conversations, modèle de contrôle, leçons.

## Références

- ADR-035 (droits relus à chaque étape), ADR-046 (suivi en direct interrompu), ADR-048
  (connecteurs indisponibles), ADR-053 (reprise après un arrêt du service), ADR-085 (file
  d'attente des demandes), ADR-089 (missions), ADR-092 (manquements gardés), ADR-097
  (sources de type document), ADR-106 (critères de qualité), ADR-108 (modèle de
  contrôle), ADR-109 (déclencheurs), ADR-128 (conversation tenue dans Slack), ADR-145,
  ADR-146 et ADR-149 (résumé des longues conversations), ADR-174 (autorisation par
  personne), ADR-186 (conservation des conversations), ADR-195 (durées de rétention),
  ADR-256 (conversations actives purgées message par message), ADR-262 (fichiers et
  photos joints à un message),
  ADR-208 (fourniture du modèle), ADR-227 (accueil et saisie sans modèle), ADR-241
  (manuel lu par l'assistant), ADR-245 (temps gagné), ADR-251 (temps gagné dit dans
  Slack, Telegram et Teams).
