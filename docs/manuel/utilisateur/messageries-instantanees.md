# Messageries instantanées

Si votre entreprise a relié l'assistant à Slack, à Telegram ou à Microsoft Teams, vous
pouvez lui écrire depuis cette messagerie, comme dans l'application : il répond avec vos
droits, et la conversation se retrouve aussi dans l'application. Certaines actions se
valident directement depuis la messagerie, par des boutons ; un responsable y est prévenu
des demandes qui l'attendent. Cette page explique comment relier votre compte, converser
et valider, service par service.

## Qui y a accès

- Votre entreprise doit d'abord déclarer son application Slack, son bot Telegram ou son
  bot Teams (au plus un de chaque). C'est le travail d'un administrateur des connecteurs
  (voir [Passerelles de conversation](../administration/passerelles.md)).
- Relier votre compte et parler à l'assistant demandent la permission `agent:use`
  (« Converser avec l’assistant »). Sans elle, ou quand la passerelle est désactivée, « Mon
  compte » dit « La passerelle est indisponible pour l’instant. » ; un compte déjà relié y
  lit « La passerelle est désactivée, ou vous n’utilisez plus l’assistant. Vous pouvez retirer
  la liaison. »
- Chaque personne relie son propre compte, depuis sa propre session. Personne ne peut
  relier le compte d'un autre.
- Être prévenu comme responsable demande la permission `approval:decide` sur la personne
  pour qui l'assistant agit, comme dans l'écran « Validations ».

## Ce qui vaut pour les trois messageries

- **Mêmes droits que dans l'application.** L'assistant travaille en votre nom, avec vos
  droits tels qu'ils sont et le niveau d'autonomie de votre entreprise. Votre entreprise
  peut, par ses politiques d'accès, traiter autrement les demandes venues d'une
  messagerie.
- **Une réponse par demande.** L'assistant répond une fois la demande terminée, ou mise en
  pause pour une validation, quelques secondes plus tard ; il n'écrit pas au fil de son
  travail. La réponse garde son gras, ses titres, ses listes, ses liens et son code, et
  porte un lien « ouvrir la conversation » vers l'application. Au-delà de 3 000
  caractères, elle est coupée et dit « La suite est dans l’application ».
- **La conversation est aussi dans l'application.** Elle porte dans la liste des
  conversations la marque « Slack », « Telegram » ou « Teams », et chaque message écrit
  depuis la messagerie le badge « Écrit dans Slack » (ou Telegram, ou Teams). Une note
  rappelle : « Ce que vous écrivez ici reçoit sa réponse ici seulement. » Vous pouvez y
  suivre la demande en direct et y donner une validation.
- **Avant de lancer quoi que ce soit**, la plateforme vérifie que vous pouvez agir.
  Sinon, elle le dit dans la messagerie et ne lance rien :
  - « Votre mot de passe provisoire reste à remplacer dans l’application : rien n’a été
    lancé. » ;
  - « Votre entreprise est suspendue : l’assistant n’agit plus pour elle. » ;
  - « Permission requise : agent:use » ;
  - « Une demande est déjà en cours dans cette conversation : attendez sa fin ou sa
    validation. » ;
  - « Le service redémarre : rien n’a été lancé. Réessayez dans un instant. » ;
  - un message qui dit qu'aucun modèle n'est disponible.
- **Discrétion.** Ce que vous écrivez n'est ni journalisé ni inscrit au journal d'audit.
  En revanche, la messagerie voit vos questions, les réponses et les actions qui y sont
  montrées pour validation, paramètres compris : c'est vous qui choisissez d'y parler.

## Slack

Dans Slack, vous écrivez à l'application de votre entreprise dans votre conversation
directe avec elle. Elle ne lit aucun canal ni aucun fichier.

### Relier votre compte Slack

1. Dans l'espace de travail de votre entreprise, envoyez un message direct à
   l'application.
2. Elle vous répond, dans votre conversation directe : « Pour échanger ici avec …,
   reliez votre compte Slack à votre compte : relier mon compte. Le lien est valable 15
   minutes ; ouvrez-le dans le navigateur où vous êtes connecté. L’adresse de votre profil
   Slack doit être celle de votre compte. »
3. Ouvrez le lien « relier mon compte » dans le navigateur où vous êtes connecté à la
   plateforme. Si vous ne l'êtes pas, la page affiche « Connectez-vous d’abord, puis
   rouvrez ce lien tel que vous l’avez reçu. » et le lien « Se connecter ».
