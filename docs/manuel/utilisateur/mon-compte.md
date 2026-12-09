# Mon compte

« Mon compte » rassemble ce qui ne concerne que vous : votre mot de passe et votre second
facteur, votre bilan, les comptes que vous reliez pour que l'assistant agisse en votre nom (Microsoft
365, Google Workspace, messagerie de l'entreprise, serveurs que vous autorisez, Slack,
Telegram, Teams), les e-mails que vous recevez de la plateforme et le téléchargement de
vos données. Chacun y voit son propre compte, jamais celui d'un autre.

## Qui y a accès

Toute personne connectée. On l'ouvre en cliquant, en bas du menu, sur son nom, au-dessus de
« Mon compte · » suivi de sa fonction. L'en-tête de la page rappelle votre nom et votre
adresse ; ils ne se modifient pas ici (votre administrateur gère les comptes).

Les sections ne s'affichent que si elles vous concernent :

| Section                                | Affichée quand                                                                                                                                          |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| « Changer mon mot de passe »           | Votre compte a un mot de passe.                                                                                                                         |
| « Second facteur »                     | Votre compte a un mot de passe.                                                                                                                         |
| « Comptes reliés »                     | Votre entreprise a une application Microsoft 365 ou un client Google Workspace actif et vous avez `connector:use`, ou vous y avez déjà relié un compte. |
| Messagerie de l'entreprise (à son nom) | Votre entreprise a une messagerie standard (IMAP, SMTP) active et vous avez `connector:use`, ou vous y avez déjà relié un compte.                       |
| « Serveurs que vous autorisez »        | Votre entreprise a un serveur actif que chacun autorise pour soi et vous avez `connector:use`, ou vous en avez déjà autorisé un.                        |
| « Mon bilan »                          | Toujours.                                                                                                                                               |
| « Messageries reliées »                | Votre entreprise a déclaré une application Slack, un bot Telegram ou un bot Teams.                                                                      |
| « E-mails reçus »                      | Toujours.                                                                                                                                               |
| « Mes données »                        | Toujours.                                                                                                                                               |

`connector:use` est la permission « Utiliser les connecteurs ».

Si vous vous connectez par le fournisseur d'identité de votre entreprise, la page affiche
à la place du mot de passe : « Votre compte n’a pas de mot de passe : vous vous connectez
par le fournisseur d’identité de votre entreprise. Pour vous connecter aussi par mot de
passe, demandez à votre administrateur un mot de passe provisoire. »

## Changer mon mot de passe

1. Dans « Changer mon mot de passe », saisissez votre « Mot de passe actuel ».
2. Saisissez le « Nouveau mot de passe (12 caractères minimum) », puis sa
   « Confirmation ». Si les deux diffèrent, la page affiche « Les deux saisies
   diffèrent. » et le bouton reste inactif.
3. Cliquez sur « Enregistrer ».

La page confirme « Mot de passe modifié. Vos autres sessions ont été fermées. » : vous
restez connecté ici, et tous vos autres appareils doivent se reconnecter.

Refus fréquents :

- « Mot de passe actuel incorrect » : chaque erreur compte comme une connexion manquée ;
  au-delà de dix en quinze minutes, la plateforme répond « Trop d’essais en peu de temps : patientez
  quelques minutes, puis réessayez. » ;
- « Le nouveau mot de passe doit être différent » ;
- « Votre mot de passe vient d’être modifié par ailleurs : reconnectez-vous. » : un
  administrateur l'a changé entre-temps.

Le nouveau mot de passe compte de 12 à 512 caractères.

## Second facteur

Le second facteur ne concerne que les comptes à mot de passe. Une fois activé, la
plateforme vous demande, après votre mot de passe, le code à six chiffres de votre
application d'authentification (toute application qui lit un QR code de type TOTP).

La section affiche, selon le cas :

- « Ce serveur ne peut pas conserver de second facteur : son exploitant n’a pas configuré
  sa clé maîtresse. » (voir [Installation](../../INSTALLATION.md)) ;
- le formulaire d'activation ;
- l'état du second facteur actif.

Un compte qui se connecte par le fournisseur d'identité de l'entreprise n'a pas cette
section : c'est le fournisseur qui demande son second facteur.

### Activer le second facteur

1. Dans « Second facteur », saisissez votre « Mot de passe actuel », puis cliquez sur
   « Activer le second facteur ».
