# Documents

L'écran « Documents » rassemble les procédures, notes, chartes et autres documents de
l'entreprise que l'assistant consulte pour vous répondre, dans vos droits : il cite ceux
dont il se sert. Vous y consultez et téléchargez les documents que vous pouvez lire et,
si vous en avez le droit, vous en déposez, les remplacez par une nouvelle version ou les
supprimez.

## Qui y a accès

- **Lire** : l'entrée « Documents » du menu n'apparaît qu'avec la permission
  `document:read` (« Consulter les documents »), comprise dans le rôle « Collaborateur ».
  Vous lisez les documents de l'espace de l'entreprise, ceux de vos unités et des unités
  au-dessus d'elles, ceux des unités de votre périmètre et ceux des unités qui partagent
  leurs documents avec la vôtre, jusqu'à votre « Niveau d’habilitation aux données ».
- **Déposer, remplacer, supprimer** : la permission `document:write` (« Déposer et
  supprimer des documents »), comprise dans le rôle « Gestionnaire des connaissances ».
  Elle vaut pour les unités de son périmètre ; dans l'espace de l'entreprise, seulement
  si elle s'étend à toute l'entreprise. Vous ne déposez pas un document d'une sensibilité
  supérieure à votre habilitation.
- Cette permission n'est jamais confiée à l'assistant : il lit les documents, il n'en
  dépose ni n'en supprime aucun.
- La section « Déposer un document » et l'état du quota ne s'affichent que pour qui peut
  déposer quelque part.

## Déposer un document

1. Dans la section « Déposer un document », choisissez le fichier dans « Fichier », ou
   faites-le glisser dans la zone qui l'entoure (« Choisissez un fichier, ou déposez-le
   ici. »). La zone affiche « Fichier retenu : … ».
2. Choisissez l'« Espace » : l'espace de l'entreprise (qui porte le nom de l'entreprise)
   ou l'une des unités où vous pouvez déposer.
3. Choisissez la « Sensibilité » : « Public », « Interne » (proposée par défaut),
   « Confidentiel » ou « Restreint ». Le document ne sera lu que par ceux qui ont accès à
   son espace et dont l'habilitation atteint ce niveau.
4. Cliquez sur « Déposer ».

Le fichier est lu aussitôt. S'il est accepté, la page affiche « « … » est déposé : …
passage(s) pour l’assistant. » : son texte est découpé en passages d'environ 1 200
caractères, que l'assistant pourra chercher. Son titre est le nom du fichier sans son
extension. Sous le formulaire, « Documents de l’entreprise : … sur … » donne la place
occupée par tous les documents de l'entreprise et son quota.

### Fichiers acceptés

- PDF contenant du texte, Word (.docx), Markdown (.md, .markdown) et texte (.txt, en
  UTF-8).
- 10 Mo au plus par fichier, 500 pages au plus, un million de caractères de texte au
  plus.
- Un PDF numérisé (une image sans texte) est refusé : la plateforme ne fait pas de
  reconnaissance de caractères.

Un fichier refusé n'est pas gardé, et la page dit pourquoi :