4. La page « Relier votre compte Slack » montre le compte Slack, l'espace et l'application
   que le lien relierait, et jusqu'à quand il vaut.
5. Cliquez sur « Relier mon compte Slack ».

La plateforme demande alors à Slack l'adresse de ce compte Slack : elle doit être celle de
votre compte. La page confirme « Votre compte Slack est relié à votre compte. » ; dans
« Mon compte », section « Messageries reliées », la ligne Slack passe à « Relié ».

Refus fréquents :

- « L’adresse de ce compte Slack n’est pas celle de votre compte : la liaison est
  refusée. … » ;
- « Ce lien a expiré : écrivez de nouveau au bot de votre entreprise dans votre
  messagerie pour en recevoir un autre » ;
- « La passerelle Slack de votre entreprise est désactivée : rien ne peut être relié pour
  l’instant ».

### Converser dans Slack

1. Écrivez votre question dans votre conversation directe avec l'application, hors de
   tout fil. Elle ouvre une nouvelle conversation, intitulée de ses premiers mots.
2. La réponse arrive dans le fil de ce message.
3. Pour poursuivre la même conversation, répondez dans ce fil : l'assistant garde
   l'historique. Un nouveau message hors fil ouvre une autre conversation.

À chaque message, la plateforme redemande à Slack qui vous êtes. Si Slack ne donne plus
votre adresse (adresse changée, compte désactivé), la liaison est retirée, vous en êtes
prévenu dans le fil, et un nouveau lien vous est proposé. Si l'application n'a pas la
permission Slack `im:read`, rien n'est lancé et vous êtes invité à demander à votre
administrateur de l'ajouter.

### Valider dans Slack

Quand une demande attend votre validation pour une action qui se valide hors de
l'application (voir plus bas), le fil dit « Une action de cette demande attend votre
validation : validez-la ou refusez-la ci-dessous, après en avoir lu les paramètres exacts,
ou dans l’application (ouvrir la conversation). La suite viendra dans ce fil. » Chaque
action montre sa description, « Pourquoi : » suivi de la raison pour laquelle elle attend
une validation, son « Risque », ses paramètres exacts et deux boutons : « Valider » et
« Refuser ». La raison est celle de l'écran « Validations », par exemple « Action modifiant
des données » ; quand le service de décision a demandé la validation, ou que la demande, ou
une demande précédente de la même conversation, a lu un contenu externe suspect, la raison
le dit aussi (voir [Validations](validations.md)). Dans ce dernier cas, chaque action de la
suite de la conversation attend une validation : pour repartir sans, ouvrez une nouvelle
conversation, par un nouveau fil dans Slack ou `/nouvelle` dans Telegram et Teams.

1. Lisez les paramètres exacts : ce sont eux qui seront exécutés.
2. Cliquez sur « Valider » ou sur « Refuser ».

Le message est réécrit : les boutons laissent place à l'issue, par exemple « Validée par
vous dans Slack. La demande reprend : la suite viendra dans ce fil. » ou « Refusée par
vous dans Slack. … ». Une action qui n'attend plus de décision y est dite « Expirée : elle
n’a pas été validée à temps. » ou « Annulée. ». La suite de la demande arrive dans le fil.

### Dire le temps gagné dans Slack

Sous la réponse d'une demande terminée sans action refusée, un second message du fil
demande « Cette réponse vous a-t-elle fait gagner du temps ? », avec les boutons « Non »,
« ~5 min », « ~15 min », « ~30 min » et « 1 h ou plus ». Répondre est facultatif, comme
dans l'application (voir [Conversations](conversations.md#dire-le-temps-gagné)).

- Cliquez sur la réponse qui convient : le message est réécrit, la réponse marquée d'un
  « ✓ ». Cliquez sur une autre pour la changer.
- Votre réponse est la même que dans l'application : donnée ici, elle y est relue ;
  donnée dans l'application avant que la réponse arrive ici, elle est déjà marquée.
- Seule la personne pour qui la demande a été faite y répond, dans sa conversation avec
  l'application. Sinon, le fil dit pourquoi rien n'a été enregistré, par exemple « Cette
  demande n’attend pas de réponse de votre compte : rien n’a été enregistré. »
- La question n'est pas posée sous une pause, ni sous une demande échouée, arrêtée ou
  dont une action a été refusée. Si Slack refuse son message, elle n'est pas reposée.

## Telegram

Dans Telegram, vous écrivez au bot de votre entreprise dans votre conversation privée avec
lui. Les groupes sont ignorés. Telegram ne prouve aucune adresse : la liaison se fait donc
depuis votre session, en deux accords.

