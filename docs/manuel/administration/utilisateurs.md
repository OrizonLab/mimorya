# Utilisateurs

L'onglet « Utilisateurs » est l'annuaire des comptes de l'entreprise. Les administrateurs
des comptes y créent les comptes par invitation, rattachent chacun à son unité, règlent son
niveau d'habilitation aux données, remettent un mot de passe, désactivent ou effacent un
compte, déclarent l'absence d'un collaborateur empêché et réinitialisent un second facteur
perdu. Les administrateurs des rôles y donnent les rôles, à un compte ou aux membres d'un
groupe du fournisseur d'identité. La même page offre les jetons avec lesquels ce
fournisseur provisionne les comptes par SCIM.

## Qui y a accès

| Permission                                                                   | Ce qu'elle ouvre                                                                                                                                                                                 |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `user:read` (« Consulter l’annuaire »)                                       | L'onglet et l'annuaire : nom, fonction, unité et état de chaque compte. Le rôle « Collaborateur » la contient.                                                                                   |
| `user:manage` (« Gérer les comptes »), sur toute l'entreprise                | Adresses et dernières connexions ; « Ajouter un collaborateur » ; profil, mot de passe ou invitation, état, attributs, absence et second facteur d'un compte ; section « Provisionnement SCIM ». |
| `role:manage` (« Gérer les rôles et habilitations »), sur toute l'entreprise | Adresses et dernières connexions ; colonne « Habilitations » ; section « Habilitations » d'un compte ; section « Groupes du fournisseur d’identité ».                                            |
| `user:erase` (« Effacer les comptes désactivés »), sur toute l'entreprise    | Adresse des comptes désactivés et section « Effacement ».                                                                                                                                        |

Le rôle « Administrateur technique » contient les quatre. Qui ne détient que `user:read`
voit l'annuaire sans aucun bouton. Qui ne détient que `user:erase` n'ouvre que les comptes
désactivés, et n'y trouve que l'effacement.

Aucune de ces actions ne s'applique à votre propre compte : votre ligne n'a pas de bouton
« Gérer », et, pour qui gère les comptes, dit « Votre compte : géré par un autre
administrateur. ». Pour votre profil,
votre mot de passe ou votre absence, passez par « Mon compte » et « Validations ».

## Lire l'annuaire

Le tableau a quatre colonnes : « Collaborateur », « Unité », « Habilitations » et
« Dernière connexion ».

- Sous le nom : la fonction, l'adresse (pour les administrateurs), puis des badges :
  « Invité » ou « Désactivé » si le compte n'est pas actif, « Second facteur » s'il a un
  second facteur actif (pour les administrateurs des comptes seulement).
- Pour un compte invité, une ligne dit où en est l'invitation : « Invitation valable
  jusqu’au … », « Invitation expirée » ou « Aucune invitation en cours ».
- « Habilitations » liste les rôles du compte et leur périmètre, par exemple
  « Collaborateur — ses propres données ».
- « Gérer » ouvre le panneau du compte ; « Fermer » le replie.

## Créer un compte

1. Cliquez sur « Ajouter un collaborateur ».
2. Remplissez :
   - « Nom affiché » (2 à 120 caractères) ;
   - « Adresse e-mail » ;
   - « Fonction » (facultatif, 120 caractères au plus) ;
   - « Unité de rattachement » (« Aucune » possible) ;
   - « Niveau d’habilitation aux données » : « Public », « Interne » (choisi par défaut),
     « Confidentiel » ou « Restreint ».
3. Cliquez sur « Créer le compte ».

