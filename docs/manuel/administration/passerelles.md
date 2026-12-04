# Passerelles de conversation

La section « Passerelles de conversation » de l'onglet « Connecteurs » permet aux
collaborateurs de converser avec l'assistant depuis Slack, Telegram ou Microsoft Teams.
L'entreprise y déclare son application Slack, son bot Telegram et son bot Teams, un de chaque
au plus. Une passerelle n'apporte aucun outil à l'assistant : c'est un autre endroit où lui
parler, avec les mêmes droits et les mêmes validations que dans l'application. Cette page dit
ce que l'administrateur fait dans la plateforme et chez chaque service.

## Qui y a accès

- Déclarer, modifier, vérifier ou supprimer une passerelle demande « Configurer les
  connecteurs » (`connector:manage`) sur toute l'entreprise.
- Relier son compte Slack, Telegram ou Teams, puis converser par lui, demande « Converser avec
  l’assistant » (`agent:use`).
- Les jetons et secrets des passerelles ne se conservent que si l'exploitant a configuré la clé
  maîtresse (voir [le guide d'installation](../../INSTALLATION.md)).
- Slack, Telegram et Microsoft envoient les messages à une adresse de la plateforme, que montre
  la carte de chaque passerelle : elle doit être joignable depuis Internet. Telegram exige en
  plus une adresse publique en HTTPS.

## Ce que les trois passerelles ont en commun

- **Un essai avant tout enregistrement.** Le jeton ou le secret saisi est essayé auprès du
  service. Un refus ne garde rien.
- **Des secrets jamais réaffichés.** Jetons et secrets sont chiffrés sur le serveur et jamais
  écrits dans le journal d'audit. À la modification, un champ laissé vide conserve la valeur
  enregistrée.
- **Une carte par passerelle**, avec son nom, le service, l'état « Active » ou « Désactivée »,
  la date de sa dernière modification (« Modifiée le … ») et le nombre de comptes que les
  collaborateurs y ont reliés. Ses boutons : « Modifier », « Désactiver » ou « Activer », et
  « Supprimer ».
- **Désactivée**, la passerelle ignore les messages et les boutons pressés qu'elle reçoit et
  n'écrit plus rien ; « Mon compte » la dit indisponible, et chacun peut encore y retirer sa
  liaison. Les comptes reliés restent enregistrés jusque-là, et les fils où se tenaient les
  conversations, avec l'identifiant de chacun chez le service, jusqu'à la suppression de leur
  conversation : le [registre des traitements](registre-traitements.md) les note, avec leur
  nombre.
- **Supprimée**, elle emporte ses secrets, tous les comptes reliés et les fils de ses
  conversations ; la confirmation compte les comptes reliés.
- **Les validations.** Une personne reliée valide ou refuse, dans le service, ses propres
  actions sans effet hors de l'entreprise et réversibles, leurs paramètres exacts sous les
  yeux. Les autres se valident dans l'application : une action à « Impact externe » ou
  « Irréversible » s'y valide tant que son risque reste tel. Attention, abaisser ce risque
  par une règle d'outil ne déplace pas seulement la validation : à « Lecture » ou
  « Brouillon », l'outil s'exécute sans validation ; à « Modification », la validation reste
  exigée au niveau d'autonomie par défaut. Seuls l'envoi d'un e-mail et la création d'un
  rendez-vous au nom de la personne gardent toujours leur validation, quel que soit le
  risque qu'une règle leur donne.
- **Les responsables.** Un responsable relié, ou la personne qui le remplace, y est prévenu des
  demandes qui attendent sa validation, et les valide de même.

Ce que vit chaque collaborateur est décrit dans
[Messageries instantanées](../utilisateur/messageries-instantanees.md).

## Déclarer l'application Slack

### Chez Slack, avant la déclaration

1. Sur api.slack.com, créez l'application de l'entreprise et installez-la dans son espace de
   travail.
2. Donnez au bot les permissions `chat:write`, `im:history`, `im:read`, `users:read` et
   `users:read.email`, rien d'autre.
3. Dans « App Home », ouvrez l'onglet « Messages », pour que chacun puisse écrire à
   l'application.
4. Relevez le « Bot User OAuth Token » de l'application (il commence par `xoxb-`) et son
   « Signing Secret ».

### Dans la plateforme

1. Dans « Connecteurs », section « Passerelles de conversation », cliquez sur « Déclarer
   l’application Slack ».
2. Gardez ou changez le « Nom » (« Slack » par défaut).
3. Collez le jeton dans « Jeton du bot » et le secret dans « Secret de signature ».
4. Cliquez sur « Déclarer l’application ».

Le jeton est essayé auprès de Slack, qui dit son espace de travail, son bot et ses
permissions. S'il en manque une, la déclaration est refusée : « Il manque à l’application
Slack la permission … : ajoutez-la dans « OAuth & Permissions », réinstallez l’application,
puis donnez son jeton du bot ».

### Chez Slack, après la déclaration

La carte affiche « Adresse à donner à Slack, pour les événements (« Event Subscriptions »)
comme pour les boutons de validation (« Interactivity & Shortcuts ») : … ».

1. Dans « Event Subscriptions », donnez cette adresse et abonnez le bot à l'événement
   `message.im`.
2. Dans « Interactivity & Shortcuts », donnez la même adresse.

### La carte de l'application Slack

Elle montre l'espace de travail, le bot, si le jeton et le secret sont enregistrés, le nombre
de comptes reliés, l'adresse à donner à Slack, les permissions et l'événement demandés, puis
l'état des permissions du jeton :

- « Toutes les permissions demandées sont accordées (vérifié le …). » ;
- « Permissions manquantes : … » : sans elles, la passerelle ne peut pas répondre.
  Ajoutez-les dans « OAuth & Permissions », réinstallez l'application, puis vérifiez de
  nouveau ;
- « Permissions en plus de celles demandées : … » : la plateforme n'en a pas besoin ;
  retirez-les si rien d'autre ne s'en sert ;
- « Permissions du jeton non vérifiées » : Slack ne les a pas dites.

« Vérifier auprès de Slack » interroge Slack de nouveau avec le jeton enregistré et met la
carte à jour. Cette vérification ne refuse rien et ne modifie pas la passerelle ; elle est
inscrite au journal d'audit.

« Modifier » change le nom, le jeton et le secret de signature. Un nouveau jeton doit être celui
d'une application du même espace de travail, puisque les comptes reliés sont ceux de cet
espace. Sinon, supprimez la passerelle pour en déclarer une autre.

### Comment chacun relie son compte Slack

La personne écrit à l'application dans Slack. L'application lui envoie un lien, à ouvrir dans
sa session de la plateforme, où elle confirme. Slack prouve l'adresse de son compte, qui doit
être celle de son compte dans la plateforme. Elle converse ensuite avec l'assistant dans ses
messages directs à l'application.

## Déclarer le bot Telegram

### Dans Telegram, avant la déclaration

Créez le bot de l'entreprise avec `@BotFather` (commande `/newbot`) ; il vous donne son jeton.
Gardez ce jeton secret : qui le détient contrôle le bot.

### Dans la plateforme

1. Dans « Passerelles de conversation », cliquez sur « Déclarer le bot Telegram ».
2. Gardez ou changez le « Nom » (« Telegram » par défaut).
3. Collez le jeton dans « Jeton du bot ».
4. Cliquez sur « Déclarer le bot ».

Le jeton est essayé auprès de Telegram. La plateforme dit ensuite elle-même à Telegram où
envoyer les messages du bot, avec un secret qu'elle seule connaît. **Rien n'est à régler dans
Telegram.** Si Telegram refuse l'adresse (non publique ou non HTTPS), rien n'est gardé.

La carte montre le bot (`@nom` et identifiant), si le jeton et le secret de réception sont
enregistrés, le nombre de comptes reliés, et l'adresse : « Telegram envoie les messages du bot
à …, adresse que la plateforme lui a donnée avec son secret : rien n’est à régler dans
Telegram. »

« Modifier » change le nom et le jeton. Un nouveau jeton doit être celui du même bot. À la
suppression, la plateforme demande à Telegram de ne plus envoyer les messages du bot nulle
part.

### Comment chacun relie son compte Telegram

Telegram ne prouve aucune adresse : la liaison part donc de la session de la personne. Dans
« Mon compte », elle demande un lien qui ouvre le bot dans Telegram. Le bot lui dit à quel
compte de la plateforme il relierait le sien ; elle accepte en répondant `/oui`, puis confirme
dans l'application. Elle écrit ensuite au bot dans sa conversation privée avec lui.

## Déclarer le bot Teams

### Chez Microsoft, avant la déclaration

1. Créez un bot Azure (« Azure Bot ») pour un seul locataire, dans l'annuaire Microsoft Entra
   des collaborateurs.
2. Relevez l'ID de son application (« Microsoft App ID ») et l'ID de l'annuaire.
3. Créez un secret client dans « Certificats et secrets » de son application.

### Dans la plateforme

1. Dans « Passerelles de conversation », cliquez sur « Déclarer le bot Teams ».
2. Gardez ou changez le « Nom » (« Teams » par défaut).
3. Remplissez « ID d’application (Microsoft App ID) » et « ID de l’annuaire (locataire
   Microsoft Entra) » : deux GUID.
4. Remplissez « Secret client » : de 16 à 256 caractères, sans espace.
5. Cliquez sur « Déclarer le bot ».

Le secret est essayé auprès de Microsoft Entra avant d'être gardé.

### Chez Microsoft, après la déclaration

La carte affiche « Point de terminaison de messagerie, à saisir dans le bot Azure
(« Configuration ») : … ».

1. Dans le bot Azure, section « Configuration », saisissez ce point de terminaison de
   messagerie.
2. Activez le canal Microsoft Teams du bot.
3. Publiez l'application du bot dans Teams pour l'entreprise.

« Modifier » change le nom et le secret client, qui doit être celui de la même application.
L'application et l'annuaire ne changent jamais : les comptes reliés sont ceux de cet annuaire.
Un autre bot est une autre passerelle.

### Comment chacun relie son compte Teams

La personne écrit au bot dans Teams. Il lui répond par un lien, à ouvrir dans l'application en
étant connecté. Teams doit donner, pour son compte, l'adresse de son compte dans la plateforme.
Elle converse ensuite avec l'assistant dans sa conversation personnelle avec le bot, une
conversation à la fois : `/nouvelle` en ouvre une autre.

## Bon à savoir

- Seuls les messages qu'une personne adresse directement à l'application ou au bot sont pris.
  Dans Teams, une conversation de groupe ou un canal est ignoré.
- Dans Telegram et dans Teams, `/nouvelle` ouvre une nouvelle conversation et `/aide` dit
  comment parler au bot.
- Chaque message reçu doit être prouvé : par sa signature pour Slack, par le secret de réception
  pour Telegram, par le jeton signé de Microsoft pour Teams. Un message mal prouvé reçoit la
  même réponse qu'une passerelle inconnue.
- Si l'exploitant fait passer les connexions sortantes par un mandataire, les appels de la
  plateforme à Slack, Telegram et Microsoft passent par lui (voir
  [Connecteurs](connecteurs.md#le-réseau--ce-quun-connecteur-peut-joindre)).

## Voir aussi

- [Messageries instantanées](../utilisateur/messageries-instantanees.md) : converser et
  valider depuis Slack, Telegram ou Teams.
- [Mon compte](../utilisateur/mon-compte.md) : section « Messageries reliées ».
- [Circuit de validation](circuit-validation.md) : qui valide les actions, responsables et
  remplaçants.
- [Connecteurs](connecteurs.md) : vue d'ensemble de l'onglet.

## Références

- ADR-125 et ADR-126 (passerelle Slack, écrans), ADR-127 à ADR-131 (conversations, validations,
  avis au responsable, conversation directe vérifiée dans Slack), ADR-132 (permissions Slack
  vérifiées), ADR-133 à ADR-137 (bot Telegram), ADR-138 à ADR-142 (bot Teams), ADR-147 et
  ADR-148 (action réglée dite telle quelle), ADR-162 (mandataire de l'exploitant), ADR-242 (comptes reliés et fils d'une passerelle
  désactivée, dans le registre des traitements).
- `apps/web/components/admin/connectors/` (`gateways-section.tsx`, `gateway-card.tsx`,
  `gateway-card-frame.tsx`, `gateway-scopes.tsx`, `slack-gateway-form.tsx`,
  `telegram-gateway-form.tsx`, `telegram-gateway-card.tsx`, `teams-gateway-form.tsx`,
  `teams-gateway-card.tsx`).
- `crates/api/src/routes/admin/gateways.rs`, `crates/api/src/services/admin/` (`gateways.rs`,
  `gateway_check.rs`, `telegram_gateway.rs`, `teams_gateway.rs`, `gateway_withdrawal.rs`),
  `crates/api/src/services/gateways/`.
