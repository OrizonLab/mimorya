# Connecteurs : API REST

Beaucoup d'outils métier n'ont pas de serveur MCP mais exposent une API REST. Depuis l'onglet
« Connecteurs », vous décrivez une telle API opération par opération : chaque opération devient
un outil que l'assistant peut appeler, dans les droits de la personne servie et sous les
validations de l'entreprise. Vous pouvez aussi lire les opérations d'une description OpenAPI
pour préremplir le formulaire. Cette page s'adresse aux administrateurs des connecteurs.

## Qui y a accès

- La permission « Configurer les connecteurs » (`connector:manage`), sur toute l'entreprise,
  comme pour tout l'onglet (voir [Connecteurs](connecteurs.md)).
- Chaque outil d'une API exige de la personne servie « Utiliser les connecteurs »
  (`connector:use`), plus les permissions que vous lui associez.
- Le jeton de l'API ne se conserve que si l'exploitant a configuré la clé maîtresse. Sans
  elle, le champ « Jeton d’accès » ne s'affiche pas.

## Ajouter une API REST

1. Dans « Connecteurs », cliquez sur « Ajouter une API REST ».
2. Remplissez « Nom » (2 à 80 caractères, unique parmi les connecteurs de l'entreprise).
3. Remplissez « Préfixe des outils (définitif) » : une minuscule, puis des minuscules ou des
   chiffres, 2 à 16 caractères au total. Les outils s'appelleront `rest_<préfixe>_<opération>`.
   Deux API ne peuvent pas porter le même préfixe ; un serveur MCP peut porter celui d'une API,
   ses outils commençant par `mcp_`.
4. Remplissez « Adresse de l’API (https) », par exemple `https://api.exemple.fr/v1`. Les
   règles du réseau sont celles des serveurs MCP (voir
   [Connecteurs](connecteurs.md#le-réseau--ce-quun-connecteur-peut-joindre)).
5. Si l'API attend sa clé ailleurs que dans `Authorization: Bearer`, nommez l'en-tête dans
   « En-tête du jeton (vide : Authorization: Bearer) », par exemple `X-API-Key`.
6. Saisissez la clé dans « Jeton d’accès (facultatif) ».
7. Décrivez chaque opération dans son cadre « Opération 1 », « Opération 2 »… :
   - « Nom de l’opération » : une minuscule, puis des minuscules, des chiffres ou `_`, 2 à 40
     caractères (par exemple `get_ticket`) ;
   - « Intitulé » : une ligne, 120 caractères au plus (par exemple « Lire un ticket ») ;
   - « Méthode » : `GET`, `POST`, `PUT`, `PATCH` ou `DELETE` ;
   - « Chemin (après l’adresse de l’API) » : il commence par `/`, par exemple
     `/tickets/{id}` ;
   - « Description lue par l’assistant » : ce que fait l'opération et ce qu'elle renvoie, 1 000
     caractères au plus.

   Le formulaire affiche le nom de l'outil obtenu, par exemple `rest_crm_get_ticket`.

8. Pour chaque paramètre, cliquez sur « Ajouter un paramètre » et remplissez :
   - « Nom » (une lettre, puis des lettres sans accent, des chiffres, `_`, `-` ou `.`) ;
   - « Emplacement » : « Chemin », « Requête » ou « Corps (JSON) » ;
   - « Type » : « Texte », « Entier », « Nombre » ou « Vrai ou faux » ;
   - « Requis » (toujours coché pour un paramètre de chemin) ;
   - « Description (facultative) », lue par l’assistant, 300 caractères au plus.

   Un paramètre de chemin s'écrit `{nom}` dans le chemin. La croix retire un paramètre.

9. « Ajouter une opération » ajoute un cadre ; « Retirer l’opération N » en retire un.
10. Cliquez sur « Ajouter l’API ».

La plateforme vérifie la déclaration entière et dit ce qu'elle refuse. Rien n'appelle l'API à
ce moment. L'API apparaît « Non vérifiée ». Tant que vous ne les avez pas associés à des
permissions et à un risque, ses outils ont le risque « Modification » : ils attendent une
validation humaine.

## Ce qu'une déclaration peut contenir

- 50 opérations au plus, de 1 au moins, chacune nommée une seule fois.
- 30 paramètres au plus par opération, chacun nommé une seule fois.
- Un chemin de 500 caractères au plus, qui commence par `/` et ne contient ni `%`, ni `?`, ni
  `#`, ni segment `.` ou `..`. Chaque `{paramètre}` du chemin est un paramètre de chemin
  déclaré, et chaque paramètre de chemin figure dans le chemin.
- Pas de paramètre de corps pour une requête `GET` ou `DELETE`.
- Des textes visibles : un intitulé sur une ligne ; une description avec retours à la ligne et
  tabulations, sans caractère invisible.
- Un en-tête de jeton qui n'appartient pas au protocole : `Authorization`, `Host`, `Cookie`,
  `Accept`, `Accept-Encoding`, `User-Agent`, les en-têtes `Content-…`, `Proxy-…` et `Sec-…`,
  entre autres, sont refusés : « En-tête réservé : « … ». Choisissez celui où l’API attend sa
  clé (par exemple X-API-Key), ou aucun pour « Authorization: Bearer » ».
- 256 Kio au plus pour l'ensemble des opérations.
- Un jeton de 8 à 2 000 caractères : lettres sans accent, chiffres et `- . _ ~ + /`, puis
  éventuellement des `=`.

La déclaration est vérifiée de nouveau à chaque démarrage : l'exploitant peut avoir resserré
les règles du réseau depuis.

## Vérifier la déclaration et associer les outils

1. Sur la carte de l'API, cliquez sur « Vérifier la déclaration ». La plateforme n'appelle pas
   l'API : « Déclaration vérifiée : N outil(s). L’API n’est pas appelée ; le premier appel
   d’une demande dira si elle répond. »
2. Pour chaque outil listé, réglez son activation, son risque et les permissions qu'il exige,
   comme pour un serveur MCP (voir
   [Connecteurs](connecteurs.md#tester-un-connecteur-et-régler-ses-outils)).
3. Cliquez sur « Enregistrer les règles des outils ».

La description qu'un outil d'API REST donne au modèle ne se change pas ici : « La description
d’une opération se change dans sa déclaration (« Modifier ») ». Le modèle la lit telle que vous
l'avez écrite, dans la description de l'outil qui nomme l'API par son préfixe.

## Importer une description OpenAPI

Si l'éditeur de l'API publie sa description OpenAPI 3, elle peut préremplir le formulaire.

1. Dans le formulaire d'une API REST, à l'ajout comme à la modification, trouvez le cadre
   « Importer une description OpenAPI ».
2. Choisissez le fichier dans « Fichier de description » : OpenAPI 3, en JSON ou en YAML,
   768 Kio au plus. Un fichier YAML est converti en JSON dans votre navigateur ; le serveur ne
   lit que du JSON.
3. La plateforme lit le document et propose ses opérations : « N opération(s) proposée(s) ;
   M de plus au plus dans ce formulaire. » Chacune montre sa méthode, son chemin, son intitulé
   et le nom qu'elle prendrait. Les remarques de la plateforme sont dans « Remarques (n) ».
4. Cochez les opérations à garder. Une opération dont le nom est déjà dans le formulaire porte
   « déjà dans le formulaire » et ne se coche pas. On ne coche pas plus d'opérations qu'il ne
   reste de place dans les 50 d'une API.
5. Cliquez sur « Ajouter les opérations cochées (n) » ; « Fermer » abandonne la lecture.
6. Les opérations rejoignent le formulaire, après les vôtres (à la place de l'opération vide
   qu'il ouvre). Si le champ de l'adresse est vide, l'adresse que donne la description le
   remplit.
7. Relisez et corrigez chaque opération, puis cliquez sur « Ajouter l’API » ou
   « Enregistrer ».

La plateforme ne télécharge aucune adresse et n'enregistre rien pendant la lecture : seul le
fichier donné est lu, et rien n'est gardé avant l'enregistrement du formulaire, où la
déclaration entière est vérifiée de nouveau. La lecture n'est pas inscrite au journal d'audit.

### Comment les opérations sont lues

- Chaque opération `GET`, `PUT`, `POST`, `DELETE` ou `PATCH` est proposée, dans l'ordre des
  chemins du document. Une opération dépréciée est écartée, de même que `HEAD`, `OPTIONS` et
  `TRACE`.
- Son nom vient de son `operationId` écrit en minuscules séparées par `_`, sinon de sa méthode
  et de son chemin ; un nom déjà pris reçoit `_2`, `_3`… Son intitulé vient de son résumé ;
  sa description, de sa description, sinon de son résumé. Les textes trop longs sont coupés
  par « … », et leurs caractères invisibles retirés.
- Ses paramètres sont ceux du chemin et de la requête, et les champs d'un corps JSON, de type
  texte, entier, nombre ou booléen. Les valeurs permises d'une énumération rejoignent la
  description du paramètre.
- Ce que la déclaration ne sait pas porter (en-tête, cookie, tableau, objet, variantes,
  corps qui n'est pas du JSON) est laissé de côté et dit dans les remarques quand c'est
  facultatif. Requis, cela écarte l'opération, que son outil ne saurait pas appeler.
- 200 opérations au plus sont proposées ; au-delà, elles sont comptées dans les remarques.

### Descriptions refusées

- « Ce fichier dépasse 768 Kio : il n’est pas lu. »
- « Description Swagger 2.0 : convertissez-la d’abord en OpenAPI 3 »
- « Description YAML illisible (ligne N) : vérifiez le fichier. »
- « Description YAML refusée : des alias répétés plus de 100 fois, ou une fusion « << » qui
  se contient elle-même. »
- « Description illisible : un document JSON ou YAML est attendu. »

## Modifier une API REST

Cliquez sur « Modifier » sur sa carte. Le nom, l'adresse, l'en-tête du jeton, le jeton et les
opérations se changent ; le préfixe, non.

- Un en-tête laissé vide revient à `Authorization: Bearer`.
- Un jeton laissé vide est conservé, sauf si l'adresse change : il ne suit jamais l'API vers
  une autre adresse.
- Retirer une opération, ou changer sa méthode, son chemin ou ses paramètres, retire ses
  règles : vérifiez de nouveau la déclaration pour l'associer. Ainsi, une lecture associée
  sans validation ne devient jamais une suppression sans validation.
- Changer l'adresse, l'en-tête ou le jeton remet l'API « Non vérifiée ».

Cliquez sur « Enregistrer ».

## Ce qu'un appel envoie et ce que lit le modèle

- L'assistant ne peut donner que les paramètres déclarés, chacun de son type ; un texte compte
  4 000 caractères au plus. Un paramètre de chemin est encodé en entier et ne peut pas être
  vide : la requête ne sort jamais de l'adresse de l'API ni du chemin que vous avez écrit.
- Une opération qui attend une validation montre à la personne qui valide la requête
  entière : « Appeler « Intitulé » (API REST « préfixe ») : » suivi de la méthode, de
  l'adresse et du corps. Elle est exécutée telle que validée. Si vous changez l'opération
  pendant l'attente, l'action n'est pas exécutée, et l'assistant l'apprend : « Action modifiée
  depuis la demande de validation ».
- Le modèle lit le statut HTTP et le corps de la réponse, jusqu'à 256 Kio : en JSON, ou en
  texte, sinon seulement nommé (type et taille). Les en-têtes de la réponse ne lui sont pas
  transmis. Une réponse hors `2xx` est un appel en échec, dont il lit quand même le corps.
- Aucune redirection n'est suivie : une réponse `3xx` est un échec. Un appel dure 20 secondes
  au plus.
- Le jeton est masqué dans tout ce que l'API renvoie et dans les échecs.

## Bon à savoir

- Une API dont la déclaration ne se lit plus se supprime plutôt que de se modifier :
  « Déclaration de cette API illisible : supprimez-la puis ajoutez-la de nouveau ».
- La suppression d'une API emporte son jeton (« Supprimer le connecteur « … » et son
  jeton ? »).
- Le journal d'audit garde le type, l'adresse, l'en-tête, le nom des opérations et si un jeton
  est enregistré, jamais le jeton.
- Les textes d'une description importée ne deviennent ce que lit le modèle qu'une fois relus et
  enregistrés par vous.

## Voir aussi

- [Connecteurs](connecteurs.md) : vue d'ensemble, règles des outils, réseau.
- [Circuit de validation](circuit-validation.md) : niveaux d'autonomie et validations.
- [Validations](../utilisateur/validations.md) : ce que voit la personne qui valide un appel.

## Références

- ADR-112 (API REST décrites par l'entreprise), ADR-113 (écran des API REST), ADR-114
  (opérations lues d'une description OpenAPI), ADR-115 (écran de l'import OpenAPI), ADR-025 et
  ADR-026 (réseau et jeton communs aux serveurs MCP).
- `apps/web/components/admin/connectors/` (`rest-form.tsx`, `rest-operation-fields.tsx`,
  `rest-parameters.tsx`, `rest-drafts.ts`, `openapi-import.tsx`, `openapi-document.ts`).
- `crates/api/src/routes/admin/connectors.rs`, `crates/api/src/services/admin/rest_connectors.rs`.
- `crates/connectors/src/rest/` (`checks.rs`, `request.rs`, `response.rs`, `tool.rs`,
  `openapi/`).