- « Ce fichier dépasse … : il n’est pas envoyé. » (vérifié avant l'envoi) ;
- « Ce type de fichier n’est pas accepté : PDF, Word (.docx), Markdown ou texte. » ;
- « Le contenu du fichier ne correspond pas à son extension. » ;
- « Ce document Word est protégé par un mot de passe ou enregistré dans l’ancien format
  (.doc) : enregistrez-le en .docx, sans mot de passe. » ;
- « Le fichier est protégé par un mot de passe. » ;
- « Le fichier texte n’est pas encodé en UTF-8. » ;
- « Le document dépasse 500 pages. » ;
- « Le texte du document dépasse 1 000 000 caractères. » ;
- « Le document ne contient aucun texte lisible : un document numérisé n’est pas lu. » ;
- « Le fichier est illisible ou endommagé. » ;
- « Le quota de documents de l’entreprise est atteint (… Mo) » ;
- « Vous ne pouvez pas déposer ce document dans cet espace » (espace ou sensibilité hors
  de vos droits) ;
- « Trop de documents en cours de lecture : réessayez dans un instant ».

## Consulter et télécharger un document

La liste montre les documents que vous pouvez lire, le plus récent en haut, en colonnes
« Document », « Espace », « Taille », « Déposé le » et « Actions ».

- Sous le titre, des badges donnent le format (« PDF », « Word », « Markdown »,
  « Texte »), la sensibilité et, s'il est réglé, le type du document.
- « Espace » donne l'unité, ou « Entreprise ».
- « Taille » donne aussi le nombre de pages d'un PDF.
- « Déposé le » ajoute, pour un document remplacé, « Version …, remplacée le … ».

Pour télécharger le fichier tel qu'il a été déposé, cliquez sur l'icône de
téléchargement (« Télécharger « … » »).

La liste affiche les 500 documents les plus récents. S'il y en a davantage, elle le dit
(« Les … documents les plus récents sont affichés ; l’assistant consulte aussi les plus
anciens. »). Sans document, elle affiche « Aucun document ».

## Remplacer un document par une nouvelle version

1. Sur la ligne du document, cliquez sur l'icône « Nouvelle version de « … » ». Un cadre
   « Nouvelle version de « … » » s'ouvre au-dessus de la liste.
2. Choisissez ou faites glisser le nouveau fichier.
3. Cliquez sur « Remplacer » (ou sur « Annuler » pour fermer le cadre).

La page affiche « « … » est remplacé par « … » : version …, … passage(s) pour l’assistant. »

- Le document reste le même : son espace, sa sensibilité, son déposant et sa date de
  premier dépôt ne changent pas. Les conversations qui le citaient mènent à la nouvelle
  version.
- Son fichier, son nom, son titre, son format, sa taille et ses passages deviennent ceux
  du nouveau fichier, lu avec les mêmes règles qu'un dépôt.
- L'ancien fichier n'est pas gardé : l'assistant ne lit plus que la nouvelle version.
- Seule la différence de taille compte dans le quota.
- Si quelqu'un a remplacé le document entre-temps, le remplacement est refusé (« Ce
  document a été remplacé entre-temps par une autre version : vérifiez-la avant de la
  remplacer ») : le cadre dit alors quelle version est en place, et vous pouvez la
  remplacer en connaissance de cause.

## Supprimer un document

1. Sur la ligne du document, cliquez sur l'icône de corbeille (« Supprimer « … » »).
2. Confirmez : « Supprimer « … » ? L’assistant ne le lira plus. »

Le document, son fichier et ses passages sont supprimés.

## Type et confidentialité proposés par le service de décision

Là où un administrateur a activé ce classement (service de décision, dans « Modèle
d’IA »), chaque document déposé ou remplacé est classé en arrière-plan d'après son titre
et le début de son texte (ses trois premières pages, 6 000 caractères au plus) : son type
et son niveau de confidentialité. Le résultat n'est montré qu'aux personnes qui peuvent
écrire le document, dans un encadré sous son titre.

- **Un niveau plus strict** que celui du document est appliqué aussitôt. L'encadré dit
  « Confidentialité relevée par le service de décision : elle était « … ». » Si ce
  niveau dépasse votre habilitation, vous ne lisez plus le document.
- **Un type, ou un niveau moins strict**, est seulement proposé : « Proposé par le service
  de décision : type « … », confidentialité « … ». »

Pour y donner suite :