### Relier votre compte Telegram

1. Dans « Mon compte », section « Messageries reliées », cliquez sur « Relier mon compte
   Telegram ».
2. Cliquez sur le lien « Ouvrir le bot @… dans Telegram ». Il est valable quinze minutes
   et n'est montré qu'une fois, sur cette page.
3. Dans Telegram, démarrez le bot. Il vous dit : « Ce lien relie votre compte Telegram au
   compte de <votre nom> dans l’application. Si c’est bien votre compte, envoyez /oui.
   Sinon, ignorez ce message : rien ne sera relié. »
4. Envoyez `/oui`. Le bot répond que votre compte sera relié une fois la liaison
   confirmée dans l'application.
5. Revenez dans « Mon compte » (la ligne se met à jour seule toutes les trois secondes).
   Elle affiche : « Le compte Telegram <nom> (identifiant …) a accepté la liaison.
   Confirmez seulement si c’est le vôtre, avant … : il sera alors relié à votre compte. »
6. Si ce nom et cet identifiant sont bien les vôtres, cliquez sur « Confirmer la
   liaison ». Sinon, cliquez sur « Ce n’est pas moi » : le lien ne relie plus rien.

La ligne passe à « Relié » et dit : « Votre compte Telegram … est relié au bot @… depuis
le …. Écrivez-lui dans Telegram : l’assistant vous y répond, avec vos droits, et /nouvelle
ouvre une nouvelle conversation. »

Pendant l'attente, la ligne porte le badge « Liaison en cours » et propose « Annuler la
liaison ». Si vous avez perdu le lien (page rechargée, lien demandé depuis une autre
page), elle affiche « Vous n’avez plus le lien ? Demandez-en un nouveau. » et le bouton
« Demander un nouveau lien ».

Un compte Telegram déjà relié à une autre personne ne peut pas être repris : le bot
répond « Ce compte Telegram est déjà relié à un autre compte de l’application : seule la
personne de ce compte peut le retirer, depuis sa page « Mon compte ». »

### Converser dans Telegram

- Écrivez votre question au bot. Votre premier message ouvre une conversation, intitulée
  de ses premiers mots ; les suivants la poursuivent, avec l'historique.
- Une seule conversation à la fois : envoyez `/nouvelle` pour la fermer. Les mots qui
  suivent la commande, s'il y en a, ouvrent la suivante ; sinon le bot répond « C’est
  noté : votre prochain message ouvrira une nouvelle conversation. »
- `/aide`, `/start` ou toute autre commande font dire au bot à quel compte le vôtre est
  relié et comment lui parler.
- Une commande s'écrit avec une barre oblique au début (`/aide`, ou `/aide@NomDuBot`) ;
  tout autre texte, même `/home/x`, va à l'assistant.
- Si vous n'avez pas relié votre compte, le bot répond : « Bonjour ! Pour parler à … ici,
  reliez d’abord votre compte Telegram depuis l’application : page « Mon compte », section
  « Messageries reliées ». »

### Valider dans Telegram

Le message de pause montre chaque action à valider (description, « Pourquoi : » et la
raison de la validation, risque, paramètres exacts), avec, dessous, les boutons
« Valider » et « Refuser » (« Valider l’action 2 »… quand il y en a plusieurs).

1. Lisez les paramètres exacts.
2. Appuyez sur « Valider » ou sur « Refuser ».

Le bot répond au bouton d'un mot (« Validée », « Refusée » ou « Rien n’a été
décidé. »), réécrit le message (l'action n'y est plus « à valider » et dit « Validée. »,
« Refusée. » ou « N’attend plus de décision. »), puis dit l'issue en réponse, par exemple
« Validée par vous dans Telegram. La demande reprend : la suite viendra ici. » Un bouton
d'un ancien affichage, déjà décidé, répond « Ce bouton n’est plus valable. »

### Dire le temps gagné dans Telegram

La réponse d'une demande terminée sans action refusée finit par « Cette réponse vous
a-t-elle fait gagner du temps ? », avec dessous les boutons « Non », « ~5 min »,
« ~15 min », « ~30 min » et « 1 h ou plus ». Répondre est facultatif, comme dans
l'application (voir [Conversations](conversations.md#dire-le-temps-gagné)).

- Appuyez sur la réponse qui convient : le bot répond « Réponse enregistrée, merci. » et
  la marque d'un « ✓ ». Appuyez sur une autre pour la changer.
- Votre réponse est la même que dans l'application : donnée ici, elle y est relue ;
  donnée dans l'application avant que la réponse arrive ici, elle est déjà marquée.