2. Dans votre application d'authentification, ajoutez un compte en scannant le QR code
   affiché. Sans appareil photo, saisissez la « Clé du second facteur » à la main.
3. Saisissez le « Code à six chiffres » que l'application affiche, puis cliquez sur
   « Activer ».
4. La page affiche « Vos codes de secours » : dix codes, chacun valable pour une seule
   connexion sans l'application. Notez-les ou imprimez-les et gardez-les en lieu sûr :
   ils ne seront plus affichés.
5. Cliquez sur « J’ai noté mes codes de secours ».

Vos autres sessions sont fermées à l'activation. Si le premier code est refusé, la page
affiche « Code incorrect : vérifiez que l’heure de votre téléphone est juste et saisissez
le code affiché maintenant ».

### Lire l'état de votre second facteur

Une fois actif, la section affiche par exemple « Activé le … · 10 codes de secours
restants », suivi de « · exigé par votre entreprise » si votre entreprise l'exige de
vous. Chaque code de secours utilisé fait baisser le compte.

### Remplacer vos codes de secours

1. Sous « Nouveaux codes de secours », saisissez dans « Code de l’application ou code de
   secours » un code actuel de votre application, ou l'un de vos codes de secours.
2. Cliquez sur « Remplacer mes codes de secours ».
3. Notez les dix nouveaux codes, puis cliquez sur « J’ai noté mes nouveaux codes ».

Les codes de secours précédents ne servent plus.

### Désactiver le second facteur

1. Sous « Désactiver le second facteur », saisissez un code de l'application ou un code de
   secours.
2. Cliquez sur « Désactiver ».

Votre mot de passe suffit de nouveau pour vous connecter. Si votre entreprise exige un
second facteur, cette partie est remplacée par : « Votre entreprise exige un second
facteur : il ne peut pas être désactivé. Pour changer d’application, demandez à un
administrateur de le réinitialiser. »

### Refus d'un code

- « Code incorrect ou déjà utilisé » : un code de l'application ne sert qu'une fois ; un
  code de secours aussi.
- « Trop d’essais en peu de temps : patientez quelques minutes, puis réessayez. » : au-delà de cinq codes refusés en
  quinze minutes.
- « Trop de codes refusés à la suite : saisissez un code de secours, ou demandez à votre
  administrateur de réinitialiser votre second facteur » : après cent codes refusés de
  suite, seul un code de secours passe.
- « Les codes de votre application ne peuvent pas être vérifiés sur ce serveur (clé
  maîtresse absente ou changée) : saisissez un code de secours ».

Si votre entreprise exige un second facteur et que vous n'en avez pas, la plateforme vous
le fait activer à votre prochaine connexion (voir [Prise en main](prise-en-main.md)).

## Mon bilan

« Mon bilan » montre ce que l'assistant vous apporte : vos demandes traitées, le temps
qu'elles vous ont fait gagner, estimé, et ce que l'IA a coûté pour elles. Il reprend
l'écran « Bilan » de la direction (voir [Bilan](bilan.md)), pour vous seul : « Ce bilan
n’est visible que par vous. » Personne d'autre ne le lit, ni la direction ni votre
administrateur.

1. Choisissez la « Période » : « Mois en cours », « Mois précédent », « Trois derniers
   mois » ou « Douze derniers mois ». Chacune est comparée à la période aussi longue qui la
   précède.
2. Lisez les quatre chiffres : « Demandes traitées », « Heures gagnées (estimation) »,
   « Coût de l’IA » et « Coût de l’IA par heure gagnée ».
3. Dessous : « Comment le temps gagné est-il estimé ? », l'évolution et son tableau, vos
   compétences les plus utilisées, vos validations et vos avis.
4. « Télécharger en CSV » enregistre ces chiffres (`mon-bilan-…-au-….csv`).

Votre bilan est en heures : le coût horaire moyen que saisit l'entreprise n'y est pas
appliqué. Le temps gagné vient de vos réponses à « Cette réponse vous a-t-elle fait gagner
du temps ? », sous chaque réponse de l'assistant (voir [Conversations](conversations.md)) ;
sans réponse, du temps donné à la compétence utilisée. Rien n'est lu dans vos
conversations.

## Comptes reliés (Microsoft 365, Google Workspace)

