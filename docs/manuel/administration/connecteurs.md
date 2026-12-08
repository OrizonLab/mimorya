# Connecteurs

L'onglet « Connecteurs » de l'administration rassemble ce que l'assistant peut atteindre hors
de la plateforme : serveurs MCP, API REST, boîtes e-mail et agendas des collaborateurs, ainsi
que les passerelles de conversation (Slack, Telegram, Teams). Chaque connecteur apporte des
outils que l'assistant appelle pendant une demande, toujours avec les droits de la personne servie et sous les validations de
l'entreprise. Cette page décrit l'onglet, le catalogue d'applications, les serveurs MCP et
leur autorisation OAuth, l'essai d'un connecteur, sa suppression, les règles du réseau et le
connecteur de démonstration.

## Qui y a accès

- L'onglet s'affiche pour qui détient la permission « Configurer les connecteurs »
  (`connector:manage`), une permission d'administration qui ne se délègue pas à l'assistant.
- Elle ne vaut que **sur toute l'entreprise**. Détenue sur une seule unité, elle n'ouvre
  rien : l'onglet n'apparaît pas, et l'API refuse (« Permission requise sur toute
  l’entreprise : connector:manage ») ; un rôle qui la contient ne s'attribue d'ailleurs que
  sur toute l'entreprise.
- Les outils des connecteurs que l'entreprise ajoute exigent toujours, de la personne servie,
  la permission « Utiliser les connecteurs » (`connector:use`), en plus de celles que vous
  associez à chaque outil.