- Seule la personne pour qui la demande a été faite y répond. Si votre compte Telegram
  n'est plus relié, ou l'est à un autre compte, le bot répond « Rien n’a été
  enregistré. » et dit pourquoi.
- La question n'est pas posée sous une pause, ni sous une demande échouée, arrêtée ou
  dont une action a été refusée.

## Microsoft Teams

Dans Teams, vous écrivez au bot de votre entreprise dans votre conversation personnelle
avec lui. Les conversations de groupe, les canaux et les autres annuaires sont ignorés.

### Relier votre compte Teams

1. Dans Teams, écrivez au bot de votre entreprise.
2. Il vous répond : « Pour échanger ici avec …, reliez votre compte Teams à votre compte :
   relier mon compte. Le lien est valable 15 minutes ; ouvrez-le dans le navigateur où
   vous êtes connecté. L’adresse de votre compte Microsoft doit être celle de votre
   compte. »
3. Ouvrez le lien dans le navigateur où vous êtes connecté à la plateforme.
4. La page « Relier votre compte Teams » montre le compte Teams, l'annuaire et le bot que
   le lien relierait.
5. Cliquez sur « Relier mon compte Teams ».

La plateforme demande alors à Teams qui vous êtes : votre compte Microsoft doit être de
l'annuaire de l'entreprise et avoir l'adresse (ou le nom de connexion) de votre compte.
La page confirme « Votre compte Teams est relié à votre compte. »

### Converser dans Teams

Comme dans Telegram : une conversation à la fois, `/nouvelle` pour en ouvrir une autre,
`/aide` (ou un message sans texte, une autre commande) pour savoir à quel compte le vôtre
est relié. L'assistant vous répond dans votre conversation avec le bot. Si votre compte
n'est plus relié, le bot répond « Votre compte Teams n’est plus relié à un compte de
l’application : écrivez de nouveau au bot pour recevoir un lien de liaison. »

### Valider dans Teams

La pause porte une carte : chaque action y figure avec sa description, « Pourquoi : » et
la raison de la validation, son risque, ses paramètres exacts et ses boutons « Valider »
et « Refuser » (« Valider 1 »… quand il y en a plusieurs).

1. Lisez les paramètres exacts.
2. Cliquez sur « Valider » ou sur « Refuser ».

Le bot dit l'issue dans la conversation (« Validée par vous dans Teams. La demande reprend
: la suite viendra ici. ») et réécrit la carte : l'action décidée n'a plus de boutons et
dit « Validée. », « Refusée. » ou « N’attend plus de décision. ». Un bouton qui ne vaut
plus répond « Ce bouton n’est plus valable : rien n’a été décidé. »

### Dire le temps gagné dans Teams