Relier votre compte Microsoft 365 ou Google Workspace permet à l'assistant de lire vos
e-mails et votre agenda avec vos propres droits, et, si votre entreprise le permet,
d'envoyer des e-mails ou de créer des rendez-vous en votre nom, chaque fois après votre
validation.

### Relier un compte

1. Dans « Comptes reliés », repérez la ligne de l'application (son nom est choisi par
   votre entreprise) ; son badge dit « Non relié ».
2. Cliquez sur « Relier mon compte ».
3. Le navigateur part chez Microsoft ou Google. Connectez-vous avec le compte de **votre
   adresse** (chez Google, votre compte Workspace de l'entreprise, non un compte
   personnel) et donnez votre accord.
4. De retour sur « Mon compte », un message dit ce qui s'est passé :
   - « Votre compte est relié : l’assistant y agit avec vos propres droits, selon ce que vous
     avez accordé et ce que l’application permet, et n’y envoie rien sans validation. » ;
   - « Le compte choisi n’est pas celui de votre adresse : rien n’a été relié.
     Recommencez en vous connectant avec l’adresse de votre compte. » ;
   - « La liaison a échoué : rien n’a été relié. … » : réessayez ; si l'échec persiste,
     votre administrateur peut vérifier l'application déclarée.

Reliée, la ligne dit « Relié à <adresse> le <date>. » puis « L’assistant peut : » suivi de ce
qu'il peut faire : « lire vos e-mails », « lire votre agenda », « envoyer des e-mails en
votre nom », « écrire dans votre agenda ».

### Accorder une permission ajoutée depuis

Si votre entreprise a permis l'écriture après votre liaison, la ligne dit « Depuis votre
liaison, l’application demande aussi votre accord pour : … ». Cliquez sur « Relier de
nouveau » pour l'accorder. Rien n'est envoyé ni créé sans validation.

### Retirer une liaison

1. Cliquez sur « Retirer la liaison ».
2. Confirmez. Le message rappelle que l'assistant ne pourra plus lire ni écrire dans ce
   compte, et ce que devient votre accord :
   - chez Google, la plateforme demande à Google de révoquer l'accord ; s'il ne le fait
     pas, retirez-le aussi dans votre compte Google ;
   - chez Microsoft, l'accord reste : retirez-le aussi dans votre compte Microsoft.

Si l'application est désactivée ou si vous n'avez plus `connector:use`, la ligne dit
« L’application est désactivée, ou vous n’utilisez plus les connecteurs : l’assistant n’y lit
pas. Vous pouvez retirer la liaison. »

## Messagerie de l'entreprise (IMAP, SMTP)

Si votre entreprise utilise une messagerie standard (chez un hébergeur), sa carte porte le
nom que votre entreprise lui a donné, avec le badge « Relié » ou « Non relié ». Une fois
votre compte relié, l'assistant lit votre boîte et, si l'entreprise l'a déclaré, votre
agenda ; il peut aussi envoyer des e-mails et créer des rendez-vous en votre nom si
l'entreprise le permet, toujours après votre validation.

### Relier votre compte de messagerie

1. Saisissez votre « Identifiant de messagerie » (souvent votre adresse e-mail).
2. Saisissez votre « Mot de passe de messagerie ». Votre hébergeur peut vous demander un
   mot de passe d'application.
3. Cliquez sur « Relier mon compte ».

La plateforme se connecte d'abord au serveur IMAP, puis au serveur SMTP, puis à l'agenda
s'il y en a un, avec ces identifiants. Si tous les acceptent, la page confirme « Votre
compte est relié : l’assistant lit votre boîte avec lui et n’y envoie rien sans
validation. », et la carte affiche « Compte <identifiant>, relié le <date>. » Sinon, le
refus nomme le serveur, par exemple « Serveur IMAP : Identifiant ou mot de passe refusé
par le serveur », et rien n'est gardé.

Le texte sous le formulaire dit vers quels serveurs part votre mot de passe. Il y est
vérifié avant d'être gardé, chiffré pour vous seul, et n'est jamais réaffiché.

### Changer ou retirer votre compte de messagerie

- Après un changement de mot de passe chez votre hébergeur, saisissez le nouveau et
  cliquez sur « Relier de nouveau » : il remplace l'ancien.
- « Retirer mon compte » efface le mot de passe chiffré, après confirmation : l'assistant
  ne lit plus votre boîte ni votre agenda.

Bon à savoir :