Le compte est créé à l'état « Invité », sans mot de passe : il ne peut pas encore se
connecter. Il reçoit le rôle « Collaborateur » sur ses propres données ; attribuez ensuite
ses rôles métier depuis sa fiche (voir [Donner un rôle](#donner-un-rôle-à-un-compte)).

Une carte « Invitation de … » s'affiche en tête de l'onglet :

- **Si l'exploitant a configuré un relais d'e-mail** : « Invitation envoyée à …. Le lien
  est valable jusqu’au … ». Cliquez sur « Fermer ».
- **Sinon, ou si l'envoi a échoué** : la carte dit pourquoi (par exemple « Aucun serveur
  d’e-mail n’est configuré : transmettez ce lien vous-même ») et montre le lien. Copiez-le
  avec « Copier le lien », transmettez-le à la personne par un canal sûr, puis cliquez sur
  « J’ai transmis le lien ». Le lien ne sera plus affiché.

Le lien d'invitation sert une seule fois, pendant sept jours. La personne y choisit son mot
de passe, ou se connecte par le fournisseur d'identité de l'entreprise s'il est déclaré
(voir [Prise en main](../utilisateur/prise-en-main.md) et [Connexion](connexion.md)).

Refus fréquents :

- « Cette adresse e-mail est déjà utilisée » : une adresse ne sert qu'à un compte sur toute
  la plateforme, toutes entreprises confondues.
- « Cette adresse relève d’un domaine prouvé par une autre entreprise ».

## Renvoyer une invitation

Pour un compte qui n'a pas encore choisi son mot de passe (lien perdu ou expiré) :

1. Cliquez sur « Gérer », puis sur « Renvoyer l’invitation ».
2. Confirmez « Envoyer une nouvelle invitation à … ? L’ancien lien ne fonctionnera plus. ».

Un nouveau lien, valable sept jours, part par e-mail ou s'affiche comme à la création.
L'ancien cesse de fonctionner.

## Modifier le profil d'un compte

1. Cliquez sur « Gérer ».
2. Changez le « Nom affiché », la « Fonction », l'« Unité de rattachement » ou le « Niveau
   d’habilitation aux données ».
3. Cliquez sur « Enregistrer ».

Le niveau d'habilitation borne ce que la personne lit : une ressource plus sensible que
son niveau lui reste fermée, sauf ses propres données. Les niveaux vont du moins au plus
protégé : « Public », « Interne », « Confidentiel », « Restreint ».

Les attributs du compte, dans la section « Attributs » du même panneau, sont décrits dans
[Organisation](organisation.md#poser-les-attributs-dun-collaborateur).

## Donner un rôle à un compte

Section « Habilitations » du panneau, avec `role:manage` sur toute l'entreprise.

1. Cliquez sur « Gérer ».
2. Dans « Habilitations », choisissez le « Rôle ».
3. Choisissez le « Périmètre » :
   - « Toute l’entreprise » ;
   - « Une unité et ses sous-unités » (choisi par défaut) ;
   - « Une unité seule » ;
   - « Ses propres données ».
4. Pour un périmètre d'unité, choisissez l'« Unité ».
5. Facultatif : une date dans « Jusqu’au (facultatif) ». L'habilitation cesse à la fin de
   ce jour.
6. Cliquez sur « Attribuer le rôle ».

Pour retirer une habilitation, cliquez sur la croix à droite de son libellé, puis
confirmez « Retirer l’habilitation « … » ? ». Une habilitation datée affiche « — jusqu’au
… ». Une habilitation qu'un groupe donne porte son nom entre parenthèses et « — se retire
dans « Groupes du fournisseur d’identité » » : elle n'a pas de croix (voir
[Associer un groupe à un rôle](#associer-un-groupe-à-un-rôle)).

Refus fréquents :

- « Ce rôle d’administration ne peut être attribué que sur toute l’entreprise ».
- « Ce rôle est déjà attribué sur ce périmètre ».
- « La date d’échéance doit être dans le futur ».

Les rôles eux-mêmes se créent dans l'onglet « Rôles » (voir [Rôles](roles.md)).

## Réinitialiser le mot de passe d'un compte

Le panneau d'un compte propose un ou deux boutons, selon son état et la présence d'un
relais d'e-mail :

| État du compte | Relais d'e-mail configuré                                              | Pas de relais                     |
| -------------- | ---------------------------------------------------------------------- | --------------------------------- |
| Invité         | « Renvoyer l’invitation »                                              | « Renvoyer l’invitation »         |
| Actif          | « Envoyer un lien de réinitialisation » et « Mot de passe provisoire » | « Réinitialiser le mot de passe » |
| Désactivé      | « Réinitialiser le mot de passe »                                      | « Réinitialiser le mot de passe » |

### Envoyer un lien de réinitialisation

Le lien de réinitialisation n'existe que si l'exploitant de la plateforme a configuré un
relais d'e-mail (SMTP). C'est la voie à préférer : vous ne voyez jamais le lien.

1. Cliquez sur « Gérer », puis sur « Envoyer un lien de réinitialisation ».
2. Confirmez « Envoyer à … un lien pour choisir un nouveau mot de passe ? Son mot de passe
   actuel reste valable jusqu’à l’utilisation du lien. ».

La carte « Lien de réinitialisation de … » dit : « Lien envoyé à …, valable jusqu’au … ».
Le lien, valable 24 heures, sert une fois. Le message nomme l'administrateur qui l'a
envoyé. Quand la personne l'utilise, toutes ses sessions sont fermées. D'ici là, son mot de
passe et ses sessions restent valables : pour couper l'accès tout de suite, donnez plutôt
un mot de passe provisoire, ou désactivez le compte.

Si l'envoi échoue, le lien est supprimé et le refus le dit : « L’e-mail n’a pas pu être
envoyé (…) : donnez plutôt un mot de passe provisoire ».

### Donner un mot de passe provisoire

1. Cliquez sur « Gérer », puis sur « Mot de passe provisoire » (ou « Réinitialiser le mot
   de passe »).
2. Confirmez « Remplacer le mot de passe de … par un mot de passe provisoire ? Ses sessions
   seront fermées. ».

La carte « Mot de passe provisoire de … » montre le mot de passe une seule fois.
Transmettez-le par un canal sûr, puis cliquez sur « J’ai transmis le mot de passe ». Les
sessions du compte sont fermées. À sa prochaine connexion, la personne doit le remplacer
par un mot de passe de son choix ; elle ne peut rien faire d'autre avant.

Refus fréquents :

- « Ce compte n’a pas encore choisi son mot de passe : renvoyez-lui plutôt son
  invitation ».
- « Ce compte se connecte par …, obligatoire : pas de mot de passe provisoire » (ou « pas de
  lien de réinitialisation ») : l'entreprise impose son fournisseur d'identité pour ce
  domaine (voir [Connexion](connexion.md)).
- « Ce compte n’a pas de mot de passe à réinitialiser » : le compte n'a jamais eu de mot de
  passe (créé par SCIM, par exemple). Donnez-lui un mot de passe provisoire.
- « Ce compte est désactivé : réactivez-le d’abord », pour un lien.

## Désactiver ou réactiver un compte

1. Cliquez sur « Gérer », puis sur « Désactiver le compte ».
2. Confirmez « Désactiver le compte de … ? Ses sessions seront fermées. ».

Un compte désactivé ne peut plus se connecter. Il perd aussitôt :

- ses sessions et son invitation en cours ;
- les comptes Microsoft 365 ou Google qu'il avait reliés ;
- ses identités reliées à Slack, Telegram ou Teams ;
- son compte à la messagerie de l'entreprise ;
- les autorisations qu'il avait données lui-même à des serveurs MCP, révoquées chez leur
  serveur.

Une demande en cours pour ce compte s'arrête à sa prochaine étape. Ses rôles et ses
conversations restent ; sa mémoire personnelle est supprimée après la durée réglée dans
[Conservation des données](conservation-donnees.md) (30 jours par défaut). Le badge
« Désactivé » apparaît dans l'annuaire.

Pour réactiver, cliquez sur « Réactiver le compte » et confirmez « Réactiver le compte de …
? ». Le compte ne retrouve rien de ce qu'il a perdu : la personne relie de nouveau ses
comptes. Un compte qui n'avait jamais choisi son mot de passe redevient « Invité » :
renvoyez-lui son invitation.

## Effacer un compte désactivé

L'effacement supprime un compte et ce que la plateforme garde sur la personne. Il est
réservé à `user:erase`, sur toute l'entreprise, et ne se défait pas.

1. Désactivez d'abord le compte (voir ci-dessus).
2. Cliquez sur « Gérer » : la section « Effacement » apparaît.
3. Lisez ce qui part et ce qui reste.
4. Retapez l'adresse du compte dans « Adresse du compte, à retaper pour confirmer » (la
   casse et les espaces autour ne comptent pas).
5. Cliquez sur « Effacer le compte ».

Partent avec le compte : ses conversations, ses mémoires personnelles, ses tâches, ses
déclencheurs, ses missions, les demandes faites pour lui, ses comptes reliés et ses
sessions. Ce qu'il a laissé à l'entreprise reste, sans plus le nommer : documents déposés,
mémoires d'unité ou d'entreprise, compétences, décisions prises sur les validations des
autres, consommation, et l'issue de ses demandes, comptée dans son unité pour le bilan
de l'entreprise. Le journal d'audit garde les entrées qui le nommaient.

Une carte « Compte effacé : … » dit ce qui est parti, par exemple « Sont partis avec lui
2 conversations (14 messages), 1 mémoire personnelle et 3 demandes faites pour lui. ». Le
compte disparaît de l'annuaire.

L'effacement est refusé, sans rien changer, dans ces cas :

- « Désactivez d’abord le compte : seul un compte désactivé peut être effacé. »
- « L’adresse saisie n’est pas celle du compte : l’effacement n’a pas eu lieu. »
- « Des demandes de ce compte sont en cours ou attendent une validation : l’effacement
  attend qu’elles se terminent. »
- « Des demandes attendent la décision de ce compte : l’effacement attend qu’elles soient
  décidées ou échues. »
- « Ce compte remplace un collègue absent : désignez d’abord un autre remplaçant. »
- « Ce compte dirige une unité : désignez d’abord un autre responsable. » (voir
  [Organisation](organisation.md#désigner-le-responsable-dune-unité))

L'effacement n'atteint ni les sauvegardes déjà faites, ni ce que le SIEM de l'entreprise a
déjà exporté du journal d'audit.

## Déclarer l'absence d'un collaborateur empêché

Un responsable malade ou accidenté ne peut pas déclarer lui-même son absence dans
« Validations ». L'administrateur des comptes le fait pour lui. Le remplaçant désigné valide
à sa place les demandes qui l'attendent, là où il en a lui-même le droit ; la désignation
ne lui en donne aucun.

1. Cliquez sur « Gérer » sur la ligne du collaborateur. La section « Absence » n'apparaît
   que pour un compte actif.
2. Choisissez le « Remplaçant ». Ne sont proposés que les collègues qui détiennent la
   permission « Valider les actions de son périmètre » sur une unité ou sur toute
   l'entreprise, vous mis à part.
3. Choisissez les jours : « Du » (aujourd'hui : dès maintenant) et « Au (inclus) ». Une
   absence dure au plus 90 jours.
4. Cliquez sur « Déclarer son absence ».

La section dit ensuite « … remplace … du … au …. Absence déclarée par …. ». Elle dit aussi
si la personne a été prévenue : « Un e-mail en informe … » ou « Aucun e-mail n’a pu
informer … : prévenez cette personne. ». Sans relais d'e-mail, la section l'annonce
d'avance : « Ce serveur n’envoie pas d’e-mail : prévenez-la. ».

Pour y mettre fin, cliquez sur « Lever l’absence » et confirmez « Lever l’absence de … ? ».

Ce que voit la personne : dans « Validations », son absence, avec le nom de
l'administrateur qui l'a déclarée. Elle garde la main : elle peut y mettre fin, ou en
déclarer une autre, qui devient la sienne. Pendant l'absence, l'avis et la relance des
demandes qu'elle devait valider vont au remplaçant (voir
[Circuit de validation](circuit-validation.md) et
[Validations](../utilisateur/validations.md)).

Si personne ne peut remplacer, la section le dit : « Aucun collègue, vous mis à part, ne
détient le droit de valider des actions : personne ne peut remplacer ce collaborateur. ».

## Réinitialiser le second facteur d'un autre compte

Pour une personne qui a perdu son application d'authentification et ses codes de secours.
Le bouton n'apparaît que si le compte a un second facteur actif (badge « Second facteur »).

1. Cliquez sur « Gérer », puis sur « Réinitialiser le second facteur ».
2. Confirmez « Réinitialiser le second facteur de … ? Ses codes de secours ne serviront
   plus et ses sessions seront fermées. ».

La carte « Second facteur de … réinitialisé » dit la suite : « Ses sessions sont fermées.
À sa prochaine connexion, son mot de passe suffit, ou il lui est demandé d’enrôler une
nouvelle application si l’entreprise l’exige de lui. ». Les connexions qui attendaient un
code sont terminées. La réinitialisation est inscrite au journal d'audit. Aucun e-mail
n'est envoyé à la personne.

Vous ne réinitialisez pas votre propre second facteur : un autre administrateur des
comptes le fait.

## Provisionner les comptes par SCIM

La section « Provisionnement SCIM », sous l'annuaire, sert au fournisseur d'identité de
l'entreprise (Microsoft Entra ID, Okta…). Avec un jeton, il crée, change, désactive et
retire les comptes par SCIM 2.0. Elle est montrée à qui détient `user:manage` sur toute
l'entreprise : un jeton en a le pouvoir.

### Créer un jeton

1. Notez l'adresse donnée par « Adresse SCIM à donner au fournisseur d’identité : … ».
2. Dans « Nom du nouveau jeton : le fournisseur d’identité qui le détiendra », saisissez un
   nom (80 caractères au plus).
3. Cliquez sur « Créer un jeton ».
4. La carte « Jeton « … » » montre le secret dans « Jeton secret, à donner au fournisseur
   d’identité ». Copiez-le (« Copier le jeton ») : il ne sera plus affiché. « Exemple de
   lecture » montre une requête de test.
5. Dans le fournisseur d'identité, saisissez l'adresse SCIM (« URL du locataire » dans
   Microsoft Entra ID, « Base URL » dans Okta) et le jeton.
6. Cliquez sur « J’ai noté le jeton ».

Le tableau liste chaque jeton : « Jeton », « Créé le » et « Dernier usage » (« Jamais »
s'il n'a pas servi). L'entreprise a cinq jetons au plus : « L’entreprise a déjà 5 jetons :
retirez-en un pour en créer un autre. ».

### Retirer un jeton

Cliquez sur « Retirer » et confirmez « Retirer le jeton « … » ? Le fournisseur d’identité
qui le détient ne créera ni ne changera plus aucun compte. ». Retirez aussitôt un jeton qui
a pu être divulgué.

### Ce que fait le fournisseur d'identité

- Il lit tous les comptes de l'entreprise, y compris ceux créés depuis l'administration,
  pour les rapprocher des siens.
- Un compte qu'il crée a l'adresse, le nom, la fonction et l'identifiant qu'il envoie. Il
  n'a pas de mot de passe, n'est rattaché à aucune unité, a le niveau d'habilitation par
  défaut et le seul rôle « Collaborateur » sur ses propres données. La personne se connecte
  par le fournisseur d'identité ; sinon, donnez-lui un mot de passe provisoire.
- Il change le nom, la fonction et l'état actif d'un compte. Il ne change jamais son
  adresse.
- Un compte qu'il désactive perd aussitôt ce que retire une désactivation par
  l'administration.
- Un compte qu'il retire est désactivé et sort de sa vue, jamais supprimé : son adresse
  reste prise. Réactivé par l'administration, le compte redevient visible pour lui.
- Il peut réactiver un compte qu'un administrateur a désactivé, et désactiver tout compte,
  administrateurs compris. Entra ID et Okta n'agissent que sur les personnes assignées à
  l'application : gardez un compte d'administrateur qu'ils ne gèrent pas.
- Il peut aussi envoyer les groupes de son annuaire et leurs membres, si vous l'activez
  chez lui (dans les mappages de l'approvisionnement de Microsoft Entra ID, par « Push
  Groups » dans Okta). Un groupe ne donne aucun droit tant qu'un administrateur ne lui
  fait pas donner un rôle sur un périmètre (voir
  [Associer un groupe à un rôle](#associer-un-groupe-à-un-rôle)) ; ses membres tiennent
  alors ce rôle tant qu'ils y sont, et le perdent quand le fournisseur les en retire. Un
  membre doit être un compte que le fournisseur voit ; un compte qu'il retire quitte tous
  ses groupes.
- Les comptes qu'un jeton met dans un groupe qui donne des rôles ne les reçoivent que si
  le compte qui a créé le jeton peut attribuer ces rôles (role:manage et les droits
  d'administration qu'ils portent, sur toute l'entreprise), et ce compte ne les reçoit
  jamais par son propre jeton. Les autres sont membres sans ces rôles : le fournisseur
  n'est pas refusé, la section des groupes dit « Ne reçoit pas : … » pour eux et le
  journal d'audit dit pourquoi, dans la colonne « Détail » de la modification du groupe.
  Créez le jeton avec le compte d'un administrateur qui détient ces droits, et faites
  attribuer à ce compte ses propres rôles par un autre administrateur. Un administrateur
  qu'un jeton met dans un groupe, le sien ou celui d'un autre, ne règle plus les rôles de
  ce groupe : un autre administrateur le fait.
- La même règle vaut quand vous faites donner un rôle à un groupe déjà rempli : seuls
  les membres qu'un tel jeton y a mis le reçoivent. Les autres restent membres, sans le
  rôle : le nombre de ceux qui le tiennent est alors plus petit que celui des membres.
  Attribuez-le-leur vous-même, ou faites-les retirer du groupe puis remettre par le
  fournisseur avec un jeton créé par un administrateur qui détient ces droits.

## Associer un groupe à un rôle

Section « Groupes du fournisseur d’identité », sous le provisionnement, avec `role:manage`
sur toute l'entreprise. Elle liste les groupes que le fournisseur d'identité a envoyés, du
plus récent au plus ancien ; au-delà de 200, elle le dit : « Seuls les 200 groupes les plus
récents sont montrés. ». Sans groupe : « Aucun groupe : le fournisseur d’identité n’en a
envoyé aucun. ».

Chaque groupe montre son nom, « … membre(s) » et les rôles qu'il donne : « Rôle — périmètre
— reçu par … membre(s) sur … ». Sans rôle : « Ce groupe ne donne aucun rôle. ».

### Voir les membres d'un groupe

Cliquez sur « Voir les membres » (« Masquer les membres » pour refermer). Le tableau a deux
colonnes, du dernier membre ajouté au plus ancien ; au-delà de 200, il le dit : « Seuls
les 200 derniers membres ajoutés sont montrés. ».

- « Membre » : son nom, son adresse et l'état d'un compte qui n'est pas actif.
- « Rôles reçus par le groupe » : en vert, chaque rôle qu'il tient par le groupe ; en
  orange, « Ne reçoit pas : … » pour un rôle que le groupe donne et qu'il ne tient pas. Le
  jeton qui l'a mis dans le groupe ne pouvait pas le lui faire donner (voir
  [Ce que fait le fournisseur d'identité](#ce-que-fait-le-fournisseur-didentité)).

Vérifiez les membres avant de faire donner un rôle : tous ceux qu'un jeton habilité y a mis
le reçoivent aussitôt.

### Faire donner un rôle par un groupe

1. Sous le groupe, choisissez le « Rôle ».
2. Choisissez le « Périmètre » (« Toute l’entreprise » par défaut), et pour une unité,
   l'« Unité ».
3. Cliquez sur « Associer le rôle ».

Refus fréquents :

- « Ce rôle d’administration ne peut être attribué que sur toute l’entreprise ».
- « Ce groupe donne déjà ce rôle sur ce périmètre ».
- Un rôle qui porte des droits d'administration que vous ne détenez pas vous-même sur
  toute l'entreprise : personne ne fait donner par un groupe plus qu'il ne détient.

### Retirer un rôle à un groupe

Cliquez sur « Retirer » à droite du rôle et confirmez « Ne plus donner « … » aux membres du
groupe « … » ? … personne(s) perdent ce rôle. ». Tous ceux qui le tenaient par le groupe le
perdent aussitôt. Un rôle qu'un groupe donne ne se retire pas d'un compte seul.

### Un groupe dont vous êtes membre

Il porte « Vous en êtes membre » et dit « Vous êtes membre de ce groupe : un autre
administrateur règle ses rôles. » : il n'a ni formulaire ni bouton « Retirer ». Personne ne
change ses propres droits.

## Bon à savoir

- **Tout est tracé.** Création, invitation, changement de profil, désactivation,
  réinitialisation, effacement, absence, jetons et rôles donnés par un groupe sont
  inscrits au journal d'audit, à votre nom ; ce que fait le fournisseur d'identité par SCIM l'est au nom de la plateforme, avec
  le jeton qu'il a utilisé. Le journal ne garde ni les liens, ni les mots de passe, ni les secrets des jetons, ni
  les valeurs des attributs.
- **Un mot de passe provisoire vous est montré.** Vous pourriez vous en servir pour vous
  connecter à la place de la personne ; c'est inscrit au journal (`user.password_reset`).
  Préférez le lien de réinitialisation quand un relais d'e-mail existe.
- **Deux gestionnaires des comptes.** Vous ne réinitialisez ni votre mot de passe ni votre
  second facteur depuis l'administration. Si vous êtes le seul à détenir `user:manage`,
  seul l'exploitant de la plateforme peut vous débloquer.
- **Un compte peut naître autrement.** Le fournisseur d'identité de l'entreprise peut créer
  les comptes par SCIM (ci-dessus), ou à la première connexion d'une personne par le lien de
  l'entreprise (voir [Connexion](connexion.md)). Un compte créé à la première connexion n'a
  ni rôle ni unité : il ne peut rien tant que vous ne lui donnez pas de rôle.
- **Démonstration.** Les comptes `prenom.nom@neo-maintenance.example` n'existent que dans
  l'entreprise de démonstration.

## Questions fréquentes

**Le bouton « Envoyer un lien de réinitialisation » n'apparaît pas.** Le serveur n'a pas de
relais d'e-mail, ou le compte n'est pas actif. Donnez un mot de passe provisoire, ou
renvoyez l'invitation d'un compte invité.

**Je ne vois pas la section « Absence ».** Le compte n'est pas actif, ou vous ne détenez
pas `user:manage` sur toute l'entreprise.

**Je ne vois pas « Effacer le compte ».** Le compte n'est pas désactivé, ou vous ne
détenez pas `user:erase` : gérer les comptes ne suffit pas.

## Voir aussi

- [Rôles](roles.md) : les rôles à attribuer et leurs permissions.
- [Organisation](organisation.md) : unités de rattachement et attributs.
- [Connexion](connexion.md) : fournisseur d'identité, fournisseur obligatoire, second
  facteur exigé.
- [Circuit de validation](circuit-validation.md) : rôle du remplaçant pendant une absence.
- [Mon compte](../utilisateur/mon-compte.md) : ce que chacun règle pour lui-même.
- [Journal d’audit](journal-audit.md) : retrouver les changements faits sur un compte.

## Références

- ADR-021 (mot de passe provisoire à remplacer), ADR-023 (attributs), ADR-027
  (invitations), ADR-029 (lien de réinitialisation envoyé par l'administrateur), ADR-035
  (droits relus à chaque étape), ADR-078 et ADR-079 (absence d'un collaborateur empêché),
  ADR-183, ADR-184, ADR-258 et ADR-259 (SCIM), ADR-189 et ADR-190 (effacement), ADR-202 et ADR-204 (second
  facteur réinitialisé).
- `apps/web/components/admin/users/`, `apps/web/components/admin/bearer-tokens/`,
  `crates/api/src/routes/admin/users.rs`, `crates/api/src/routes/admin/absences.rs`,
  `crates/api/src/routes/admin/scim.rs`, `crates/api/src/services/admin/users.rs`,
  `invitations.rs`, `reset_links.rs`, `account_access.rs`, `account_erasure.rs`,
  `absences.rs`, `second_factor_reset.rs`, `crates/api/src/services/scim/`,
  `crates/core/src/account_erasure.rs`.