Sous la réponse d'une demande terminée sans action refusée, un second message demande
« Cette réponse vous a-t-elle fait gagner du temps ? », avec une carte aux boutons
« Non », « ~5 min », « ~15 min », « ~30 min » et « 1 h ou plus ». Répondre est
facultatif, comme dans l'application (voir
[Conversations](conversations.md#dire-le-temps-gagné)).

- Cliquez sur la réponse qui convient : la carte est réécrite, la réponse marquée d'un
  « ✓ ». Cliquez sur une autre pour la changer.
- Votre réponse est la même que dans l'application : donnée ici, elle y est relue ;
  donnée dans l'application avant que la réponse arrive ici, elle est déjà marquée.
- Seule la personne pour qui la demande a été faite y répond, sur la carte de cette
  demande. Sinon, le bot dit pourquoi rien n'a été enregistré, par exemple « Cette
  demande n’attend pas de réponse de votre compte : rien n’a été enregistré. » ou « Ce
  bouton n’est plus valable : rien n’a été enregistré. »
- La question n'est pas posée sous une pause, ni sous une demande échouée, arrêtée ou
  dont une action a été refusée. Si Teams refuse sa carte, elle n'est pas reposée.

## Quelles actions se valident depuis une messagerie

Une action se valide hors de l'application seulement si toutes ces conditions sont
réunies :

- elle attend votre validation à vous (la vôtre, ou celle d'un responsable que vous êtes
  ou que vous remplacez) ;
- son risque est « Lecture », « Brouillon » ou « Modification » : elle ne sort rien de
  l'entreprise et peut être défaite ;
- ses paramètres exacts tiennent entiers dans un message (2 500 caractères au plus).

Une action à « Impact externe » (un e-mail envoyé en votre nom, par exemple) ou
« Irréversible », ou aux paramètres trop longs, se valide dans l'application, qui les
montre entiers. Un message montre au plus cinq actions, et autant qu'il en peut contenir ;
il dit s'il en reste « à valider dans l’application », ou si d'autres attendent la
validation de votre responsable. Une action qui attend votre responsable n'a pas de
boutons chez vous : la réponse dit seulement « Une action de cette demande attend la
validation de votre responsable », avec le lien de la conversation.

Quand aucune action n'a de boutons, la réponse dit où la donner, par exemple « Une action
de cette demande attend votre validation, à donner dans l’application, qui en montre les
paramètres exacts ».

## Être prévenu comme responsable

Quand une demande d'un collaborateur attend votre validation, comme responsable ou comme
remplaçant d'un responsable absent, chaque messagerie où vous avez relié votre compte
vous écrit, en plus de l'e-mail :

- « <Nom> : l’assistant attend votre validation pour une action » (suivi de « , en l’absence
  de <responsable> » si vous remplacez quelqu'un) ;
- les actions qui se valident hors de l'application, avec la raison de leur validation,
  leurs paramètres exacts et leurs boutons ;
- le nombre d'actions à valider dans l'application, et le lien de l'écran
  « Validations ».

Ces messages ne dépendent pas de vos choix d'e-mails : pour ne plus les recevoir, retirez
la liaison. Chaque demande n'est annoncée qu'une fois par messagerie. Rien ne vous est
écrit si vous ne pouvez plus décider de la demande. Dans Teams, le bot vous écrit dans la
conversation où il vous a vu en dernier. La relance la veille de l'échéance reste par
e-mail.

## Retirer une liaison

1. Ouvrez « Mon compte », section « Messageries reliées ».
2. Sur la ligne de la messagerie, cliquez sur « Retirer la liaison ».
3. Confirmez. Vous pourrez relier le compte de nouveau plus tard.

L'assistant ne vous répond plus dans cette messagerie, et vous n'y êtes plus prévenu.
Les conversations déjà tenues restent dans l'application.

## Bon à savoir

- **Passerelle désactivée** : vos messages sont ignorés et aucune réponse n'est écrite.
  Une fois la passerelle réactivée, les demandes encore en attente, faites depuis moins de
  24 heures, sont annoncées aux responsables.
- **Réponse retardée** : si la messagerie est injoignable, la plateforme réessaie
  quelques fois (après 30 secondes, 2 minutes, puis 8 minutes) avant d'abandonner. Une
  réponse que la messagerie refuse (bot bloqué, par exemple) n'est pas réessayée.
- **Écrire dans l'application** : dans une conversation tenue dans une messagerie, un
  message écrit dans l'application reçoit sa réponse dans l'application seulement.
- **Une décision prise ailleurs** : une action déjà décidée dans l'application garde ses
  boutons dans Slack ; pressés, ils répondent « Cette demande a déjà été traitée ». Dans
  Telegram et Teams, ses boutons sont retirés à la pression suivante.
- **Compte désactivé** : vos liaisons sont retirées aussitôt.
- **Archivage** : une conversation Telegram ou Teams archivée depuis l'écran des
  conversations (« Archiver ») cesse d'être celle du bot, et votre message suivant en
  ouvre une autre.

## Questions fréquentes

**Puis-je relier deux comptes Slack ?** Non : une nouvelle liaison remplace la précédente,
pour chaque messagerie.

**L'assistant peut-il envoyer un e-mail validé depuis Slack ?** Non, tant que l'outil
d'envoi garde son risque « Impact externe » : il se valide alors dans l'application.

**Je ne reçois pas de lien dans Teams.** Écrivez au bot dans votre conversation
personnelle avec lui, pas dans un canal ni dans une conversation de groupe.

## Voir aussi

- [Mon compte](mon-compte.md) : la section « Messageries reliées ».
- [Conversations](conversations.md) : la conversation vue dans l'application.
- [Validations](validations.md) : valider dans l'application, échéances, absence.
- [Passerelles de conversation](../administration/passerelles.md) : déclarer
  l'application Slack, le bot Telegram ou le bot Teams.

## Références

- ADR-125 à ADR-132 (Slack : liaison, conversations, validations, responsable prévenu,
  conversation directe, permissions), ADR-133 à ADR-137 (Telegram), ADR-138 à ADR-142
  (Teams), ADR-147 et ADR-148 (action réglée dite telle quelle), ADR-251 (temps gagné
  dit dans Slack, Telegram et Teams), ADR-252 (raison d'une validation dite).
