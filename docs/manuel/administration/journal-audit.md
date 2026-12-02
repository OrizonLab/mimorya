# Journal d’audit

L'onglet « Journal d’audit » de l'administration montre ce qui s'est passé dans l'espace de
votre entreprise : les actions des personnes, celles de l'assistant et celles de la
plateforme, réussies, refusées ou en échec. Il permet aussi de vérifier que personne n'a
modifié ni supprimé une entrée, et de donner à l'outil de sécurité de l'entreprise (son SIEM)
un jeton pour qu'il lise le journal de lui-même. Il s'adresse aux responsables de la sécurité
et de la conformité.

## Qui y a accès

L'onglet s'ouvre à qui détient l'une de ces deux permissions, chacune sur toute l'entreprise
(elles ne s'attribuent pas sur une seule unité) :

- `audit:read` (« Consulter le journal d’audit ») : le journal et sa vérification ;
- `audit:export` (« Exporter le journal d’audit vers un SIEM ») : la section « Export vers un
  SIEM » et ses jetons.

Chacun ne voit que sa part : qui n'a que `audit:export` voit l'onglet avec les seuls jetons ;
qui n'a que `audit:read` voit le journal et sa vérification, sans les jetons. Sans l'une ni
l'autre, l'onglet n'apparaît pas. Ces deux permissions sont non délégables : l'assistant ne
les exerce jamais, quels que soient les droits de la personne qu'il sert.

## Lire le journal

Le tableau montre les 200 entrées les plus récentes, la plus récente en haut, en cinq
colonnes :

| Colonne      | Contenu                                                                               |
| ------------ | ------------------------------------------------------------------------------------- |
| « Date »     | Le moment de l'action.                                                                |
| « Acteur »   | « Agent » (l'assistant), « Utilisateur » ou « Système » (la plateforme elle-même).    |
| « Action »   | Le code de l'action, par exemple `llm.configured` ou `audit.chain_verified`.          |
| « Résultat » | « Succès », « Refusé » ou « Échec ».                                                  |
| « Détail »   | La sorte et l'identifiant de la ressource concernée, puis la raison quand il y en a. |

Un journal vide affiche « Aucune entrée. ». Une modification d'administration refusée y est
inscrite avec sa raison, comme celle qui vise une ressource introuvable. Le journal ne contient
jamais de secret, de jeton, de mot de passe ni le contenu d'un message.

## Vérifier l'intégrité du journal

Chaque entrée est scellée dans l'ordre, avec la précédente, sous une clé que seul le serveur
détient. Une entrée modifiée ou supprimée rompt cette chaîne. Le scellement a lieu dans la
minute qui suit l'écriture d'une entrée.

1. Dans la carte « Intégrité du journal », collez si vous le souhaitez des ancres gardées
   lors d'une vérification précédente, dans le champ « Ancres à vérifier (facultatif), une par
   ligne : entreprise:place:sceau ». Vingt ancres au plus, chacune de 200 caractères au plus.
2. Cliquez sur « Vérifier le journal ».

La plateforme relit toute la chaîne de votre entreprise et affiche son résultat :

- un badge : « Journal intact », « Journal rompu » (une entrée manque ou a changé) ou « Ancre
  non tenue » (la chaîne tient, mais une ancre donnée n'y est plus) ;
- le nombre d'entrées vérifiées et le nombre d'entrées en attente de scellement ;
- quand la chaîne tient, « Dernière place scellée : n° … » et l'ancre à conserver ;
- la place où commence la chaîne (voir « Bon à savoir ») ;
- chaque rupture, par exemple « Place 12 : entrée supprimée. » ou « Place 12 : l’entrée n° …
  n’est plus celle qui a été scellée. » ;
- pour chaque ancre donnée : « tenue », « sceau différent : la chaîne a été scellée à nouveau
  depuis cette place », « absente : la chaîne s’arrête avant cette place, ou elle y manque » ou
  « avant le début de la chaîne : supprimée avec les entrées de plus de cinq ans ».

Chaque vérification est elle-même inscrite au journal (action `audit.chain_verified`), au nom
de qui l'a demandée, en échec quand la chaîne ne tient pas. Le tableau est rechargé aussitôt.

## Conserver les ancres

Une ancre s'écrit `<entreprise>:<place>:<sceau>`. Elle nomme votre entreprise par son
identifiant ou par son sigle.

1. Après une vérification où la chaîne tient, copiez l'ancre affichée sous « Ancre à
   conserver ».
2. Gardez-la hors de la plateforme (coffre de mots de passe, document de l'équipe sécurité).
3. Lors d'une vérification ultérieure, redonnez-la dans le champ des ancres, avec celles que
   l'exploitant de la plateforme vous aurait transmises.

Une ancre montre ce que la chaîne seule ne montre pas : des entrées retirées en fin de chaîne,
ou une chaîne scellée à nouveau. Quand la chaîne ne tient pas, l'écran ne propose pas de
nouvelle ancre : gardez celles que vous aviez et prévenez l'exploitant.

## Exporter le journal vers un SIEM

La section « Export vers un SIEM » donne à votre SIEM un jeton avec lequel il lit le journal
scellé, page après page, dans l'ordre de la chaîne.

1. Relevez l'« Adresse à lire (méthode GET) » affichée : c'est elle que le SIEM interroge.
2. Dans « Nom du nouveau jeton : le SIEM qui le détiendra », saisissez un nom (80 caractères
   au plus).
3. Cliquez sur « Créer un jeton ».
4. L'encadré « Jeton « … » » montre le jeton une seule fois. Cliquez sur « Copier le jeton »,
   ouvrez au besoin « Exemple de lecture », puis cliquez sur « J’ai noté le jeton ».

Le SIEM envoie le jeton dans l'en-tête `Authorization: Bearer`. Il lit la première page depuis
le début du journal (`?limit=500`), puis chaque page suivante après la dernière place lue, en
donnant son sceau (`?after=<place>&seal=<sceau>&limit=500`). Une page compte 500 entrées par
défaut, 1 000 au plus, et dit si d'autres suivent. Chaque entrée porte sa place, son sceau et
son contenu tel que l'administration le montre, avec en plus l'adresse IP et l'identifiant de
la requête. Le SIEM garde les sceaux : ce sont des ancres à donner à la vérification.

La liste des jetons montre, pour chacun, « Jeton » (son nom), « Créé le » et « Dernier usage »
(« Jamais » avant la première lecture). Le secret n'est jamais réaffiché. La création et le
retrait d'un jeton sont inscrits au journal avec son nom ; une lecture par le SIEM ne l'est
pas, seule la date du dernier usage change.

## Retirer un jeton

1. Sur la ligne du jeton, cliquez sur « Retirer ».
2. Confirmez « Retirer le jeton « … » ? Le SIEM qui le détient ne lira plus rien. ».

Le jeton est refusé dès sa prochaine utilisation. Retirez aussitôt un jeton qui a pu être
divulgué : qui le détient lit tout le journal d'audit de l'entreprise.

## Bon à savoir

- **Entrées en attente** : les entrées de moins d'une minute ne sont pas encore scellées. Elles
  sont comptées « en attente de scellement », non vérifiées, et le SIEM ne les lit qu'une fois
  scellées. Un nombre en attente qui ne baisse pas est à signaler à l'exploitant.
- **Clé maître** : un serveur sans clé maître ne scelle rien. La vérification répond alors
  « Ce serveur ne scelle pas le journal d’audit : aucune clé maître (MIMORYA_MASTER_KEY) n’y
  est configurée. Adressez-vous à l’exploitant de la plateforme. », et la section d'export le
  dit aussi : rien n'est exporté.
- **Une vérification à la fois** : une seconde vérification de votre entreprise pendant la
  première est refusée (« Une vérification du journal d’audit de votre entreprise est déjà en
  cours : attendez son résultat. »). Le serveur en mène peu à la fois ; au-delà, réessayez dans
  un instant. Une vérification relit toute la chaîne : elle dure plus longtemps à mesure que le
  journal grandit.
- **Cinq ans** : le journal est gardé cinq ans, une durée de la plateforme que l'entreprise ne
  règle pas. Les entrées plus anciennes sont supprimées depuis le début de la chaîne, qui garde
  le sceau de la dernière supprimée. La vérification dit alors « La chaîne commence à la place
  n° … », avec le nombre d'entrées supprimées. Une ancre plus ancienne est dite partie avec
  elles, sans faire échouer la vérification. Chaque suppression est inscrite au journal
  (`audit.purged`).
- **Restauration** : si l'exploitant restaure une sauvegarde de la base, la chaîne revient à
  son état d'alors. Les ancres prises depuis ne sont plus tenues. Le SIEM qui reprend après une
  place que la chaîne ne partage plus est refusé ; il reprend depuis une place qu'elle partage
  encore et garde ce qu'il détenait au-delà.
- **Limite de la garantie** : la vérification montre une réécriture faite par qui n'a pas la
  clé du serveur (accès direct à la base, sauvegarde modifiée). Elle ne protège pas d'un
  exploitant qui détient la clé et le code du serveur : c'est le serveur qui vérifie.
- **Données exportées** : le SIEM reçoit les identifiants des comptes, des adresses IP et les
  identifiants des personnes chez Slack, Telegram ou Teams. Ce qui est exporté ne s'efface plus
  depuis la plateforme : sa conservation relève de l'entreprise. Le registre des traitements
  nomme le SIEM dès qu'un jeton existe.
- **Cinq jetons au plus** : au-delà, l'écran affiche « L’entreprise a déjà 5 jetons :
  retirez-en un pour en créer un autre. ».
- L'exploitant vérifie aussi les chaînes de toutes les entreprises depuis le serveur, avec ses
  propres ancres (commande `mimorya-admin verify-audit`).

## Voir aussi

- [Conservation des données](conservation-donnees.md) : les durées que l'entreprise règle,
  et celles de la plateforme.
- [Registre des traitements](registre-traitements.md) : le SIEM parmi les destinataires.
- [Rôles](roles.md) : attribuer `audit:read` et `audit:export`.
- [Consommation](consommation.md) : ce que les modèles ont coûté.

## Références

- ADR-038 (modifications refusées tracées), ADR-178 (journal chaîné et scellé), ADR-179
  (vérification depuis l'administration), ADR-180 (une vérification par entreprise), ADR-181
  (lecture par un SIEM), ADR-182 (jetons d'export dans l'onglet), ADR-198 (cinq ans de
  conservation), ADR-219 (début de la chaîne montré).
- `apps/web/components/admin/audit-tab.tsx`, `apps/web/components/admin/audit-chain/`,
  `apps/web/components/admin/audit-export/`, `apps/web/components/admin/bearer-tokens/`.
- `crates/api/src/routes/admin/activity.rs`, `crates/api/src/routes/admin/audit_chain.rs`,
  `crates/api/src/routes/audit_export.rs`, `crates/api/src/services/audit_chain/`,
  `crates/api/src/services/audit_export/`.
