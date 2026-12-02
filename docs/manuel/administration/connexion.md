# Connexion

L'onglet « Connexion » de l'administration règle comment les collaborateurs de votre
entreprise se connectent. Il déclare le fournisseur d'identité de l'entreprise (Microsoft 365,
Google Workspace, un fournisseur OpenID Connect ou SAML) pour qu'ils se connectent avec le
compte qu'ils ont déjà. Il prouve les domaines d'e-mail de l'entreprise et exige au besoin un
second facteur des comptes à mot de passe. La connexion par mot de passe reste possible tant
qu'aucun fournisseur n'est rendu obligatoire.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

L'onglet s'ouvre à qui détient `settings:manage` (« Paramétrer l’espace entreprise ») sur
toute l'entreprise ; cette permission ne s'attribue pas sur une seule unité. Elle ouvre aussi
l'onglet « Modèle d’IA ». Sans elle, l'onglet n'apparaît pas.

Ces comptes sont les « administrateurs de la connexion » : ils gardent leur mot de passe même
quand un fournisseur est obligatoire, pour qu'une panne du fournisseur ne bloque jamais
l'entreprise.

## Relever les adresses à donner au fournisseur

La première carte, « Connexion par le fournisseur d’identité de l’entreprise », donne ce qu'il
faut enregistrer chez votre fournisseur :

- « Adresse de retour à enregistrer chez le fournisseur », pour OpenID Connect (Microsoft 365,
  Google Workspace et les autres) ;