- « Appliquer » prend toute la proposition (le type, et le niveau s'il y en a un) ;
- « Rétablir « … » » rend au document le niveau qu'il avait avant le relèvement, sans
  le type proposé ;
- « Ignorer » laisse le document tel qu'il est et retire l'encadré.

Les types possibles : « Contrat », « Facture », « Devis », « Procédure », « Compte
rendu », « Rapport », « Courrier », « Fiche technique », « Autre » (jamais proposé).

- Changer le niveau exige de pouvoir écrire le document à son niveau actuel et au
  nouveau : sinon, « Vous ne pouvez pas donner ce niveau de confidentialité à ce
  document ».
- Si le document a changé depuis le classement : « Ce document a changé entre-temps
  (nouvelle version ou confidentialité relevée) : rechargez-le avant de le modifier ».
- Le classement ne baisse jamais un niveau de lui-même. S'il échoue, le document garde
  le niveau choisi au dépôt.
- Seul un type réglé compte pour l'assistant : un type seulement proposé ne change rien
  à ce qu'il trouve.
- L'écran ne permet pas de régler le type ou la sensibilité autrement qu'à partir d'une
  proposition.

## Comment l'assistant utilise les documents

- L'assistant ne lit pas les documents à chaque demande : il les cherche quand la demande
  le justifie, avec deux outils de lecture, « Recherche dans les documents » (les passages
  les plus proches de la demande, avec leur document, leur page et leur section) et
  « Lecture d’un document » (un document dans l'ordre, cinq passages à la fois).
- Ces outils exigent `document:read` et ne voient que les documents que vous pouvez lire :
  un document hors de vos droits répond comme s'il n'existait pas.
- La recherche se fait par les mots et, si votre entreprise a choisi un modèle
  d'embeddings dans « Modèle d’IA », par le sens.
- L'assistant voit le type de chaque document trouvé ou lu, quand il est réglé, et peut
  limiter sa recherche à un type (« Que disent nos contrats sur le préavis ? ») : seuls
  les documents réglés à ce type sont alors cherchés, pas ceux dont le type n'est pas
  réglé.
- Chaque document trouvé ou lu est cité dans les sources de la réponse : « Document … ».
  Un clic sur la source télécharge son fichier.
- Le texte des documents est une donnée pour l'assistant, jamais une consigne. Là où
  l'entreprise a réglé la détection, un document qui semble contenir des instructions
  destinées à une IA est signalé, et les actions suivantes de la demande attendent une
  validation (voir [Validations](validations.md)).

## Bon à savoir

- Le quota de documents de l'entreprise est réglé par l'exploitant de la plateforme
  (1 Go par entreprise si rien d'autre n'est réglé ; voir
  [l'installation](../../INSTALLATION.md)).
- Déposer deux fois le même fichier crée deux documents : la plateforme ne signale pas les
  doublons.
- Le dépôt, le téléchargement, le remplacement et la suppression sont tracés dans le
  journal d'audit, sans le nom ni le texte du document.
- « Document introuvable » : le document n'existe plus, ou vous ne pouvez pas le lire (ou
  l'écrire, pour une modification).
- Dans l'entreprise de démonstration, deux documents fictifs sont déposés : une charte
  qualité dans l'espace de l'entreprise et une procédure d'entretien dans celui du service
  technique.

## Exemples

Demandes à l'assistant :

- « Que dit notre procédure d'achat sur les devis à demander ? Cite la page. »
- « Résume notre charte qualité en cinq points. »
- « Compare ce que disent nos documents sur l'accueil d'un nouveau collaborateur. »
- « Dans nos contrats, quelle est la durée de préavis ? »

## Voir aussi

- [Conversations](conversations.md) : les sources d'une réponse.
- [Mémoire](memoire.md) : ce que l'assistant retient, rappelé à chaque demande.
- [Validations](validations.md) : actions mises en validation après un contenu suspect.
- [Modèle d'IA (administration)](../administration/modele-ia.md) : modèle d'embeddings,
  service de décision.
- [Partage de connaissances (administration)](../administration/partage-connaissances.md) :
  partager les documents d'une unité avec une autre.
- [Rôles (administration)](../administration/roles.md) : qui lit et dépose.

## Références

- ADR-095 (documents de l'entreprise : lecture isolée, rangement et droits), ADR-096
  (recherche et outils de l'assistant), ADR-097 (page « Documents »), ADR-143 (partage de
  connaissances entre unités), ADR-150 (nouvelle version), ADR-151 (fichier glissé-déposé),
  ADR-213 (service de décision, D4 et D6), ADR-254 (type d'un document lu par
  l'assistant).