- Les jetons et les secrets ne se conservent que si l'exploitant de la plateforme a configuré
  la clé maîtresse (`MIMORYA_MASTER_KEY`, voir [le guide d'installation](../../INSTALLATION.md)).
  Sans elle, les champs de jeton ne s'affichent pas, et ce qui en demande un est refusé : « Ce
  serveur ne peut pas conserver de clé : l’exploitant n’a pas configuré MIMORYA_MASTER_KEY ».

## Ce que montre l'onglet

De haut en bas :

- les boutons d'ajout : « Ajouter une application » (le catalogue), « Ajouter un serveur
  MCP », « Ajouter une API REST », puis « Déclarer
  l’application Microsoft 365 », « Déclarer le client Google Workspace » et « Déclarer la
  messagerie standard ». Ces trois derniers disparaissent une fois l'élément déclaré : il n'y
  en a qu'un de chaque par entreprise ;
- une carte par connecteur, avec son nom, son type, le badge « Démonstration » s'il sert des
  données fictives, et son état ;
- la section « Passerelles de conversation » (voir [Passerelles](passerelles.md)) ;
- la section « Types de connecteurs », qui décrit chaque type offert par la plateforme ;
- un rappel : « Les réponses des serveurs MCP et des API REST sont traitées comme des données
  non fiables : elles ne changent ni les permissions ni les règles de l’assistant. »

L'état d'un connecteur se lit sur son badge :

| Badge                    | Sens                                                                                                                       |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| « Non testé »            | Aucun démarrage depuis sa création, un changement d'adresse ou de jeton, ou sa réactivation.                               |
| « Opérationnel »         | Son dernier démarrage a réussi.                                                                                            |
| « En erreur »            | Son dernier démarrage a échoué ; la carte dit pourquoi (« Dernier démarrage : … »).                                        |
| « Désactivé »            | Il ne donne plus aucun outil aux demandes.                                                                                 |
| « Non vérifiée »         | API REST, Microsoft 365, Google Workspace ou messagerie standard dont la déclaration n'a pas encore été vérifiée.          |
| « Déclaration vérifiée » | Même cas, déclaration vérifiée : la plateforme n'a joint ni l'API, ni Microsoft, ni Google, ni les serveurs de messagerie. |

## Ajouter une application du catalogue

Le catalogue rassemble des applications courantes dont l'éditeur met lui-même à disposition un
serveur MCP : GitHub, GitLab, Jira et Confluence, Notion, Linear, Asana, monday.com,
Airtable, HubSpot, Brevo, Calendly, Klaviyo, Stripe, Qonto, Pennylane, Box, Dropbox,
Cloudflare et Zapier. L'exploitant de la plateforme peut y ajouter les siennes : elles
s'ajoutent de la même façon, et leur éditeur est celui que leur fiche nomme. En ajouter une
revient à ajouter son serveur MCP à la main, l'adresse, le préfixe et l'autorisation déjà
remplis.

1. Cliquez sur « Ajouter une application ». Le catalogue s'ouvre au-dessus des connecteurs.
2. Trouvez l'application : « Rechercher » lit son nom, son éditeur, son résumé et sa catégorie ;
   « Catégorie » n'en montre qu'une (gestion de projet, documentation et connaissances,
   relation client, paiement et finance, commerce en ligne, fichiers, développement,
   automatisation).
3. Lisez sa fiche : ce que l'assistant y atteint, comment elle s'autorise, et le lien
   « Documentation de l’éditeur ».
4. Cliquez sur « Ajouter » : la fiche dit, sous « À savoir », ce que l'entreprise doit avoir ou
   permettre chez l'éditeur (une offre, un rôle, un accord de son administrateur), puis ce
   qu'il faut saisir.
5. Cliquez sur « Confirmer l’ajout ».

Une application s'autorise de l'une de trois façons, que sa fiche dit :

| Sur la fiche                         | Ce que vous faites                                                                                                                                                                                       |
| ------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| « Rien à saisir »                    | Rien : la plateforme s'enregistre elle-même chez l'éditeur. Chaque personne relie ensuite son propre compte depuis [Mon compte](../utilisateur/mon-compte.md), avec ses propres accès.                   |
| « Un client à créer chez l’éditeur » | Créez d'abord un client chez l'éditeur, comme le dit la fiche, avec l'« Adresse de retour à donner à l’éditeur » qu'elle affiche ; saisissez son « Identifiant du client » et, s'il en a un, son secret. |
| « Un jeton à créer chez l’éditeur »  | Créez le jeton chez l'éditeur, comme le dit la fiche, et saisissez-le dans « Jeton ». Il sert à toute l'entreprise, avec les accès de qui l'a créé : limitez-le à ce dont l'assistant a besoin.          |

L'application ajoutée prend sa carte dans la liste des connecteurs, déclarée comme un serveur
MCP autorisé par OAuth (voir [plus bas](#autoriser-un-serveur-mcp-par-oauth)) ou avec son
jeton ; sa fiche porte alors « Ajoutée ». Une application ne s'ajoute qu'une fois : « Cette
application est déjà ajoutée : sa carte est dans la liste des connecteurs ». Supprimée, elle
s'ajoute de nouveau.

Si l'éditeur refuse que la plateforme s'enregistre chez lui, l'application reste ajoutée et la
fiche le dit : déclarez son OAuth depuis sa carte, avec un client créé chez l'éditeur. Ce que
vous saisissez est vérifié avant tout ajout : un jeton manquant (« Jeton requis : créez-le chez
l’éditeur, comme le décrit la fiche ») ou un champ qui ne correspond pas à l'application, et
rien n'est ajouté. Le jeton et le secret ne se conservent qu'avec la clé maîtresse ; ils ne
s'affichent plus ensuite, et ne figurent jamais dans le journal d'audit.

Sans clé maîtresse, le catalogue le dit en tête et aucune application ne s'ajoute : ni son
jeton, ni son secret, ni les autorisations que chacun donne ensuite ne se conserveraient.
Chacune porte « Clé maîtresse requise » au lieu du bouton « Ajouter ».

Une application ne s'ajoute pas non plus quand un connecteur de l'entreprise porte déjà son
nom ou son préfixe, par exemple un serveur MCP ajouté à la main : « Un connecteur porte déjà
ce nom » ou « Ce préfixe est déjà utilisé par un autre connecteur ». Rien n'est ajouté ;
supprimez d'abord ce connecteur pour ajouter l'application du catalogue.

## Ajouter un serveur MCP

Un serveur MCP (Model Context Protocol) expose des outils par le transport « Streamable
HTTP ».

1. Cliquez sur « Ajouter un serveur MCP ».
2. Remplissez « Nom » (2 à 80 caractères, unique parmi les connecteurs de l'entreprise).
3. Remplissez « Préfixe des outils (définitif) » : une minuscule, puis des minuscules ou des
   chiffres, 2 à 16 caractères au total. Les outils du serveur s'appelleront
   `mcp_<préfixe>_<outil>`. Le préfixe ne changera plus, et deux serveurs MCP ne peuvent pas
   porter le même.
4. Remplissez « Adresse du serveur (https) », par exemple `https://mcp.exemple.fr/mcp`.
5. Si le serveur attend un jeton fixe, saisissez-le dans « Jeton d’accès (facultatif) ». S'il
   s'autorise par OAuth, laissez ce champ vide : l'autorisation se déclare une fois le serveur
   ajouté (voir plus bas).
6. Facultatif : cliquez sur « Tester avant d’enregistrer ». La plateforme démarre le serveur
   avec l'adresse et le jeton saisis, puis liste ses outils : « Connexion réussie : N outil(s)
   exposé(s) (…). Rien n’est enregistré tant que le serveur n’est pas ajouté. »
7. Cliquez sur « Ajouter le serveur ».

Le serveur apparaît « Non testé ». Tant que vous ne les avez pas associés (voir la section
suivante), ses outils ne demandent que `connector:use` et ont le risque « Modification » : ils
attendent une validation humaine.

Le jeton est envoyé dans l'en-tête `Authorization: Bearer`. Il compte de 8 à 2 000 caractères :
lettres sans accent, chiffres et `- . _ ~ + /`, puis éventuellement des `=`. Il est chiffré sur
le serveur, jamais réaffiché, jamais écrit dans le journal d'audit, et masqué dans tout ce que
le serveur renvoie.

Un essai est inscrit au journal d'audit (adresse et issue, jamais le jeton). Essayé sans jeton,
un serveur qui annonce OAuth répond : « Serveur protégé par OAuth : il refuse les appels sans
une autorisation OAuth ». Ajoutez-le alors sans jeton, puis déclarez OAuth.

## Tester un connecteur et régler ses outils

1. Sur la carte, cliquez sur « Tester la connexion » (« Vérifier la déclaration » pour une API
   REST, Microsoft 365, Google Workspace ou la messagerie standard). La plateforme démarre une
   instance neuve, comme le ferait une demande, et enregistre l'état du connecteur.
2. En cas de succès, la carte liste chaque outil avec sa règle en vigueur :
   - une case à cocher, qui active ou désactive l'outil ;
   - son risque : « Lecture », « Brouillon », « Modification », « Impact externe » ou
     « Irréversible » ;
   - les permissions qu'il exige. « Utiliser les connecteurs » est toujours cochée et ne se
     retire pas. Seules les permissions que l'assistant peut détenir sont proposées, 10 au plus
     par outil ; celles du connecteur de démonstration ne le sont que dans une entreprise
     qui l'a, ou qui les nomme encore ;
   - pour un serveur MCP seulement, « Description lue par l’assistant (vide : celle du
     serveur) » : 1 000 caractères au plus, du texte visible, des retours à la ligne et des
     tabulations.
3. Cliquez sur « Enregistrer les règles des outils ».

Un outil sans règle demande une validation humaine (risque « Modification ») et la seule
permission d'utiliser les connecteurs. Les risques « Lecture » et « Brouillon » s'exécutent
sans validation, selon le niveau d'autonomie de l'entreprise (voir
[Circuit de validation](circuit-validation.md)) ; seuls l'envoi d'un e-mail et la création
d'un rendez-vous (Microsoft 365, Google Workspace, messagerie de l'entreprise) gardent
toujours leur validation, quel que soit le risque qu'une règle leur donne. Une description remplacée est ce que lit le
modèle pour choisir l'outil, toujours précédée du nom du serveur : elle ne change ni son
risque ni ses permissions. La description d'une opération d'API REST se change dans sa
déclaration, pas ici.

Pour une application ajoutée du catalogue, la plateforme lit aussi ce que son serveur
déclare de chaque outil et en propose le risque. Quand il diffère du risque choisi, la
proposition s'affiche sous le menu du risque : « Proposé : « Lecture », le serveur déclare
que cet outil ne fait que lire. », ou « Modification » pour un outil qui ajoute sans rien
supprimer, ou « Irréversible » pour un outil qui peut supprimer ou écraser des données. Un
outil dont le serveur ne dit rien n'a pas de proposition. Au-dessus des outils, la carte dit
combien de propositions diffèrent du risque choisi, et combien sont moins strictes : les
reprendre abaisserait une règle plus stricte. « Reprendre les risques proposés » les reporte
dans le formulaire ; rien ne s'applique avant « Enregistrer les règles des outils ».

Un serveur MCP ajouté à la main ne propose rien, même le même serveur : n'importe quel
serveur peut se dire en lecture seule. De même, une application du catalogue déplacée vers
une autre adresse par « Modifier », ou retirée du catalogue par l'exploitant, ne propose
plus rien.

Le formulaire des règles repart de chaque nouveau test. Après « Modifier », les résultats du
test précédent disparaissent : testez de nouveau avant de changer les règles.

## Modifier, désactiver ou supprimer un connecteur

- **« Modifier »** (serveur MCP) : le nom, l'adresse et le jeton. Le préfixe ne change pas. Un
  jeton laissé vide est conservé, sauf si l'adresse change : un jeton ne suit jamais le
  connecteur vers une autre adresse. Changer l'adresse d'un serveur déclaré avec OAuth retire
  sa déclaration OAuth et ses autorisations.
- **« Désactiver »** retire tous les outils du connecteur aux demandes ; **« Activer »** les
  rend. Le connecteur repasse alors « Non testé ».
- **« Supprimer »** n'existe que pour ce que l'administration a ajouté : serveurs MCP, API REST,
  application Microsoft 365, client Google Workspace et messagerie standard. La confirmation
  dit ce qui part avec lui : son jeton ou son secret, sa déclaration OAuth et ses
  autorisations, les comptes que les collaborateurs y ont reliés. Le connecteur de
  démonstration et les serveurs réglés par l'exploitant ne se suppriment pas ici :
  désactivez-les.

Chaque ajout, modification, test et suppression est inscrit au
[journal d'audit](journal-audit.md), sans jeton ni secret. Seules les règles d'outils qui
changent y figurent.

## Autoriser un serveur MCP par OAuth

Beaucoup de serveurs MCP n'acceptent qu'un jeton obtenu par OAuth. La plateforme le demande
elle-même au serveur d'autorisation du serveur MCP, une fois que vous avez déclaré OAuth sur
sa carte. OAuth remplace alors le jeton saisi.

### Déclarer OAuth

1. Sur la carte du serveur, cliquez sur « Déclarer OAuth ».
2. Si la clé maîtresse est configurée, choisissez le « Client » :
   - « La plateforme s’enregistre elle-même auprès du serveur d’autorisation », si ce serveur
     le permet sans jeton d'enregistrement ;
   - « Client enregistré à la main » : enregistrez d'abord la plateforme comme client chez le
     serveur d'autorisation, avec l'adresse de retour que le formulaire affiche.

   Sans clé maîtresse, ce choix n'apparaît pas, ni le champ du secret, et le serveur ne pourra
   pas être autorisé : les jetons obtenus doivent être chiffrés.

3. Choisissez « Qui autorise ce serveur » :
   - « L’entreprise, une fois pour toutes les demandes » ;
   - « Chaque personne, pour elle-même, dans « Mon compte » ».
4. Si chaque personne l'autorise, cochez au besoin « Vérifier le compte de chacun (OpenID
   Connect) » (voir plus bas).
5. Pour un client enregistré à la main, remplissez « Identifiant du client » et, s'il en a un,
   « Secret du client (vide : client public) ».
6. Ne remplissez « Émetteur du serveur d’autorisation (facultatif) » que si le serveur MCP en
   annonce plusieurs, ou aucun : la plateforme le trouve d'elle-même à partir du serveur MCP.
7. Remplissez au besoin « Portées demandées, séparées par des espaces (vide : celles du
   serveur) » : 20 portées au plus, de 200 caractères au plus chacune.
8. Cliquez sur « Déclarer ».

La plateforme interroge alors le serveur MCP pour trouver son serveur d'autorisation, vérifie
qu'il offre ce qu'exige la spécification, et s'y enregistre si vous l'avez demandé. Un refus
dit pourquoi, et rien n'est gardé. La carte montre ensuite le serveur d'autorisation, le
client (« enregistré par la plateforme », « secret enregistré » ou « client public », et la
date d'échéance d'un secret accordé à la plateforme) et les portées. Un jeton saisi
auparavant est retiré : « Le jeton enregistré est retiré : OAuth le remplace. »

### Autoriser le serveur pour l'entreprise

1. Sur la carte, cliquez sur « Autoriser ».
2. Le navigateur part vers le serveur d'autorisation. Connectez-vous et acceptez.
3. Le navigateur revient sur l'onglet « Connecteurs », qui affiche « Serveur MCP autorisé :
   ses jetons sont gardés chiffrés. », ou « L’autorisation du serveur MCP n’a pas abouti. Sa
   raison est inscrite au journal d’audit. »

La carte passe à « Autorisé », avec la date, l'échéance du jeton et son renouvellement. Toutes
les demandes de l'entreprise utilisent ensuite ce même accord : elles agissent sous le compte
qui a autorisé. Autorisez donc de préférence avec un compte de service. Tant que le serveur
n'est pas autorisé, la carte affiche « Non autorisé » : « Les demandes n’ont pas les outils de ce
serveur tant qu’il n’est pas autorisé. » Un serveur désactivé peut être autorisé pour
l'entreprise, mais aucune demande n'a ses outils tant qu'il l'est.

La plateforme renouvelle le jeton avant son échéance quand le serveur le permet. Un échec
s'affiche sur la carte (« Dernier renouvellement échoué : … ») ; si le serveur d'autorisation
n'accepte plus l'accord, l'autorisation est retirée et le serveur est à autoriser de nouveau.

### Faire autoriser le serveur par chaque personne

Choisissez ce mode quand le serveur ne doit montrer à chacun que ce que son propre compte
voit. La carte affiche alors « Chaque personne l’autorise » et combien de personnes l'ont
fait, jamais lesquelles.

- Chaque personne qui détient `connector:use` autorise le serveur pour elle-même dans « Mon
  compte », section « Serveurs que vous autorisez » (voir
  [Mon compte](../utilisateur/mon-compte.md)). Tant que le serveur est désactivé, personne ne
  l'autorise pour soi : « Mon compte » ne le propose plus, ou le montre sans bouton
  « Autoriser », et l'API refuse (« Ce serveur est désactivé »).
- Chaque demande utilise l'autorisation de la personne qu'elle sert, jamais celle d'une autre
  ni celle de l'entreprise. Sans elle, le serveur est indisponible pour cette demande, et la
  conversation invite la personne à l'autoriser.
- « Tester la connexion » utilise votre propre autorisation : autorisez d'abord le serveur pour
  vous dans « Mon compte ». Sinon le test est refusé : « Chaque personne autorise ce serveur
  pour elle-même : autorisez-le d’abord dans « Mon compte », le test se fait avec votre
  autorisation ». Ce test ne change pas l'état du connecteur que voient les autres
  administrateurs.
- Avec « Vérifier le compte de chacun (OpenID Connect) », le serveur d'autorisation doit être
  un fournisseur OpenID Connect et prouver l'adresse du compte qui autorise. Cette adresse doit
  être celle du compte de la personne dans la plateforme : une autorisation donnée avec le
  compte d'une autre adresse est refusée. Les portées `openid`, `email` et `profile` sont
  demandées en plus. La carte porte alors le badge « Compte vérifié ». Un serveur
  d'autorisation qui ne se déclare pas fournisseur OpenID Connect fait refuser la
  déclaration.

### Changer qui autorise, déclarer de nouveau, retirer

- « Faire autoriser par l’entreprise » ou « Faire autoriser par chaque personne » change le
  mode sur place. Toutes les autorisations données jusque-là sont retirées, ce que la
  confirmation détaille. Revenir à l'entreprise retire aussi la vérification du compte de
  chacun.
- « Modifier la déclaration » rouvre le formulaire. Déclarer de nouveau remplace tout, secret
  compris, et retire les autorisations données sous la déclaration précédente ; la
  confirmation le dit avant l'envoi. Si un autre administrateur a changé la déclaration, ou si
  quelqu'un a autorisé le serveur depuis l'ouverture du formulaire, l'envoi est refusé :
  « La déclaration OAuth de ce serveur a changé depuis l’ouverture de ce formulaire :
  fermez-le et rouvrez-le ».
- « Retirer l’autorisation » retire l'autorisation de l'entreprise.
- « Retirer OAuth » retire la déclaration, le secret du client et toutes les autorisations.
- Une déclaration que la plateforme ne sait plus lire porte le badge « OAuth illisible » :
  cliquez sur « Retirer la déclaration OAuth », puis déclarez-la de nouveau.

### Révocation des jetons

Quand la plateforme laisse des jetons (autorisation retirée, déclaration retirée ou refaite,
mode changé, adresse changée, connecteur supprimé, compte d'une personne désactivé), elle
demande au serveur d'autorisation de les révoquer, s'il annonce un point de révocation.
Sinon, la carte le dit : « Aucun point de révocation n’est connu pour ce serveur
d’autorisation : quand la plateforme laisse ses jetons, retirez aussi l’accord chez lui. »
L'issue de chaque révocation se lit au [journal d'audit](journal-audit.md).

Un client que la plateforme a enregistré elle-même reste chez le serveur d'autorisation quand
la déclaration est retirée ou remplacée : « Le client que la plateforme avait enregistré reste
chez le serveur d’autorisation : retirez-le chez lui. » Le secret de ce client n'est pas
renouvelé : à son échéance, le renouvellement des jetons échoue et l'autorisation est retirée ;
déclarez alors OAuth de nouveau.

## Le réseau : ce qu'un connecteur peut joindre

Ces règles valent pour les serveurs MCP et les API REST. La messagerie standard a les siennes,
décrites dans [Messagerie et agendas](connecteurs-messagerie.md).

- **Par défaut**, seules les adresses publiques en `https://` sont acceptées. Le formulaire le
  rappelle : « Seules les adresses publiques en https sont acceptées. »
- Les noms sont résolus au moment de chaque connexion, et seules leurs adresses publiques
  sont utilisées : un nom ne peut pas mener au réseau interne de l'exploitant. Une adresse
  privée écrite en clair est refusée : « Adresse d’un réseau privé : refusée sur ce serveur ».
- Aucune redirection n'est suivie.
- Une adresse ne contient ni identifiants, ni paramètres, ni fragment : « L’adresse ne
  contient ni identifiants, ni paramètres, ni fragment : utilisez le jeton ».
- **L'exploitant** peut autoriser le réseau privé et le `http://` en clair, pour une
  installation interne. Le formulaire dit alors : « Ce déploiement autorise les serveurs de
  son réseau privé. »
- **Le mandataire de l'exploitant** : l'exploitant peut faire passer par un mandataire HTTP
  tout ce que les entreprises connectent (serveurs MCP, API REST, comptes reliés, passerelles,
  fournisseurs d'identité, serveurs de messagerie), sauf les hôtes qu'il exempte. Il ne le
  peut qu'en autorisant le réseau privé : c'est alors le mandataire qui résout les noms et
  décide de ce qui est joint.
- Les serveurs MCP lancés comme processus sur la machine de l'exploitant ne se déclarent que
  par lui. Sur leur carte, seuls le test et l'activation changent ici.
- Les règles sont vérifiées de nouveau à chaque démarrage : l'exploitant peut les avoir
  resserrées depuis l'ajout.

Ces réglages se font côté serveur (`MIMORYA_MCP_ALLOW_PRIVATE_NETWORK`,
`MIMORYA_OUTBOUND_PROXY`, `MIMORYA_OUTBOUND_NO_PROXY`) et sont réglés par l'exploitant de la
plateforme (voir [le guide d'installation](../../INSTALLATION.md)).

Messages fréquents quand un serveur ne répond pas :

- « Adresse refusée : elle ne mène pas à un serveur public » ;
- « Serveur injoignable à cette adresse » ;
- « Accès refusé par le serveur : jeton manquant ou invalide » ;
- « Le serveur n’a pas répondu à temps ».

## Le connecteur de démonstration

L'entreprise de démonstration « Néo Maintenance » a un connecteur « Interventions
(démonstration) », marqué du badge « Démonstration ». Il sert des données **fictives**, gardées
en mémoire : comptes rendus d'intervention et planning d'une PME inventée. Il n'existe pas
dans une entreprise réelle.

Ses outils, et les permissions que chacun exige :

| Outil                  | Rôle                                                          | Risque           | Permissions                             |
| ---------------------- | ------------------------------------------------------------- | ---------------- | --------------------------------------- |
| `interventions_search` | Recherche d'interventions sur une période                     | « Lecture »      | `intervention:read`                     |
| `interventions_get`    | Détail d'une intervention                                     | « Lecture »      | `intervention:read`                     |
| `team_availability`    | Créneaux libres et occupés des techniciens (31 jours au plus) | « Lecture »      | `planning:read`                         |
| `planning_propose`     | Proposition de planning, sans effet sur les agendas           | « Brouillon »    | `planning:propose`, `intervention:read` |
| `planning_apply`       | Application d'une proposition aux agendas, après validation   | « Modification » | `planning:apply`                        |

Chaque intervention est vérifiée contre le périmètre de la personne servie : une intervention
hors de ce périmètre n'est jamais montrée, ni même signalée. Sur sa carte, vous pouvez tester
ce connecteur, le désactiver ou le réactiver ; il ne se modifie ni ne se supprime.

## Bon à savoir

- Deux démarrages demandés par l'administration (tests et essais) au plus sont en cours à la
  fois dans une entreprise. Au-delà : « Deux démarrages de connecteur sont déjà en cours dans
  votre entreprise : réessayez quand l’un d’eux aura fini. »
- Un connecteur en panne n'est indisponible que lui : les demandes continuent sans ses outils.
  Après un démarrage échoué, elles s'en passent pendant une minute au lieu de le réessayer
  chacune ; un test réussi le fait réessayer aussitôt. La conversation signale les connecteurs
  indisponibles (voir [Conversations](../utilisateur/conversations.md)).
- Un connecteur démarre en arrière-plan. Une personne qui attend la réponse de son tour ne
  l'attend que quelques secondes (cinq par défaut, durée réglée par l'exploitant), puis
  l'assistant répond sans lui ; le connecteur sert aux tours suivants.
- Un serveur MCP qui déclare plus de 200 outils ne démarre pas : « Le serveur déclare plus de
  200 outils ».
- Si le service de décision de l'entreprise lit les contenus externes (usage « Instructions
  cachées dans les contenus externes », voir [Modèle d'IA](modele-ia.md)), un résultat d'outil
  qui contient des instructions destinées à l'IA est signalé, et chaque action suivante de la
  demande attend une validation.

## Voir aussi

- [API REST](connecteurs-api-rest.md) : décrire une API opération par opération, importer une
  description OpenAPI.
- [Messagerie et agendas](connecteurs-messagerie.md) : Microsoft 365, Google Workspace,
  messagerie standard.
- [Passerelles de conversation](passerelles.md) : Slack, Telegram, Teams.
- [Circuit de validation](circuit-validation.md) : niveaux d'autonomie et validations.
- [Rôles](roles.md) : qui détient `connector:manage` et `connector:use`.
- [Mon compte](../utilisateur/mon-compte.md) : serveurs que chacun autorise pour soi.

## Références

- ADR-025 (serveurs MCP ajoutés par les entreprises), ADR-026 (format du jeton), ADR-048
  (connecteurs indisponibles signalés), ADR-049 et ADR-177 (démarrage partagé, en
  arrière-plan), ADR-050 (essai avant enregistrement), ADR-055 (démarrages bornés), ADR-057
  (description remplaçable), ADR-162 (mandataire de l'exploitant), ADR-171 (OAuth de
  l'entreprise), ADR-172 (révocation), ADR-173 (client enregistré par la plateforme), ADR-174
  (autorisation par personne), ADR-175 (identité vérifiée par OpenID Connect), ADR-176
  (déclaration périmée refusée), ADR-213 (service de décision), ADR-248 (catalogue
  d'applications), ADR-249 (applications de l'exploitant), ADR-250 (risques que déclare le
  serveur d'une application, proposés).
- `apps/web/components/admin/connectors/` (`connectors-tab.tsx`, `connector-catalog.tsx`,
  `catalog-application.tsx`, `catalog-addition-form.tsx`, `connector-card.tsx`,
  `mcp-form.tsx`, `tool-policies.tsx`, `mcp-oauth-section.tsx`, `mcp-oauth-form.tsx`,
  `mcp-oauth-holder.tsx`).
- `crates/api/src/routes/admin/connectors.rs`, `crates/api/src/routes/admin/connector_oauth.rs`,
  `crates/api/src/routes/admin/connector_catalog.rs`, `crates/api/src/services/admin/connector_catalog.rs`,
  `crates/api/src/services/admin/` (`connectors.rs`, `added_connectors.rs`,
  `connector_test.rs`, `connector_trial.rs`, `connector_rules.rs`, `connector_oauth.rs`,
  `connector_authorization/`), `crates/api/src/services/connectors/`,
  `crates/api/src/services/operator_applications/` (applications de l'exploitant).
- `crates/connectors/src/catalog/` (applications du catalogue, `connectors.json`),
  `crates/connectors/src/outbound/` (réseau, mandataire, jeton, préfixe),
  `crates/connectors/src/mcp/` (dont `annotations.rs`, risque que déclare un serveur),
  `crates/connectors/src/demo_interventions/`.