- pour SAML, l'identifiant de l'entreprise (l'adresse de ses métadonnées) et l'« adresse de
  réception des réponses ».

## Déclarer un fournisseur OpenID Connect

Microsoft 365, Google Workspace et les fournisseurs OpenID Connect génériques (Okta,
Keycloak…) se déclarent de la même façon.

1. Cliquez sur « Ajouter un fournisseur ».
2. Choisissez le « Type de fournisseur » : « Microsoft 365 (Entra ID) », « Google
   Workspace » ou « OpenID Connect (Okta, Keycloak…) ».
3. Saisissez le « Nom affiché sur la page de connexion » (80 caractères au plus) : facultatif
   pour Microsoft et Google, obligatoire pour un fournisseur générique.
4. Pour Microsoft, saisissez l'« Identifiant de l’annuaire (ID de locataire) ». Pour un
   fournisseur générique, l'« Adresse de l’émetteur ».
5. Saisissez l'« Identifiant client (ID d’application) » et le « Secret client ».
6. Saisissez les « Domaines d’e-mail (séparés par des virgules) » que couvre ce fournisseur.
7. Cochez au besoin les deux options décrites plus bas : connexion obligatoire et création des
   comptes.
8. Cliquez sur « Ajouter le fournisseur ».

Le formulaire rappelle ce qu'il faut créer chez le fournisseur :

- Microsoft Entra ID : une inscription d'application, comptes de cet annuaire uniquement,
  adresse de retour de type Web, puis un secret client ;
- Google Cloud : un identifiant client OAuth « Application Web » avec l'adresse de retour.
  Seuls les comptes Workspace des domaines déclarés sont acceptés ;
- un autre fournisseur : un client confidentiel (code d'autorisation) avec l'adresse de
  retour.

Le fournisseur est joint avant l'enregistrement, pour dire tout de suite ce qui ne va pas. Le
secret est chiffré sur le serveur et jamais réaffiché. Le type, l'émetteur et l'identifiant
client ne changent plus ensuite : pour en changer, déclarez un autre fournisseur. Un émetteur
de Google ou de Microsoft est refusé sous le type générique (« OpenID Connect : cet émetteur
est celui de …, choisissez ce type ») : leurs types propres vérifient mieux les adresses.

## Déclarer un fournisseur SAML 2.0

1. Chez votre fournisseur (AD FS, Entra ID, Okta…), créez une application SAML avec
   l'identifiant de l'entreprise et l'adresse de réception relevés dans la première carte,
   l'adresse e-mail comme identifiant (NameID) et des assertions signées.
2. Dans l'onglet, cliquez sur « Ajouter un fournisseur » et choisissez « SAML 2.0 (AD FS,
   Okta, Shibboleth…) ».
3. Saisissez le « Nom affiché sur la page de connexion ».
4. Collez les « Métadonnées du fournisseur (XML) » qu'il publie.
5. Saisissez les « Domaines d’e-mail (séparés par des virgules) » et cochez les options
   voulues.
6. Cliquez sur « Ajouter le fournisseur ».

Les métadonnées sont lues avant l'enregistrement : identifiant, adresse de connexion et
certificats de signature du fournisseur. Un fournisseur SAML n'a ni identifiant client ni
secret.

Quand le fournisseur renouvelle son certificat, cliquez sur « Modifier » et collez ses
nouvelles métadonnées dans « Nouvelles métadonnées du fournisseur, pour un certificat
renouvelé (laisser vide pour conserver celles enregistrées) ». Seules les métadonnées du même
fournisseur sont acceptées : un autre se déclare à part.

## Modifier, désactiver ou supprimer un fournisseur

Chaque fournisseur a sa carte : son nom, son type, les badges « Obligatoire », « Crée les
comptes », « Actif » ou « Désactivé », son émetteur et son client (« secret enregistré » ou
« sans secret »), ses domaines et, s'il est actif, le lien de connexion de l'entreprise.

- « Modifier » change le nom, le secret client (« Nouveau secret client (laisser vide pour
  conserver le secret enregistré) »), les métadonnées SAML, les domaines et les deux options.
  Cliquez ensuite sur « Enregistrer ».
- « Désactiver » le retire de la page de connexion : il n'est plus proposé à personne.
  « Activer » le remet en service.
- « Supprimer », après confirmation, retire le fournisseur, ses domaines, son secret et les
  liens entre comptes et identités : s'il est déclaré de nouveau, chacun doit relier son
  compte de nouveau.

## Ce que voient vos collaborateurs

La page de connexion demande l'adresse e-mail. Quand un compte porte cette adresse et que son
domaine est couvert par un fournisseur actif, elle propose « Se connecter avec … ». Un compte
invité voit « Activer mon compte avec … » : il s'active sans choisir de mot de passe. À la
première connexion, la plateforme relie le compte à l'identité du fournisseur, si le
fournisseur garantit l'adresse et qu'elle relève d'un domaine déclaré. Ensuite, seule cette
identité compte.

Un fournisseur ne sert que les comptes de votre entreprise : déclarer le domaine d'une autre
entreprise ne vous donne pas ses comptes. Un compte désactivé n'est proposé à aucun
fournisseur.

## Diffuser le lien de connexion de l'entreprise

La carte d'un fournisseur actif donne le « Lien de connexion de l’entreprise ».

1. Cliquez sur « Copier le lien » (le bouton devient « Lien copié »).
2. Diffusez-le à vos collaborateurs.

Avec ce lien, ils se connectent sans saisir leur adresse ; la page affiche le nom de
l'entreprise et du fournisseur avant de les y envoyer. Sans l'option de création des comptes,
leur compte doit déjà exister dans la plateforme.

## Créer les comptes à la première connexion

L'option « Créer le compte d’un collaborateur de ces domaines à sa première connexion par le
lien de connexion de l’entreprise : actif, sans rôle ni unité, à son nom tel que le
fournisseur le donne. » évite d'inviter les collaborateurs un à un.

1. Cochez l'option à la déclaration ou par « Modifier », puis enregistrez.
2. Diffusez le lien de connexion de l'entreprise.
3. Après la première connexion d'un collaborateur, donnez-lui un rôle et une unité dans
   l'onglet « Utilisateurs ».

Un compte n'est créé que si la connexion est partie du lien de l'entreprise, jamais d'une
adresse saisie sur la page de connexion. L'adresse doit être garantie par le fournisseur et
relever de l'un de ses domaines. Une adresse déjà prise, dans votre entreprise ou une autre,
n'est jamais reprise. Le compte créé est actif, sans mot de passe, sans rôle ni unité : il ne
peut rien faire tant qu'un administrateur ne lui a pas donné de rôle.

Pour un fournisseur OpenID Connect générique ou SAML, la création n'a lieu que dans un domaine
que l'entreprise a prouvé (section suivante). Microsoft 365 et Google Workspace n'en ont pas
besoin, sauf dans un domaine qu'une autre entreprise a prouvé.

## Prouver un domaine

La carte « Domaines de l’entreprise » apparaît dès qu'un fournisseur déclare un domaine. Pour
chacun, elle donne l'« Enregistrement TXT » à publier (`_mimorya.<domaine>`), sa « Valeur »
(`mimorya-verification=…`, propre à votre entreprise) et un badge « Non prouvé » ou « Prouvé
le … ».

1. Publiez l'enregistrement TXT dans le DNS du domaine.
2. Une fois l'enregistrement propagé, cliquez sur « Vérifier ».

Le serveur lit l'enregistrement. S'il porte la valeur attendue, le domaine est prouvé, daté et
inscrit au journal d'audit. Sinon, l'écran dit ce qui manque, par exemple « DNS : aucun
enregistrement TXT … ne porte la valeur attendue ; publiez-le, puis vérifiez de nouveau une
fois propagé ». « Vérifier de nouveau » relit l'enregistrement et met la date à jour.

Un domaine prouvé réserve ses nouvelles adresses à votre entreprise : aucune autre ne peut y
créer de compte, ni par invitation, ni par son lien de connexion, sauf si elle l'a prouvé
aussi. La preuve n'est pas relue ensuite et survit au fournisseur qui couvrait le domaine.

## Rendre un fournisseur obligatoire

L'option « Connexion obligatoire par ce fournisseur pour ses domaines : le mot de passe y est
refusé, sauf aux administrateurs de la connexion de l’entreprise, qui gardent le leur en cas
de panne du fournisseur. » fait passer tous les comptes de ces domaines par le fournisseur, et
donc par ses propres règles (second facteur, accès conditionnel, départs gérés dans
l'annuaire).

Tant que le fournisseur est actif et obligatoire, les comptes de ses domaines :

- ne se connectent plus par mot de passe : la page de connexion ne leur propose que le
  fournisseur ;
- n'acceptent leur invitation que par le fournisseur ;
- ne reçoivent ni lien de réinitialisation du mot de passe, ni mot de passe provisoire.

Les administrateurs de la connexion trouvent sur la page de connexion le lien « Administrateur
de la connexion : se connecter par mot de passe ». Les sessions ouvertes par mot de passe
avant le changement restent valables jusqu'à leur fin. Le mot de passe d'un compte n'est pas
effacé : si le fournisseur cesse d'être obligatoire ou est désactivé, le compte retrouve le
sien.

## Exiger un second facteur

La section « Second facteur » choisit qui doit, après son mot de passe, donner à chaque
connexion un code de son application d'authentification.

1. Sous « Exigé de », choisissez :
   - « Personne » : chacun choisit d'activer le sien depuis « Mon compte » ;
   - « Les administrateurs » : les comptes qui détiennent une permission d'administration,
     sur un périmètre quelconque (valider les actions de son équipe ou déposer des documents
     n'en est pas une) ;
   - « Tous les comptes à mot de passe ».
2. Cliquez sur « Enregistrer l’exigence » (actif seulement si le choix a changé).

L'écran confirme : « Enregistré. L’exigence s’applique à la prochaine connexion de chacun. ».
Le changement est inscrit au journal d'audit avec l'ancienne et la nouvelle valeur.

**Ce que vivent les utilisateurs.** Un compte concerné qui n'a pas encore de second facteur
s'enrôle à sa prochaine connexion par mot de passe, avant toute session : à la connexion, à la
fin d'un mot de passe oublié ou à l'acceptation de son invitation. Une fois exigé, il ne peut
plus le désactiver depuis « Mon compte ». Les sessions déjà ouvertes restent jusqu'à leur fin.
Les comptes qui se connectent par le fournisseur d'identité ne sont pas concernés : leur
fournisseur demande son propre second facteur. Pour un compte qui a perdu son application, un
administrateur des comptes réinitialise le second facteur depuis « Utilisateurs ».

## Bon à savoir

- **Clé maître** : sans clé maître configurée par l'exploitant, le serveur ne conserve aucun
  secret. L'onglet le dit, n'offre pas « Ajouter un fournisseur », et seule « Personne » reste
  possible pour le second facteur.
- **Un domaine, un fournisseur** : dans une entreprise, un domaine ne relève que d'un
  fournisseur (« Le domaine … relève déjà d’un autre fournisseur de l’entreprise »).
- **Pouvoir des administrateurs de la connexion** : qui déclare les fournisseurs peut se
  connecter comme les comptes de ses domaines qui ne sont pas encore reliés à une identité,
  invités compris. C'est le même niveau de pouvoir que fixer un mot de passe provisoire ;
  chaque liaison est inscrite au journal d'audit.
- **SAML** exige que la plateforme soit servie en HTTPS. La connexion à l'initiative du
  fournisseur, les assertions chiffrées et la déconnexion unique ne sont pas prises en charge.
- **Délai** : la plateforme garde une heure la déclaration et les clés de chaque fournisseur.
  Un changement des adresses du fournisseur est vu au plus tard une heure après ; des clés
  renouvelées le sont dès le premier jeton qu'elles signent.
- **Réseau** : le serveur doit pouvoir joindre le fournisseur. Pour un fournisseur du réseau
  privé de l'entreprise, adressez-vous à l'exploitant.
- Un échec de connexion par le fournisseur ramène à la page de connexion avec un message
  générique ; sa raison est inscrite au journal d'audit, sans jeton ni code.
- Le registre des traitements nomme chaque fournisseur d'identité actif et le second facteur
  exigé.

## Voir aussi

- [Utilisateurs](utilisateurs.md) : inviter, donner un rôle aux comptes créés, réinitialiser
  un second facteur.
- [Prise en main](../utilisateur/prise-en-main.md) : la connexion vue par les utilisateurs.
- [Mon compte](../utilisateur/mon-compte.md) : activer son second facteur.
- [Modèle d’IA](modele-ia.md) : l'autre onglet de `settings:manage`.
- [Registre des traitements](registre-traitements.md) : fournisseurs et mesures de sécurité.

## Références

- ADR-063 (connexion OpenID Connect), ADR-064 (invitation acceptée par le fournisseur),
  ADR-065 (déclarations gardées une heure), ADR-066 (fournisseur obligatoire), ADR-067
  (création du compte par le lien), ADR-068 (SAML 2.0), ADR-069 (preuve DNS d'un domaine),
  ADR-201 (second facteur exigé), ADR-204 (écrans du second facteur).
- `apps/web/components/admin/identity-providers/`.
- `crates/api/src/routes/admin/identity_providers.rs`,
  `crates/api/src/routes/admin/second_factor_policy.rs`,
  `crates/api/src/services/admin/identity_providers.rs`,
  `crates/api/src/services/admin/domain_proofs.rs`,
  `crates/api/src/services/admin/second_factor_policy.rs`, `crates/api/src/services/sso/`,
  `crates/core/src/identity_providers/`.