- dix essais de liaison par heure au plus ;
- si le serveur de votre entreprise refuse plus tard votre mot de passe (changé ailleurs),
  la plateforme retire votre compte au lieu de réessayer à chaque demande : reliez-le de
  nouveau ;
- si votre administrateur change l'hôte d'un serveur, votre compte est retiré : votre mot
  de passe ne suit jamais la messagerie vers un autre serveur ;
- si la messagerie est désactivée ou si vous n'avez plus `connector:use`, la carte dit
  « La messagerie est désactivée, ou vous n’avez pas la permission d’utiliser les
  connecteurs : demandez à votre administrateur. » ; vous pouvez encore retirer votre
  compte.

## Serveurs que vous autorisez

Certains serveurs MCP (des connecteurs vers d'autres outils) demandent que chacun les
autorise avec son propre compte. L'assistant les utilise ensuite pour vous, avec votre
autorisation, jamais celle d'un autre.

### Autoriser un serveur

1. Dans « Serveurs que vous autorisez », repérez le serveur ; son badge dit « Non
   autorisé ».
2. Cliquez sur « Autoriser ».
3. Le navigateur part chez le serveur d'autorisation de ce serveur. Connectez-vous avec
   **votre propre compte** et donnez votre accord.
4. De retour sur « Mon compte », un message dit ce qui s'est passé :
   - « Serveur autorisé : l’assistant l’utilise désormais pour vous, avec votre propre
     autorisation. » ;
   - « L’autorisation a échoué : rien n’a été gardé. … » ;
   - « Le compte choisi chez le serveur d’autorisation n’est pas le vôtre : rien n’a été
     gardé. … » (seulement pour un serveur marqué « Compte vérifié »).

Autorisé, le serveur affiche le badge « Autorisé » et une ligne du type « Autorisé le … ·
jeton valable jusqu’au … · renouvelé avant son échéance · dernier renouvellement le … ».
Si le dernier renouvellement a échoué, la raison s'affiche : « Dernier renouvellement
échoué : … ». Cliquez alors sur « Autoriser de nouveau ».

Un serveur marqué « Compte vérifié » refuse tout autre compte que le vôtre. Pour les
autres, la plateforme ne vérifie pas quel compte vous choisissez : n'utilisez pas un
compte partagé avec des collègues, dont l'accord pourrait retirer le vôtre.

### Retirer votre autorisation

1. Cliquez sur « Retirer mon autorisation ».
2. Confirmez. L'assistant n'utilise plus ce serveur pour vous ; la plateforme demande au
   serveur d'autorisation de révoquer vos jetons s'il le permet. Sinon, retirez aussi
   l'accord chez lui.

## Messageries reliées (Slack, Telegram, Teams)

Cette section montre une ligne par messagerie que votre entreprise a reliée à
l'assistant, avec le badge « Relié », « Non relié » ou, pour Telegram, « Liaison en
cours ». Elle permet de relier votre compte Telegram, de confirmer qui vous êtes, et de
retirer une liaison (« Retirer la liaison »). Le détail de chaque messagerie est dans
[Messageries instantanées](messageries-instantanees.md).

## E-mails reçus

Vous choisissez ici les e-mails que vous recevez. Les trois premiers sont reçus tant que
vous n'avez rien décoché ; le rapport mensuel du bilan ne l'est que si vous le cochez, et
sa case n'apparaît qu'à qui détient `value:read` (« Consulter le bilan ») sur toute
l'entreprise.

| Case                                                                            | Ce qu'elle couvre                                                                                                                                                                                           |
| ------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| « Les demandes qui attendent ma décision »                                      | Les validations qui vous attendent comme responsable, ou à la place d'un responsable absent, avec la relance la veille de leur échéance ; les compétences que l'assistant propose, si vous les administrez. |
| « Mes tâches planifiées, missions et déclencheurs qui attendent ma validation » | Leur demande reste en pause jusqu'à votre décision, que vous trouvez dans leur conversation.                                                                                                                |
| « La fin de mes missions »                                                      | Menées à bien ou arrêtées inachevées, sauf celles que vous arrêtez vous-même.                                                                                                                               |
| « Le rapport mensuel du bilan »                                                 | Le premier jour ouvré du mois, à partir de 8 h, les quatre chiffres du « Bilan » de l'entreprise pour le mois écoulé, comparés au mois d'avant, avec un lien vers l'écran. Aucun contenu de conversation.   |

1. Cochez ou décochez les cases.
2. Cliquez sur « Enregistrer » (inactif tant que rien n'a changé).

La page confirme « Choix enregistré. ». Les e-mails d'invitation, de réinitialisation du
mot de passe et d'absence déclarée pour vous par un administrateur sont toujours envoyés.

Un e-mail décoché n'est pas envoyé plus tard : il compte comme donné. Le rapport mensuel
part une fois par mois, aux personnes qui l'ont demandé à ce moment-là : coché après son
envoi, vous recevez celui du mois suivant. Le détail est dans
[Bilan](bilan.md#rapport-mensuel). Les messages que
vous recevez dans Slack, Telegram ou Teams ne dépendent pas de ces cases : retirer la
liaison de la messagerie les arrête.

## Mes données

La section « Mes données » vous permet de télécharger, en un fichier JSON, ce que la
plateforme garde sur vous et ce que vous y avez fait : votre compte et vos connexions,
vos conversations, vos mémoires, vos tâches, déclencheurs et missions, ce que l'assistant
a fait pour vous, les validations qui vous concernent, et l'issue de chacune de vos demandes
avec votre réponse sur le temps gagné.

1. Cliquez sur « Télécharger mes données ».
2. Le navigateur enregistre le fichier, nommé d'après le produit et la date du jour (par
   exemple `<produit>-mes-donnees-2026-12-02.json`). La page confirme « Vos données sont
   téléchargées. ».

Les fichiers et photos joints à vos messages y sont nommés, avec leur type et leur taille,
mais pas leur contenu : retrouvez-les sous chaque message de la conversation.

Le fichier ne contient jamais un mot de passe ni un jeton, ni les données d'un collègue.
Chaque téléchargement est inscrit au journal d'audit de votre entreprise. Si un export est
déjà en cours, la plateforme répond « L’export de vos données est déjà en cours : attendez
qu’il se termine. » ou « D’autres exports de données sont en cours : réessayez dans un
instant. »

L'effacement de votre compte ne se demande pas ici : la page indique « Pour faire effacer
votre compte, demandez-le à votre administrateur : il le désactive, puis l’efface. » Il
faut pour cela la permission `user:erase` (voir
[Utilisateurs](../administration/utilisateurs.md)).

## Bon à savoir

- **Compte désactivé** : dès la désactivation, vos sessions sont fermées, et vos comptes
  reliés, votre compte de messagerie, vos autorisations de serveurs et vos liaisons Slack,
  Telegram et Teams sont retirés.
- **Clé maîtresse** : sans la clé maîtresse que configure l'exploitant de la plateforme,
  rien de ce qui doit être gardé chiffré (second facteur, comptes reliés, messagerie) ne
  peut l'être (voir [Installation](../../INSTALLATION.md)).
- **Ce que voit l'administration** : jamais vos mots de passe, vos codes ni vos jetons ;
  le journal d'audit de l'entreprise note qui relie ou retire un compte, sans eux.

## Voir aussi

- [Prise en main](prise-en-main.md) : se connecter, second facteur à la connexion.
- [Bilan](bilan.md) : le bilan de l'entreprise, par unité.
- [Messageries instantanées](messageries-instantanees.md) : Slack, Telegram et Teams.
- [Tâches planifiées](taches-planifiees.md), [Déclencheurs](declencheurs.md),
  [Missions](missions.md) : les e-mails qui vous préviennent.
- [Connecteurs de messagerie](../administration/connecteurs-messagerie.md) : Microsoft
  365, Google Workspace et messagerie standard, côté administration.
- [Utilisateurs](../administration/utilisateurs.md) : mot de passe provisoire, second
  facteur réinitialisé, désactivation.

## Références

- ADR-094 (e-mails reçus), ADR-116 à ADR-120 (Microsoft 365 relié), ADR-121 à ADR-124
  (Google Workspace relié), ADR-174 et ADR-175 (serveurs autorisés par chacun), ADR-187
  et ADR-188 (export de ses données), ADR-194 (accord Google révoqué), ADR-200 à ADR-203
  (second facteur), ADR-205 (messagerie standard), ADR-245 et ADR-246 (mon bilan), ADR-247
  (rapport mensuel du bilan), ADR-262 (fichiers joints nommés dans l'export).
