# Prise en main

La plateforme met à votre disposition l'assistant de votre entreprise : vous lui confiez
une analyse, une synthèse ou une tâche, il agit avec vos droits et vous demande votre
accord avant toute action sensible. Cette page explique comment vous connecter, la
première fois et ensuite, comment vous repérer dans l'application et d'où viennent vos
droits. Le nom et le logo affichés sont ceux que l'exploitant de la plateforme a choisis
pour son installation.

## Qui y a accès

- Toute personne dont l'entreprise a créé le compte : par une invitation envoyée par un
  administrateur, ou, si l'entreprise l'a choisi, à la première connexion par le lien de
  connexion de l'entreprise (voir plus bas).
- Un compte désactivé, ou le compte d'une entreprise suspendue par l'exploitant, ne se
  connecte plus.
- Une fois connecté, vous ne voyez que les entrées du menu que vos permissions ouvrent
  (voir « Se repérer dans l'application »).

## Se connecter avec son mot de passe

1. Ouvrez l'adresse de la plateforme que votre entreprise vous a donnée. La page de
   connexion affiche le nom du produit et « Votre collaborateur IA d’entreprise ».
2. Saisissez votre adresse dans « Adresse e-mail professionnelle ».
3. Saisissez votre mot de passe dans « Mot de passe ».
4. Cliquez sur « Se connecter ».

Vous arrivez sur « Conversations ». Si votre compte a un second facteur actif, la
plateforme vous demande d'abord son code (voir « Saisir le code du second facteur »). Si
votre entreprise exige un second facteur et que vous n'en avez pas, elle vous fait
l'activer avant d'ouvrir votre session (voir « Activer le second facteur exigé par
l'entreprise »).

Un refus affiche « Identifiants invalides » : mot de passe faux, adresse inconnue, compte
désactivé ou entreprise suspendue reçoivent le même message, pour ne rien révéler des
comptes qui existent.

## Se connecter par le fournisseur d'identité de l'entreprise

Votre entreprise peut vous connecter avec le compte que vous avez déjà chez elle
(Microsoft 365, Google Workspace, Okta, Keycloak, AD FS…), par OpenID Connect ou SAML 2.0.

1. Sur la page de connexion, saisissez votre adresse dans « Adresse e-mail
   professionnelle », puis quittez le champ (touche Tab, ou clic ailleurs).
2. Si votre compte appartient à une entreprise qui a déclaré un fournisseur d'identité, un
   encadré apparaît : « Votre entreprise vous connecte avec … » suivi du nom du
   fournisseur.
3. Cliquez sur « Se connecter avec … ». Votre navigateur part chez le fournisseur ; une
   fois connecté chez lui, vous revenez connecté à la plateforme.

Ce qui peut se produire :

- **Fournisseur obligatoire** : l'encadré dit « Votre entreprise impose la connexion avec
  … » et le champ du mot de passe disparaît. Seuls les administrateurs de la connexion
  (permission `settings:manage` sur toute l'entreprise) gardent leur mot de passe, pour
  qu'un fournisseur en panne ne bloque jamais l'entreprise : ils cliquent sur
  « Administrateur de la connexion : se connecter par mot de passe ». Toute autre personne
  qui tente son mot de passe reçoit « Votre entreprise impose la connexion par … :
  utilisez le bouton « Se connecter avec … ». »
- **Échec chez le fournisseur** : vous revenez sur la page de connexion avec « La
  connexion par votre fournisseur d’identité n’a pas abouti. Réessayez, ou connectez-vous
  avec votre mot de passe (compte invité : depuis le lien de votre invitation). »
- **Trop d'adresses essayées** depuis votre réseau : « Trop d’adresses essayées depuis
  votre réseau : la connexion par le fournisseur d’identité de votre entreprise sera de
  nouveau proposée dans une minute. »

La plateforme ne demande pas de second facteur à une connexion par le fournisseur
d'identité : c'est le fournisseur qui l'exige, s'il le fait.

### Le lien de connexion de l'entreprise

Votre entreprise peut vous transmettre un lien de connexion qui lui est propre (il
commence par l'adresse de la plateforme suivie de `/login/entreprise#`). Il affiche le
nom de l'entreprise et un bouton « Se connecter avec … ».

- Si l'entreprise l'a choisi, votre première connexion par ce lien crée votre compte :
  « À votre première connexion, votre compte est créé avec l’adresse professionnelle que
  le fournisseur garantit ; votre entreprise vous donne ensuite vos accès. »
- Sinon, la page dit « Votre compte doit avoir été créé par votre entreprise. »
- « Se connecter autrement » ramène à la page de connexion habituelle.

## Activer son compte depuis une invitation

Quand un administrateur crée votre compte, vous recevez un e-mail d'invitation. Le lien
est valable 7 jours et ne sert qu'une fois.

1. Ouvrez le lien tel que vous l'avez reçu. La page dit « Bienvenue, … », l'entreprise qui
   vous invite, votre adresse et la date de fin de validité du lien.
2. Choisissez votre mot de passe :
   1. saisissez-le dans « Mot de passe (12 caractères minimum) » ;
   2. saisissez-le de nouveau dans « Confirmation » ;
   3. cliquez sur « Activer mon compte ».
3. Si votre entreprise vous connecte par son fournisseur d'identité, la page propose aussi
   « Activer mon compte avec … » : vous activez alors votre compte sans choisir de mot de
   passe. Si ce fournisseur est obligatoire, c'est le seul choix offert.

Votre compte est actif et votre session s'ouvre, sauf si votre entreprise exige un second
facteur : vous l'activez d'abord.

Messages possibles :

- « Les deux saisies diffèrent. » : le mot de passe et sa confirmation ne sont pas
  identiques.
- « Ce lien d’invitation n’est plus valable : demandez-en un nouveau à votre
  administrateur » : le lien a expiré ou a déjà servi.
- « Ce lien est incomplet : ouvrez-le tel que vous l’avez reçu. » : l'adresse a été
  coupée lors du copier-coller.

## Remplacer un mot de passe provisoire

Un administrateur peut vous transmettre un mot de passe provisoire. À la connexion
suivante, l'écran « Choisissez votre mot de passe » remplace toute l'application : rien
d'autre n'est accessible tant que ce mot de passe n'est pas remplacé.

1. Saisissez le mot de passe provisoire dans « Mot de passe actuel ».
2. Saisissez votre nouveau mot de passe dans « Nouveau mot de passe (12 caractères
   minimum) », puis dans « Confirmation ».
3. Cliquez sur « Enregistrer ».

Vous arrivez sur « Conversations ». « Se déconnecter » reste proposé sur cet écran.

## Saisir le code du second facteur

Si vous avez activé un second facteur (depuis « Mon compte », ou parce que votre
entreprise l'exige), la connexion par mot de passe se fait en deux temps.

1. Après le mot de passe, la page demande « Saisissez le code à six chiffres affiché par
   votre application d’authentification. »
2. Saisissez le code dans « Code à six chiffres ».
3. Cliquez sur « Se connecter ».

Vous n'avez plus votre application ?

1. Cliquez sur « Utiliser un code de secours ».
2. Saisissez l'un de vos codes de secours dans « Code de secours ». Chacun ne sert qu'une
   fois.
3. Cliquez sur « Se connecter ».

« Utiliser mon application » revient au code à six chiffres, « Revenir à la connexion »
au mot de passe.

Messages possibles :

- « Code incorrect ou déjà utilisé » : un code de l'application ne sert qu'une fois ;
  attendez le suivant.
- « Cette connexion a expiré : saisissez de nouveau votre mot de passe » : vous avez
  cinq minutes après le mot de passe pour saisir le code.
- « Trop d’essais en peu de temps : patientez quelques minutes, puis réessayez. » : cinq codes refusés en un quart
  d'heure pour un même compte bloquent les essais suivants pendant un temps.
- « Trop de codes refusés à la suite : saisissez un code de secours, ou demandez à votre
  administrateur de réinitialiser votre second facteur » : après cent codes refusés à la
  suite, seuls les codes de secours sont acceptés.
- « Les codes de votre application ne peuvent pas être vérifiés sur ce serveur (clé
  maîtresse absente ou changée) : saisissez un code de secours » : un problème de
  configuration du serveur, qui relève de l'exploitant.

## Activer le second facteur exigé par l'entreprise

Votre entreprise peut exiger un second facteur de ses administrateurs ou de tous les
comptes qui se connectent par mot de passe. Si vous n'en avez pas, la connexion vous le
fait activer avant d'ouvrir votre session. Il vous faut une application
d'authentification sur votre téléphone (toute application qui affiche des codes à six
chiffres renouvelés toutes les 30 secondes).

1. Après le mot de passe, la page dit « Votre entreprise exige un second facteur pour se
   connecter par mot de passe. » Cliquez sur « Activer le second facteur ».
2. Dans votre application, ajoutez un compte en scannant le QR code affiché. Sans appareil
   photo, saisissez à la main la clé affichée dans « Clé du second facteur ».
3. Saisissez le code à six chiffres que l'application affiche dans « Code à six
   chiffres », puis cliquez sur « Activer ».
4. La section « Vos codes de secours » affiche dix codes. Chacun permet une connexion si
   vous n'avez plus votre application. Notez-les ou imprimez-les et gardez-les en lieu
   sûr : ils ne seront plus affichés.
5. Cliquez sur « J’ai noté mes codes, continuer ».

Votre session s'ouvre. Un code refusé à l'activation affiche « Code incorrect : vérifiez
que l’heure de votre téléphone est juste et saisissez le code affiché maintenant ». Si le
serveur ne peut pas conserver de second facteur, la page le dit (« … l’exploitant n’a pas
configuré MIMORYA_MASTER_KEY ») : prévenez votre administrateur.

Pour activer un second facteur de vous-même, renouveler vos codes de secours ou le
désactiver, voir [Mon compte](mon-compte.md).

## Mot de passe oublié

Le lien « Mot de passe oublié ? » n'apparaît sous le formulaire de connexion que si le
serveur envoie des e-mails (relais d'envoi réglé par l'exploitant de la plateforme).

1. Cliquez sur « Mot de passe oublié ? ».
2. Saisissez votre adresse dans « Adresse e-mail professionnelle », puis cliquez sur
   « Recevoir un lien ».
3. La page affiche « Demande enregistrée ». Elle dit la même chose que l'adresse
   corresponde à un compte ou non. Si un compte actif correspond, un lien vous est
   envoyé : il est valable une heure et ne sert qu'une fois. Regardez aussi dans les
   courriers indésirables.
4. Ouvrez le lien. La page « Nouveau mot de passe » rappelle votre adresse.
5. Saisissez le nouveau mot de passe dans « Mot de passe (12 caractères minimum) », puis
   dans « Confirmation ».
6. Cliquez sur « Enregistrer et me connecter ».

Toutes vos autres sessions sont fermées et celle-ci s'ouvre ; si votre second facteur est
actif, son code vous est d'abord demandé. Sur la page « Mot de passe oublié », « Retour à
la connexion » ramène à la page de connexion sans rien demander.

Messages possibles :

- « Trop de liens demandés pour cette adresse : réessayez dans une heure, ou demandez à
  votre administrateur de vous en envoyer un » : trois liens au plus par adresse et par
  heure.
- « Ce lien de réinitialisation n’est plus valable : demandez-en un nouveau depuis la page
  de connexion » : le lien a expiré, a déjà servi, ou un lien plus récent l'a remplacé.
- « Votre entreprise impose la connexion par … : ce lien ne sert plus. » : votre
  entreprise a rendu son fournisseur d'identité obligatoire depuis l'envoi du lien.

Ne reçoivent pas de lien : un compte pas encore activé (utilisez votre lien d'invitation,
ou demandez-en un nouveau), un compte sans mot de passe qui se connecte par le
fournisseur d'identité, un compte soumis à un fournisseur obligatoire. Un administrateur
peut aussi vous envoyer un lien de réinitialisation, valable 24 heures.

## Se repérer dans l'application

Après la connexion, l'application s'ouvre sur « Conversations ». Le menu, à gauche (sur un
petit écran, derrière le bouton « Ouvrir le menu »), affiche en haut le nom du produit et
celui de votre entreprise, puis ces entrées :

| Entrée              | Ce qu'on y fait                                                                                                  | Visible pour                             |
| ------------------- | ---------------------------------------------------------------------------------------------------------------- | ---------------------------------------- |
| « Conversations »   | Converser avec l'assistant                                                                                       | Tous                                     |
| « Validations »     | Valider ou refuser les actions de l'assistant ; déclarer une absence                                             | Tous                                     |
| « Automatisations » | Missions, tâches planifiées et déclencheurs, chacun dans son onglet (voir [Automatisations](automatisations.md)) | Tous ; chaque onglet selon ses droits    |
| « Historique »      | Suivre ce que l'assistant a fait pour vous, étape par étape                                                      | Tous                                     |
| « Mémoire »         | Voir, ajouter et supprimer ce que l'assistant retient                                                            | Tous                                     |
| « Documents »       | Consulter et déposer les documents de l'entreprise                                                               | `document:read`                          |
| « Bilan »           | Voir ce que l'assistant apporte à l'entreprise, par unité (voir [Bilan](bilan.md))                               | `value:read` sur toute l'entreprise      |
| « Administration »  | Régler l'entreprise                                                                                              | Une permission d'administration au moins |

- À côté de « Validations », un nombre dit combien d'actions attendent votre décision. Il
  se met à jour toutes les 20 secondes et à chaque changement d'écran. Sur un petit écran,
  il apparaît en haut (« … validation(s) »).
- En bas du menu, votre nom et « Mon compte · » suivi de votre fonction mènent à
  [Mon compte](mon-compte.md) ; « Se déconnecter » ferme votre session.
- Dans l'entreprise de démonstration, un badge « Données fictives » apparaît sous le nom
  de l'entreprise : tout ce qu'elle contient est inventé.
- « Validations », « Automatisations », « Historique », « Mémoire », « Documents » et
  « Bilan » disent
  en une phrase, sous leur titre, à quoi ils servent ; « Comment ça marche ? » l'explique
  plus en détail (cliquez dessus, ou appuyez sur Entrée, pour l'ouvrir).
- « Historique » s'appelait « Opérations », et les missions, tâches planifiées et
  déclencheurs avaient chacun leur entrée du menu : leurs anciennes adresses, dans un
  e-mail déjà reçu par exemple, mènent toujours au bon écran.

## Vos droits

Vos droits viennent des rôles que l'administration vous attribue, chacun sur un
périmètre (toute l'entreprise, une unité de l'organigramme avec ou sans ses sous-unités,
ou vos seules ressources), et des politiques d'accès de l'entreprise. La plateforme
fournit trois rôles de base, que l'entreprise complète par les siens. Leur description,
telle que l'administration l'affiche :

| Rôle                               | Description                                                                                                     |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| « Collaborateur »                  | « Accès de base : converser avec l’assistant, consulter l’organisation, la mémoire et les documents. »          |
| « Gestionnaire des connaissances » | « Alimente et valide la mémoire partagée et les documents de son périmètre. »                                   |
| « Administrateur technique »       | « Gère l’espace entreprise (comptes, rôles, connecteurs, compétences). Ne donne pas accès aux données métier. » |

- Le rôle « Administrateur technique » ne contient pas la permission de converser avec
  l'assistant (`agent:use`) : un administrateur qui n'a que ce rôle ne peut pas envoyer
  de demande. Il contient celle de créer des déclencheurs (`hook:manage`), que
  l'administration accorde aussi à part à qui en a besoin.
- Votre « Niveau d’habilitation aux données » (Public, Interne, Confidentiel ou
  Restreint ; Interne par défaut), réglé par l'administration, borne les documents et la
  mémoire que vous lisez.
- L'assistant agit avec vos droits, jamais plus. Certaines permissions, dites non
  délégables, ne lui sont jamais confiées, même si vous les détenez : valider une action
  (`approval:decide`), déposer un document (`document:write`), créer des déclencheurs
  (`hook:manage`) et les permissions d'administration, sauf la lecture de la consommation
  (`usage:read`).
- Ce qu'un administrateur change (un rôle, le modèle d'IA de l'entreprise) s'applique dès
  l'écran suivant, sans recharger la page.

## Bon à savoir

- **Durée d'une session** : elle se ferme après 12 heures sans activité, et au plus tard
  7 jours après la connexion. Changer ou réinitialiser votre mot de passe ferme vos autres
  sessions.
- **Essais limités** : au-delà de dix mots de passe refusés pour un même compte en un
  quart d'heure, ou d'un nombre d'essais par minute depuis une même adresse réseau
  (réglé par l'exploitant), la connexion répond « Trop d’essais en peu de temps : patientez quelques minutes, puis réessayez. »
- **Compte sans mot de passe** : un compte activé par le fournisseur d'identité n'a pas de
  mot de passe. Pour se connecter aussi par mot de passe, il faut demander un mot de passe
  provisoire à un administrateur (sauf si le fournisseur est obligatoire).
- **Un lien reçu par e-mail** (invitation, réinitialisation) porte son jeton après le
  signe `#` : ouvrez-le en entier, tel que reçu.
- **Mode démonstration** : sur une installation de démonstration, la page de connexion
  propose « Comptes de démonstration (entreprise fictive) » ; un clic remplit l'adresse,
  et le mot de passe est celui que l'exploitant a choisi (« Mot de passe : valeur de
  DEMO_PASSWORD. »).

## Voir aussi

- [Conversations](conversations.md) : converser avec l'assistant.
- [Validations](validations.md) : décider des actions de l'assistant.
- [Mon compte](mon-compte.md) : mot de passe, second facteur, e-mails reçus, comptes
  reliés.
- [Messageries instantanées](messageries-instantanees.md) : converser depuis Slack,
  Telegram ou Teams.
- [Connexion (administration)](../administration/connexion.md) : fournisseurs d'identité,
  second facteur exigé.
- [Utilisateurs (administration)](../administration/utilisateurs.md) : invitations, mots
  de passe provisoires, liens de réinitialisation.
- [Rôles (administration)](../administration/roles.md) : rôles et permissions.

## Références

- ADR-021 (rôles personnalisés et mot de passe provisoire), ADR-027 (invitation par lien),
  ADR-028 (mot de passe oublié), ADR-029 (lien envoyé par l'administrateur), ADR-063
  (fournisseur d'identité), ADR-064 (invitation acceptée par le fournisseur), ADR-066
  (fournisseur obligatoire), ADR-067 (compte créé par le lien de l'entreprise), ADR-068
  (SAML 2.0), ADR-088 (limites d'authentification), ADR-200 (second facteur), ADR-201
  (second facteur exigé), ADR-203 (écrans du second facteur), ADR-222 (marque de
  l'installation), ADR-227 (profil relu à chaque navigation).
