# Connecteurs : messagerie et agendas

Pour que l'assistant lise les e-mails et l'agenda d'un collaborateur, et, si l'entreprise le
permet, envoie un e-mail ou crée un rendez-vous en son nom, l'onglet « Connecteurs » offre
trois connecteurs : l'application Microsoft 365, le client Google Workspace et la messagerie
standard (IMAP, SMTP, CalDAV). L'administrateur déclare celui de l'entreprise une fois ;
chaque collaborateur relie ensuite **son propre compte** dans « Mon compte ». L'assistant ne
lit que ce que la personne servie peut lire, et n'écrit rien sans validation.

## Qui y a accès

- Déclarer, modifier ou supprimer l'un de ces connecteurs demande « Configurer les
  connecteurs » (`connector:manage`) sur toute l'entreprise.
- Relier son compte, puis profiter des outils, demande « Utiliser les connecteurs »
  (`connector:use`).
- Le secret d'une application Microsoft 365 ou d'un client Google Workspace, et le mot de
  passe de chacun à la messagerie standard, ne se conservent que si l'exploitant a configuré la
  clé maîtresse (voir [le guide d'installation](../../INSTALLATION.md)).

## Ce que les trois connecteurs ont en commun

- **Un seul de chaque par entreprise.** Une fois déclaré, son bouton d'ajout disparaît. Une
  seconde déclaration est refusée : « … de l’entreprise est déjà déclarée : modifiez-la, ou
  supprimez-la avant d’en déclarer une autre ».
- **Le compte de chacun, jamais un accès à toutes les boîtes.** Microsoft 365 n'utilise que des
  permissions déléguées, Google Workspace aucune délégation à l'échelle du domaine, et la
  messagerie standard le mot de passe de chacun. Le fournisseur fait lui-même respecter les
  droits de la personne servie, quoi que fasse le modèle.
- **L'écriture se permet ou non.** La case « Permettre l’envoi d’e-mails et la création de
  rendez-vous, chacun validé » ajoute les outils d'envoi et de création de rendez-vous. Sans
  elle, la carte dit « Lecture seule : ni envoi d’e-mails ni création de rendez-vous ». Avec
  elle : « Envoi d’e-mails et création de rendez-vous permis, chacun validé ».
- **Chaque envoi est validé.** Un e-mail ou un rendez-vous n'est jamais envoyé sans
  validation, quel que soit le niveau d'autonomie de l'entreprise. Aucune règle d'outil ne
  retire cette validation ; une règle peut seulement désactiver l'outil, changer son risque ou
  les permissions qu'il exige. La personne qui valide voit les destinataires d'abord, puis
  l'objet et le texte, et l'envoi part exactement tel que validé.
- **« Vérifier la déclaration »** ne joint ni Microsoft, ni Google, ni les serveurs de
  messagerie : elle vérifie la déclaration et liste les outils, dont vous réglez ensuite les
  règles comme pour tout connecteur (voir
  [Connecteurs](connecteurs.md#tester-un-connecteur-et-régler-ses-outils)).
- **La carte compte les comptes reliés**, jamais qui les a reliés.

Les outils de chacun :

| Connecteur          | Lecture                                                                | Écriture (si permise)                                                                       |
| ------------------- | ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| Microsoft 365       | `m365_mail_search`, `m365_mail_read`, `m365_calendar_events`           | `m365_mail_send`, `m365_calendar_event_create`                                              |
| Google Workspace    | `google_gmail_search`, `google_gmail_read`, `google_calendar_events`   | `google_gmail_send`, `google_calendar_event_create`                                         |
| Messagerie standard | `mail_search`, `mail_read`, et `mail_calendar_events` si un agenda est déclaré | `mail_send`, et `mail_calendar_event_create` si un agenda est déclaré               |

## Déclarer l'application Microsoft 365

Avant de commencer, inscrivez dans l'annuaire Microsoft Entra de l'entreprise une application
qui demande les **permissions déléguées** `Mail.Read`, `Calendars.Read` et `offline_access`,
et, si l'envoi est permis, `Mail.Send` et `Calendars.ReadWrite`. Ne lui donnez jamais de
permission d'application. Créez-lui un secret.

1. Dans « Connecteurs », cliquez sur « Déclarer l’application Microsoft 365 ».
2. Gardez ou changez le « Nom » (« Microsoft 365 » par défaut).
3. Remplissez « ID de l’annuaire (locataire) » et « ID de l’application (client) » : deux GUID.
4. Remplissez « Secret de l’application ».
5. Cochez au besoin « Permettre l’envoi d’e-mails et la création de rendez-vous, chacun
   validé ».
6. Cliquez sur « Déclarer l’application ».
7. Sur la carte, recopiez l'adresse de « Adresse de retour à inscrire dans l’application » dans
   les adresses de redirection de l'application, dans Microsoft Entra.

La carte montre l'annuaire, l'application, les outils `m365_…`, si le secret est enregistré
et combien de comptes sont reliés. « Modifier » change le nom, le secret (laissé vide, il est
conservé) et l'écriture ; l'annuaire et l'application ne changent pas. Le secret se remplace
mais ne se retire pas. Il est chiffré sur le serveur et jamais réaffiché.

## Déclarer le client Google Workspace

Avant de commencer, dans le projet Google Cloud de l'entreprise :

- activez les API Gmail et Google Calendar ;
- réglez l'écran de consentement OAuth sur le type « Interne » (les comptes Workspace de
  l'entreprise seulement), et déclarez dans « Accès aux données » les champs d'application
  `gmail.readonly` et `calendar.readonly`, et, si l'envoi est permis, `gmail.send` et
  `calendar.events` ;
- créez un client OAuth de type « Application Web ».

N'utilisez jamais la délégation à l'échelle du domaine.

1. Dans « Connecteurs », cliquez sur « Déclarer le client Google Workspace ».
2. Gardez ou changez le « Nom » (« Google Workspace » par défaut).
3. Remplissez « ID client OAuth », tel que Google Cloud le montre, terminé par
   `.apps.googleusercontent.com`.
4. Remplissez « Code secret du client ».
5. Cochez au besoin « Permettre l’envoi d’e-mails et la création de rendez-vous, chacun
   validé ».
6. Cliquez sur « Déclarer le client ».
7. Sur la carte, recopiez l'adresse de « URI de redirection autorisé à inscrire dans le
   client » dans le client OAuth, dans Google Cloud.

« Modifier » change le nom, le secret (laissé vide, il est conservé) et l'écriture ; l'ID
client ne change pas.

## Ce que chaque collaborateur fait ensuite : Microsoft 365 et Google

Chaque collaborateur qui détient `connector:use` ouvre « Mon compte », section « Comptes
reliés », et clique sur « Relier mon compte ». Son navigateur part chez Microsoft ou Google ;
il se connecte, accepte, puis revient. Voir [Mon compte](../utilisateur/mon-compte.md).

- **Le compte relié doit être le sien.** Chez Microsoft, son nom de connexion dans l'annuaire
  déclaré (ou une adresse dont l'annuaire a vérifié le domaine) doit être l'adresse de son
  compte dans la plateforme. Chez Google, ce doit être un compte Workspace dont le domaine est
  celui de cette adresse, et l'adresse elle-même. Le compte d'un collègue, ou un compte Google
  personnel, n'est jamais relié.
- **Écriture permise après coup.** Ceux qui ont relié leur compte avant que l'envoi soit permis
  le relient de nouveau pour l'accorder : « Mon compte » le leur propose avec « Relier de
  nouveau ». Jusque-là, un envoi validé leur dit de relier leur compte de nouveau, et rien ne
  part.
- Chacun retire sa liaison quand il veut (« Retirer la liaison »).

## Retirer l'écriture, désactiver ou supprimer Microsoft 365 et Google

- **Décocher l'écriture** retire les outils d'envoi et de création. Les accords donnés restent
  chez le fournisseur ; sans ces outils, rien n'est écrit.
- **« Désactiver »** retire tous les outils ; les liaisons restent, et « Mon compte » dit le
  connecteur indisponible.
- **« Supprimer »** emporte le secret et tous les comptes reliés. La confirmation dit ce qui
  reste à faire :
  - Google : la plateforme demande à Google de révoquer les accords de chacun ;
  - Microsoft : les accords restent chez Microsoft, à retirer dans Microsoft Entra.

## Déclarer la messagerie standard

La messagerie standard sert aux entreprises dont la messagerie est chez un hébergeur qui parle
les protocoles standards. Sa déclaration ne contient **aucun secret** : chacun s'y connecte
avec son propre identifiant et son propre mot de passe.

1. Dans « Connecteurs », cliquez sur « Déclarer la messagerie standard ».
2. Gardez ou changez le « Nom » (« Messagerie de l’entreprise » par défaut).
3. Remplissez « Serveur IMAP (TLS dès la connexion) », par exemple `imap.entreprise.fr`, et
   « Port IMAP » (993 par défaut).
4. Remplissez « Serveur SMTP », choisissez la « Sécurité SMTP » et vérifiez le « Port SMTP » :
   - « TLS dès la connexion » : port 465 par défaut ;
   - « STARTTLS exigé » : port 587 par défaut.

   Changer la sécurité change le port, sauf si vous en aviez saisi un autre.

5. Si l'entreprise a un agenda CalDAV, remplissez « Agenda CalDAV (facultatif, adresse en
   https://) ».
6. Cochez au besoin « Permettre l’envoi d’e-mails et la création de rendez-vous, chacun
   validé ».
7. Cliquez sur « Déclarer la messagerie ».

La carte montre les serveurs et leur sécurité, l'agenda (« Aucun agenda déclaré » sinon), les
outils `mail_…`, l'écriture et combien de comptes sont reliés.

Les règles :

- Les connexions sont toujours chiffrées. IMAP se joint en TLS dès la connexion (STARTTLS sur
  le port 143 n'est pas proposé). Un serveur SMTP en clair qui n'offre pas STARTTLS est
  refusé, avant qu'aucun identifiant ne parte.
- L'agenda ne se joint qu'en `https://`, même là où l'exploitant autorise le réseau privé.
- Chaque serveur est vérifié contre les règles du réseau à la déclaration, à chaque
  changement et à chaque démarrage : une adresse privée est refusée, sauf si l'exploitant
  autorise le réseau privé.

## Ce que chaque collaborateur fait ensuite : messagerie standard

Dans « Mon compte », la section qui porte le nom de la messagerie demande l'« Identifiant de
messagerie » et le « Mot de passe de messagerie » (souvent un mot de passe d'application de
l'hébergeur), puis « Relier mon compte ». Voir [Mon compte](../utilisateur/mon-compte.md).

- La plateforme se connecte avec eux au serveur IMAP, puis au serveur SMTP, puis à l'agenda
  s'il est déclaré, où elle doit trouver un agenda de rendez-vous. Des identifiants refusés ne
  sont jamais gardés.
- Le mot de passe est chiffré pour cette seule personne, jamais montré, exporté ni écrit dans
  un journal. Il n'est envoyé qu'aux hôtes où il a été vérifié.
- Chaque personne a dix essais par heure, acceptés ou non.
- Rien ne prouve qu'une boîte est celle de la personne (il n'y a pas d'OAuth). Le journal
  d'audit dit, pour chaque liaison, si l'identifiant est l'adresse du compte de la personne,
  sans jamais citer l'identifiant : vous repérez ainsi un compte relié sous un autre nom.
- Un compte dont le mot de passe est refusé plus tard par un serveur (mot de passe changé
  chez l'hébergeur) est retiré ; la personne le relie de nouveau.

## Modifier la messagerie standard : quand un serveur change d'hôte

Cliquez sur « Modifier » sur sa carte, changez ce qu'il faut, puis « Enregistrer ». Seuls les
champs changés sont envoyés, et le journal d'audit garde chaque serveur changé, avant et après.

Un mot de passe ne suit jamais la messagerie vers un hôte où la personne ne s'est pas
connectée. C'est pourquoi :

- **changer l'hôte** du serveur IMAP, du serveur SMTP ou de l'agenda, **ajouter ou retirer
  l'agenda**, retire tous les comptes reliés ;
- changer seulement un port ou la sécurité SMTP les garde.

Si des comptes sont reliés, la plateforme demande d'abord votre accord : « Les serveurs où
partent les mots de passe changent : les N compte(s) relié(s) sont retirés, et chacun relie le
sien de nouveau dans « Mon compte ». Continuer ? » Elle ne retire jamais plus de comptes que
le nombre que vous avez accepté. Si d'autres comptes ont été reliés entre la question et votre
réponse, le changement est refusé de nouveau : cliquez encore sur « Enregistrer » pour être
interrogé avec le nouveau nombre. Le journal d'audit compte les comptes retirés.

La messagerie standard n'a ni adresse unique ni jeton : « La messagerie standard n’a pas de
jeton : chacun s’y connecte avec son propre compte ».

## Supprimer la messagerie standard

« Supprimer » demande : « Supprimer la messagerie « … » et les N compte(s) que les
collaborateurs y ont relié(s), avec leurs mots de passe chiffrés ? » Le journal d'audit garde
les serveurs qui partent.

## Bon à savoir

- Lire un e-mail sur la messagerie standard ne le marque pas comme lu.
- Un e-mail envoyé par la messagerie standard n'est copié dans les messages envoyés de la
  personne que si le serveur le fait lui-même. Chez Microsoft et Google, il est gardé dans ses
  éléments envoyés.
- Les invitations d'un rendez-vous créé dans l'agenda CalDAV sont envoyées par le serveur
  d'agenda lui-même ; un serveur qui ne le fait pas est signalé avant que rien ne soit créé.
- Si l'exploitant fait passer les connexions par un mandataire et que celui-ci refuse les
  ports de messagerie, les serveurs sont injoignables, et le refus est dit.
- Le nombre de comptes que cite la question de suppression est celui de la liste chargée à
  l'ouverture de l'onglet ; la suppression emporte tous les comptes reliés, quel que soit ce
  nombre.

## Voir aussi

- [Connecteurs](connecteurs.md) : vue d'ensemble, règles des outils, réseau.
- [Mon compte](../utilisateur/mon-compte.md) : relier son compte Microsoft 365, Google ou de
  messagerie.
- [Validations](../utilisateur/validations.md) : valider un e-mail ou un rendez-vous.
- [Circuit de validation](circuit-validation.md) : qui valide les actions de chacun.

## Références

- ADR-116 et ADR-118 (Microsoft 365 relié par chacun, écrans), ADR-117 (outils de lecture),
  ADR-119 et ADR-120 (envoi et rendez-vous sous validation, écrans), ADR-121 à ADR-124 (Google
  Workspace), ADR-194 (accords Google révoqués), ADR-205 (messagerie et agenda standards).
- `apps/web/components/admin/connectors/` (`microsoft365-form.tsx`, `microsoft365-details.tsx`,
  `google-workspace-form.tsx`, `google-workspace-details.tsx`, `mail-server-form.tsx`,
  `mail-server-details.tsx`).
- `crates/api/src/routes/admin/connector_applications.rs`, `crates/api/src/services/admin/`
  (`link_applications.rs`, `microsoft365.rs`, `google_workspace.rs`, `mail_server.rs`,
  `connectors.rs`), `crates/api/src/services/account_links/`,
  `crates/api/src/services/mail_accounts/`.
- `crates/connectors/src/microsoft365/`, `crates/connectors/src/google_workspace/`,
  `crates/connectors/src/standard_mail/`.
