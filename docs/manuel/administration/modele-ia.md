# Modèle d’IA

L'onglet « Modèle d’IA » de l'administration règle les modèles qui font travailler
l'assistant de votre entreprise et ce qu'ils peuvent coûter. On y lit la formule de
fourniture du modèle que l'exploitant vous applique. On y choisit le modèle des conversations,
celui qui contrôle les réponses, l'escalade vers un modèle plus puissant et le service de
décision. On y règle aussi la recherche par le sens dans la mémoire, les leçons et les limites
de coût des missions et des évaluations. Chaque réglage change ce que vivent les utilisateurs :
cette page le dit section par section.

## Qui y a accès

L'onglet s'ouvre à qui détient `settings:manage` (« Paramétrer l’espace entreprise ») sur
toute l'entreprise ; cette permission ne s'attribue pas sur une seule unité. Elle est non
délégable : l'assistant ne l'exerce jamais. Elle ouvre aussi l'onglet « Connexion ». Sans
elle, l'onglet n'apparaît pas.

L'onglet montre d'abord « Fourniture du modèle », puis « Niveau du modèle d’IA » (les
préréglages). Les autres sections sont repliées sous « Réglages avancés », dans cet ordre :
« Modèle utilisé par vos conversations », « Modèle de contrôle des réponses », « Escalade de
modèle », « Service de décision », « Recherche dans la mémoire », « Leçons tirées des
conversations », « Limites des missions », « Limite des évaluations des compétences ». Cliquez
sur « Réglages avancés » pour les déplier ; votre navigateur s'en souvient.

## Lire la fourniture du modèle

La section « Fourniture du modèle » se lit seulement : la formule, le plafond et les
versements sont réglés par l'exploitant de la plateforme (voir le
[guide d'installation](../../INSTALLATION.md), étape « La première entreprise et sa
formule »). Elle affiche l'une des trois formules :

- « Clé de votre entreprise : l’exploitant ne fournit pas de modèle » : votre entreprise
  configure son propre fournisseur et paie sa consommation ;
- « Modèle de la plateforme, avec un plafond mensuel » : la clé de l'exploitant sert, dans un
  plafond de dépense par mois civil ;
- « Modèle de la plateforme, sur un crédit prépayé » : la clé de l'exploitant sert, et la
  consommation est déduite d'un crédit versé.

Selon la formule, la section ajoute :

- avec un plafond : « Consommé depuis le … : … sur … », ou, sans plafond à la demande de
  l'exploitant, le seul montant du mois ;
- avec un crédit : « Solde du crédit : … » et le tableau des versements (« Date »,
  « Référence », « Montant »), le plus récent en premier ;
- les parts auxquelles les administrateurs sont prévenus par e-mail ;
- si vos conversations utilisent votre propre fournisseur, ou si le serveur n'a pas de modèle
  de la plateforme, que la formule de l'exploitant ne sert pas pour l'instant.

Les montants, en USD, sont ceux que l'exploitant vous refacture.

**Ce que vivent les utilisateurs.** Une fois le plafond atteint ou le crédit épuisé, plus
aucune demande ne part sur le modèle de la plateforme : aucune nouvelle demande n'est lancée,
et celle en cours s'arrête proprement avant son appel suivant au modèle. La personne lit « Le
plafond mensuel de consommation du modèle de votre entreprise est atteint : contactez votre
administrateur. » ou « Le crédit de consommation du modèle de votre entreprise est épuisé :
contactez votre administrateur. ». La section affiche le même message en rouge. Les leçons et
les résumés ne sont plus faits, une évaluation de compétence s'arrête, et les tests de
connexion sont refusés.

**Alertes.** Chaque compte qui détient `settings:manage` sur toute l'entreprise reçoit un
e-mail quand la consommation du mois atteint une part du plafond, ou quand le solde passe
sous une part du dernier versement. Par défaut : 80 % puis 95 % du plafond ; 20 % puis 5 % du
dernier versement. L'exploitant règle ces parts. Chaque part n'est dite qu'une fois, pour son
mois et son plafond ou pour son versement. Cet e-mail part toujours, quels que soient les
choix de « Mon compte », dès que la plateforme envoie des e-mails.

## Choisir le niveau du modèle

« Niveau du modèle d’IA » propose quatre choix. Les trois premiers sont des préréglages :
la plateforme règle pour vous le modèle de vos conversations et ce qui reprend une réponse
que le contrôle refuse. Ils utilisent les modèles d'Anthropic.

| Choix            | Coût | Modèle des demandes                             | Reprise d'une réponse refusée                                  |
| ---------------- | ---- | ----------------------------------------------- | -------------------------------------------------------------- |
| « Économique »   | €    | Claude Haiku 5.5                                | Claude Sonnet 5.5, 20 USD par mois au plus, 3 fois par demande |
| « Équilibré »    | €€   | Claude Sonnet 5.5                               | Claude Opus 5.5, 50 USD par mois au plus, 3 fois par demande   |
| « Qualité »      | €€€  | Claude Opus 5.5                                 | Aucune                                                         |
| « Personnalisé » |      | Vos propres réglages, dans « Réglages avancés » |

1. Cochez un niveau. « Actuel » marque celui de vos réglages.
2. S'il le faut, saisissez « Clé d’API d’Anthropic » (voir plus bas).
3. Cliquez sur « Appliquer « … » ».

Ce qu'un préréglage règle, et rien d'autre :

- le modèle de vos conversations ;
- l'escalade, après un échec du contrôle seulement, avec son budget mensuel et son nombre
  par demande ;
- le contrôle des réponses par le modèle de vos conversations : un modèle de contrôle choisi
  à part est retiré.

Il n'active jamais le routeur en amont, le conseiller d'Anthropic (advisor) ni Jev. Il ne
touche ni au service de décision, ni à la recherche dans la mémoire, ni aux leçons, ni aux
limites.

Bon à savoir sur les niveaux :

- **Le niveau est lu de vos réglages**, jamais enregistré à part. Une entreprise dont les
  réglages correspondent exactement à un préréglage le voit coché. Sinon, c'est
  « Personnalisé ».
- **Un réglage du modèle changé dans « Réglages avancés » vous fait passer en
  « Personnalisé »** : le modèle des conversations, le modèle de contrôle ou l'escalade.
- **Ce qu'un préréglage remplacerait ou effacerait vous est demandé d'abord.** La question
  commence par « Passer à « … » ? » et dit, selon le cas, « Vos réglages avancés du modèle
  (modèle des conversations, modèle de contrôle et escalade) seront remplacés. » (depuis
  « Personnalisé », ou quand un modèle de contrôle ou une escalade restent sans modèle des
  conversations), et « La clé enregistrée de votre entreprise sera effacée : vos demandes
  passeront par le modèle que vous fournit l’exploitant. » (voir plus bas). Sans votre
  accord, l'API refuse : « Ce préréglage remplacerait des réglages ou une clé enregistrés :
  confirmez-le pour l’appliquer. » Si ce qu'il remplacerait a changé entre votre lecture et
  votre accord (un autre administrateur a changé un réglage), rien n'est appliqué : « Ce que
  ce préréglage remplacerait a changé depuis votre lecture : relisez la question et
  confirmez de nouveau. » L'écran relit alors la question. Quand c'est le fournisseur de
  l'entreprise, sans clé, qui serait retiré, la question dit « Le fournisseur de votre
  entreprise sera retiré : … ».
- **Une nouvelle entreprise**, sans modèle encore, se voit proposer « Économique ».
- **Votre clé** : un préréglage s'applique avec la clé d'Anthropic de votre entreprise. Une
  clé déjà enregistrée pour Anthropic sert de nouveau ; sinon, saisissez-la.
- **Si l'exploitant vous fournit le modèle** (formules 2 et 3), le préréglage dont le modèle
  est celui de la plateforme s'applique sans clé, sur la fourniture de l'exploitant ; son
  escalade compte dans votre plafond ou votre crédit. Si votre entreprise avait sa propre
  clé, elle est alors effacée, après confirmation. Un autre préréglage demande votre propre
  clé ; quand vos demandes passent aujourd'hui par l'exploitant, l'écran prévient : « Ce
  niveau demande votre propre clé d’Anthropic : vos demandes ne passeront plus par le modèle
  que vous fournit l’exploitant. » Le niveau qui s'applique sur la fourniture ne prend pas de clé :
  l'API refuse celle qu'on lui enverrait (« Ce niveau s’applique sur le modèle que vous
  fournit l’exploitant : aucune clé n’est à saisir. »).
- **Chaque application** est inscrite au journal d'audit (« model_preset.applied »), avec le
  niveau d'avant et si la clé de l'entreprise a été remplacée ou effacée, jamais la clé.
- **Une entreprise fournie qui a sa propre clé d'Anthropic pour le modèle de la
  plateforme** lit ce niveau (« Qualité » si c'est Opus) sans bouton pour l'appliquer :
  ses demandes passent déjà par sa clé. Pour revenir à la fourniture de l'exploitant,
  passez par « Réglages avancés » : « Revenir au modèle de la plateforme ».
- **« Personnalisé »** ne change rien de lui-même : il déplie « Réglages avancés », où chaque
  réglage reste tel qu'il est.

## Choisir le modèle des conversations

La carte « Modèle utilisé par vos conversations » dit d'abord quel modèle sert :

- « Modèle de la plateforme : … », quand l'exploitant vous le fournit ;
- « La plateforme ne fournit pas de modèle à votre entreprise : configurez le vôtre. » ;
- ou « Fournisseur de votre entreprise : … », avec les badges « Clé enregistrée » ou « Sans
  clé », « Coût non estimé : modèle absent de la grille » et « Inutilisable » le cas échéant.

Pour utiliser votre propre fournisseur :

1. Cliquez sur « Utiliser le fournisseur de votre entreprise » (ou « Modifier » s'il est déjà
   configuré).
2. Choisissez le « Fournisseur » : « Anthropic (Claude) », « OpenAI », « OpenRouter »,
   « Google Gemini », « Ollama (serveur de l’exploitant) » ou « Compatible OpenAI (serveur de
   l’exploitant) ».
3. Indiquez le « Modèle ». Pour Anthropic, laissé vide, il vaut `claude-opus-5-5` ; pour les
   autres, il est obligatoire.
4. Pour Ollama ou un serveur compatible OpenAI, choisissez le « Serveur (liste de
   l’exploitant) » : seules les adresses que l'exploitant a listées sont proposées.
5. Saisissez la « Clé d’API ». Elle est obligatoire pour les fournisseurs en ligne, facultative
   pour un serveur de l'exploitant. Pour le même fournisseur à la même adresse, laissez-la vide
   pour conserver la clé enregistrée.
6. Cliquez sur « Enregistrer ».

La clé est chiffrée sur le serveur et ne s'affiche plus jamais. Elle ne sert qu'à ce
fournisseur, à cette adresse : en changer demande de la saisir de nouveau. Le changement est
inscrit au journal d'audit (`llm.configured`), sans la clé.

**Ce que vivent les utilisateurs.** Toutes leurs demandes partent chez ce fournisseur, et
seulement chez lui. S'il devient inutilisable (clé illisible, adresse retirée de la liste de
l'exploitant), les conversations s'arrêtent plutôt que de passer par le modèle de la
plateforme : la carte affiche « Vos conversations sont arrêtées : … ». Une demande déjà lancée
garde les modèles qu'elle a pris à son départ, ou à sa reprise après une validation.

Pour revenir en arrière, le bouton dépend de la formule :

- « Revenir au modèle de la plateforme », quand l'exploitant vous fournit un modèle ; la clé
  enregistrée est effacée ;
- « Retirer ce fournisseur » sinon : la confirmation prévient que vos conversations n'auront
  plus de modèle.

### Tester la connexion

Le bouton « Tester la connexion » envoie une très courte requête au modèle qui sert vos
conversations, le vôtre ou celui de la plateforme. Il affiche « Connexion réussie : … a
répondu. » ou « Échec de la connexion : … » avec la raison donnée par le fournisseur. Le test
est compté dans la consommation et inscrit au journal (`llm.tested`). Sur le modèle de la
plateforme, au-delà du plafond ou du crédit, il est refusé avec le message que liraient les
utilisateurs.

## Choisir un modèle de contrôle des réponses

Une réponse de l'assistant qui a des critères à tenir est relue par un modèle : ceux d'une
compétence suivie, d'une mission ou d'un cas d'évaluation. Par défaut, la carte « Modèle de
contrôle des réponses » dit « Les réponses sont relues par le modèle de vos conversations. ».
Un modèle choisi à part, d'un autre fournisseur ou moins coûteux, juge sans avoir écrit la
réponse.

1. Cliquez sur « Choisir un modèle de contrôle » (ou « Modifier le modèle de contrôle »).
2. Remplissez le formulaire comme pour les conversations ; la clé se saisit dans « Clé d’API
   du modèle de contrôle ».
3. Cliquez sur « Enregistrer ».
4. Vérifiez-le avec « Tester le modèle de contrôle » : une faute de frappe dans le nom du
   modèle se voit ainsi tout de suite.

« Revenir au modèle des conversations » retire ce choix et efface sa clé, après confirmation.
Le modèle de contrôle a sa propre clé, toujours celle de votre entreprise, même si vos
conversations utilisent le modèle de la plateforme.

**Ce que vivent les utilisateurs.** Rien ne change dans leurs conversations : le modèle de
contrôle juge, il ne répond ni ne corrige. S'il ne peut pas servir, le modèle des conversations
relit les réponses en attendant (« Le modèle de vos conversations relit les réponses en
attendant : … »), et les conversations continuent. Il reçoit la demande, la réponse et les
sources consultées : vérifiez qu'il convient à vos données.

## Régler l'escalade de modèle

L'escalade fait intervenir un modèle plus puissant seulement quand un mécanisme activé le
demande. Le modèle principal, plus économique, traite le reste.

Il faut d'abord un modèle pour les conversations : votre propre fournisseur, ou le modèle de
la plateforme que l'exploitant vous fournit. Le modèle d'escalade est pris chez le même
fournisseur, avec la même clé et la même adresse : seul son nom change. Il doit différer du
modèle principal et avoir un prix connu de la plateforme : ceux d'Anthropic, et ceux que
l'exploitant de la plateforme a donnés à d'autres modèles, que l'onglet « Consommation »
montre. Sans prix, le budget ne pourrait pas borner ses appels.

1. Dans la carte « Escalade de modèle », indiquez le « Modèle d’escalade (modèle principal :
   …) », par exemple `claude-opus-5-5`.
2. Fixez le « Budget mensuel d’escalade (USD) », de 1 à 10 000 USD.
3. Fixez les « Escalades au plus par demande », de 1 à 50 (5 est proposé).
4. Cochez les mécanismes voulus, tous désactivés par défaut :
   - « Escalade après échec du contrôle » ;
   - « Routeur en amont », qui affiche alors ses règles (section suivante) ;
   - « Conseiller d’Anthropic (advisor) ».
5. Cliquez sur « Enregistrer ».

La carte affiche « Dépensé par l’escalade depuis le … : … sur … ». « Retirer l’escalade »
supprime le réglage après confirmation : les demandes gardent alors le modèle principal.

Les trois mécanismes :

- **« Escalade après échec du contrôle »** : quand une réponse échoue au contrôle et que les
  corrections du modèle principal sont épuisées, le modèle d'escalade reprend la demande là où
  elle en est, une fois par demande. Les actions déjà faites ne sont pas refaites, et les
  validations restent les mêmes.
- **« Routeur en amont »** : le modèle est choisi au début de la demande, selon sa sorte.
- **« Conseiller d’Anthropic (advisor) »** : le modèle principal consulte le modèle d'escalade
  en cours de réponse, chez Anthropic. Chaque consultation compte comme une escalade. La case
  n'est ouverte qu'à trois conditions, sinon elle est grisée avec la raison : l'exploitant a
  ouvert cette fonction, encore en bêta ; les demandes vont chez Anthropic à son adresse
  officielle ; Anthropic accepte ce modèle comme conseiller du modèle principal.

**Les bornes.** Le budget mensuel compte tout ce que les mécanismes ajoutent : appels au
modèle d'escalade, classements du routeur et consultations du conseiller. Il ne compte ni le
contrôle des réponses ni le service de décision. Le mois est le mois civil, à l'heure de
Paris. Une fois le budget du mois ou les escalades de la demande atteints, la demande continue
avec le modèle principal, et c'est inscrit au journal (`model_escalation.limited`). Plusieurs
demandes en cours peuvent dépasser un peu le budget, chacune ignorant les appels encore en vol
des autres. Sur le modèle de la plateforme, chaque appel d'escalade compte aussi dans le
plafond ou le crédit, à son montant refacturé, sans être facturé deux fois.

**Ce que vivent les utilisateurs.** Certaines réponses viennent d'un modèle plus puissant,
sans rien changer à leurs droits, aux validations ni aux outils. Les sous-agents et les
évaluations de compétences restent sur le modèle principal. Si le fournisseur ou l'adresse des
conversations change, le réglage reste mais ne sert plus : la carte affiche « Le fournisseur
ou l’adresse des conversations a changé depuis ce réglage : enregistrez de nouveau le modèle
d’escalade », et les demandes gardent le modèle principal.

## Régler les règles du routeur

Quand « Routeur en amont » est coché, la carte de l'escalade montre une règle par sorte de
demande : « Conversations » (quel que soit le canal : application, Slack, Telegram, Teams),
« Missions » (chacune de leurs étapes), « Tâches planifiées » et « Déclencheurs ». Chaque
règle propose trois choix :

- « Modèle principal » (par défaut) ;
- « Modèle d’escalade » : la demande part directement sur le modèle d'escalade ;
- « Selon un classement de la demande » : un court appel au modèle principal lit la seule
  demande (ses 2 000 premiers caractères) et dit s'il faut le modèle d'escalade. Une réponse
  illisible garde le modèle principal. Son coût entre dans le budget d'escalade ; une fois ce
  budget épuisé, le classement n'est plus fait.

Une version de compétence peut aussi demander le modèle d'escalade : la case « Demande le
modèle d’escalade » se coche dans l'onglet « Compétences ». Quand l'assistant charge cette
version, la demande passe au modèle d'escalade, si le routeur est activé, dans les mêmes
bornes. La compétence prime sur la règle ; la règle, quand elle nomme un modèle, dispense du
classement. Le routeur décide une seule fois, au début de la demande ; il ne fait jamais
revenir une demande au modèle principal. Une demande reprise après une validation n'est pas
routée de nouveau.

## Régler le service de décision

Le service de décision rend des jugements rapides et typés (oui ou non, un choix, une note)
que l'assistant demande à certaines étapes. Ses principes :

- une décision ne peut que rendre l'assistant plus prudent : ajouter une validation humaine,
  bloquer, signaler, ne pas garder. Elle ne lève jamais une permission, une validation ni un
  refus ;
- en cas d'erreur ou de délai dépassé, l'usage applique sa valeur prudente ;
- seuls les champs nécessaires à chaque usage sont envoyés, jamais toute la conversation ni un
  secret.

### Choisir le moteur

Dans la carte « Service de décision », le groupe « Moteur » propose :

- « Modèle principal (…), par défaut : les décisions restent chez le fournisseur de vos
  conversations » ;
- « Jev de TypeSafe (…) », grisé tant que l'exploitant ne l'a pas ouvert (« L’exploitant de
  la plateforme n’a pas ouvert Jev : vos décisions sont prises par votre modèle principal »).

Choisir Jev affiche un avertissement : TypeSafe est un sous-traitant situé hors de l'Union
européenne, à qui l'état minimal de chaque décision est envoyé. Signez son accord de
traitement des données et demandez-lui la conservation nulle (« zero data retention ») avant
de le choisir. Saisissez alors la « Clé d’API TypeSafe » de votre entreprise : ses appels sont
faits avec elle et comptés dans la consommation. Si Jev ne répond pas, le modèle principal
décide à sa place. Le modèle principal, choisi ou en repli, dit sa certitude (faible, moyenne
ou forte) traduite en probabilité par une table fixe : elle n'est pas calibrée, et un seuil
réglé pour Jev ne vaut pas pour lui.

### Régler les usages

Le groupe « Usages » donne, pour chaque usage, un « Mode » et un « Seuil » :

- « Désactivé » (par défaut) ; « Observation (sans effet) » : la décision est prise, comptée
  et inscrite au journal sans rien changer, pour régler son seuil ; « Actif ».
- le seuil va de 0 à 1 (0,5 par défaut). Pour les gardes (mémoire, documents, actions,
  instructions cachées), le baisser rend la garde plus stricte.

Ce que chaque usage change pour les utilisateurs, une fois « Actif » :

- **« Choix du modèle d’une demande » (D1)** : ne sert que là où une règle du routeur est « Selon
  un classement de la demande ». Le service répond « principal » ou « escalade » sur la seule
  demande. « Escalade », ou « principal » avec une confiance sous le seuil, fait partir la
  demande sur le modèle d'escalade, dans son budget. Sans décision, le classement par le
  modèle principal s'applique comme avant.
- **« Choix des compétences à charger » (D2)** : au départ d'une demande, seules les
  compétences utiles à la demande sont listées à l'assistant ; toutes le sont en cas de doute,
  ou au-delà de 20 compétences. Chacune reste chargeable par son nom : rien n'est restreint.
- **« Données sensibles dans la mémoire et les leçons » (D3)** : une mémoire que l'assistant
  enregistre seul dans l'espace personnel d'une personne, et qui contient des données de
  santé, bancaires ou personnelles sensibles, ou que la décision ne peut lire, attend la
  validation de son propriétaire dans « Mémoire ». Une leçon jugée sensible n'est pas gardée.
- **« Type et confidentialité des documents déposés » (D4)** : après chaque dépôt ou nouvelle
  version, le service lit le titre et les trois premières pages. Une confidentialité plus
  stricte est appliquée aussitôt ; une plus basse et le type sont seulement proposés à qui
  peut écrire le document, qui choisit « Appliquer », « Rétablir » ou « Ignorer ». Un déposant
  qui n'a pas l'habilitation du niveau relevé ne lit plus le document.
- **« Validation des actions sensibles » (D5)** : avant qu'une action qui agit parte ou soit
  mise en validation, le service lit l'outil et ses paramètres. Ce qu'il signale (destinataire
  externe, montant élevé, données personnelles, action irréversible, risque élevé) s'ajoute à
  la raison de la validation, lue dans « Validations » et, après « Pourquoi : », dans Slack,
  Telegram et Teams. Une action qui partirait seule attend une validation.
- **« Instructions cachées dans les contenus externes » (D6)** : le début de chaque contenu
  externe qu'un outil rapporte (connecteurs, documents) est lu, ainsi que le nom et le début
  de chaque document joint à un message, au départ de la demande. Un document joint dont la
  lecture a donné un avis, en mode « Actif », le garde : il n'est plus relu, et l'avis vaut
  pour les demandes suivantes de la conversation. Un contenu qui contient des
  instructions destinées à l'IA est remis à l'assistant comme une simple donnée et marqué pour
  la personne ; chaque action suivante de la demande attend une validation, et de même dans
  les demandes suivantes de sa conversation ou les étapes suivantes de sa mission, même une
  fois l'usage désactivé. Ce n'est pas une protection absolue.
- **« Tri des e-mails entrants »** : affiché « (non disponible) », il ne peut pas être réglé.

Pour enregistrer :

1. Choisissez le moteur et, pour Jev, saisissez la clé.
2. Réglez le mode et le seuil de chaque usage.
3. Cliquez sur « Enregistrer ».
4. Cliquez sur « Tester le moteur » : le moteur enregistré, sans repli, dit si un message
   d'essai est une salutation, avec le modèle, le délai de réponse et la probabilité.

« Revenir aux réglages par défaut » remet le modèle principal, désactive tous les usages et
efface la clé TypeSafe, après confirmation. Chaque changement est inscrit au journal
(`decision_service.configured`), sans la clé.

**Ce qui part chez TypeSafe**, avec Jev : la demande (D1, D2, avec le nom et la description de
chaque compétence pour D2), le titre et le texte d'une mémoire ou d'une leçon (D3), le titre et
les premières pages d'un document (D4), l'outil, l'action, ses paramètres et le domaine de
l'adresse e-mail de la personne servie (D5), l'outil et le début du contenu externe, le nom
et le début de chaque document joint à un message (D6). Avec le modèle principal, rien ne part ailleurs que chez le fournisseur de vos
conversations. Les appels sont comptés au rôle « Décision » de la consommation ; sur le modèle
de la plateforme, ceux du modèle principal comptent dans le plafond ou le crédit.

## Choisir la recherche dans la mémoire

Par défaut, la carte « Recherche dans la mémoire » dit « Par les mots seulement. ». Un modèle
d'embeddings cherche aussi par le sens : une demande sur un « véhicule » retrouve la mémoire
qui parle des « camionnettes ».

1. Cliquez sur « Chercher aussi par le sens » (ou « Modifier »).
2. Choisissez le « Fournisseur d’embeddings » : « Mistral AI », « OpenAI », « Ollama (serveur
   de l’exploitant) » ou « Compatible OpenAI (serveur de l’exploitant) ».
3. Indiquez le « Modèle d’embeddings » ; laissé vide, il vaut `mistral-embed` chez Mistral et
   `text-embedding-3-small` chez OpenAI. Le modèle doit produire des vecteurs de 1024
   dimensions.
4. Pour un serveur de l'exploitant, choisissez le « Serveur d’embeddings (liste de
   l’exploitant) ».
5. Réglez au besoin la « Similarité minimale », strictement entre 0 et 1. Laissée vide, elle
   prend la valeur de départ du fournisseur : 0,75 chez Mistral, 0,35 chez OpenAI, 0,5
   ailleurs.
6. Saisissez la « Clé d’API d’embeddings » (obligatoire pour Mistral et OpenAI).
7. Cliquez sur « Enregistrer ».

La carte montre ensuite le fournisseur, le modèle et la similarité, « Mémoires indexées : …
sur … » et « Passages de documents indexés : … sur … ». L'indexation se fait en arrière-plan :
« Actualiser » relit l'avancement. « Tester le modèle d’embeddings » vérifie la connexion.
« Chercher par les mots seulement » supprime le choix, la clé et tous les vecteurs, après
confirmation.

**Ce que vivent les utilisateurs.** L'assistant retrouve les mémoires et les passages de
documents proches d'une demande par leur sens, en plus de leurs mots, et seulement parmi ceux
que la personne peut lire. Tant qu'une mémoire n'est pas indexée, ou si le modèle échoue ou
tarde, les mots la trouvent seuls : la conversation ne s'arrête pas. Le fournisseur reçoit le
texte des mémoires actives, celui des passages des documents, quelle que soit leur
sensibilité, et celui des demandes. Chaque appel est compté dans la consommation.

## Proposer les leçons des conversations

1. Dans la carte « Leçons tirées des conversations », cochez ou décochez « Proposer à chacun
   les leçons de ses conversations ». Le réglage est désactivé par défaut.
2. Cliquez sur « Enregistrer », actif seulement si le choix a changé.

**Ce que vivent les utilisateurs.** Après chaque réponse de l'assistant qui a utilisé des
outils, le modèle des conversations relit la demande et propose au plus une leçon : une façon
de faire qui a fonctionné, un piège évité, une préférence exprimée. Elle arrive dans la
mémoire personnelle de la personne pour qui il a agi : elle seule la voit et la valide dans
« Mémoire ». Une leçon refusée n'est pas reproposée sous le même titre. Chaque relecture est
comptée dans la consommation. Si l'usage D3 du service de décision est actif, une leçon jugée
sensible n'est pas gardée.

## Régler les limites des missions

1. Dans la carte « Limites des missions », réglez les « Étapes au plus par mission », de 1
   à 20, et le « Coût au plus par mission (USD) », de 1 à 60 USD.
2. Cliquez sur « Enregistrer », actif seulement si une valeur a changé.

Sans réglage propre, les limites de la plateforme s'appliquent : 6 étapes et 12 USD. La carte
dit lesquelles servent. « Revenir aux limites de la plateforme » supprime vos limites, après
confirmation.

**Ce que vivent les utilisateurs.** Une mission s'arrête inachevée une fois ses étapes ou son
coût épuisés. Elle garde les limites du jour où elle est confiée : un changement vaut pour les
missions confiées ensuite, jamais pour celles en cours. Le budget de chaque étape reste celui
de la plateforme. Le coût compté est celui que l'entreprise paie.

## Régler la limite des évaluations des compétences

1. Dans la carte « Limite des évaluations des compétences », réglez le « Coût au plus sur 30
   jours (USD) », de 1 à 1 000 USD.
2. Cliquez sur « Enregistrer », actif seulement si la valeur a changé.

La carte montre « Dépensé sur les 30 derniers jours : … ». Sans réglage propre, la limite de
la plateforme s'applique : 50 USD. « Revenir à la limite de la plateforme » supprime la vôtre,
après confirmation.

**Ce que vivent les administrateurs des compétences.** Une fois la limite atteinte, aucune
évaluation ne peut être demandée, et celle en cours s'arrête avant son cas suivant : elle
dépasse donc la limite d'un cas au plus. Ceux qui évaluent les compétences (`skill:manage`) ne
règlent pas cette limite ; ils voient la dépense et la limite dans l'onglet « Compétences ».

## Bon à savoir

- **Clé maître** : sans clé maître configurée par l'exploitant, le serveur ne conserve aucune
  clé. L'onglet le dit : seuls les serveurs sans clé de la liste de l'exploitant peuvent alors
  être choisis, et Jev ne peut pas recevoir de clé.
- **Données envoyées** : les échanges des conversations partent chez le fournisseur choisi.
  Vérifiez qu'il convient à vos données (région, conditions de traitement). Le registre des
  traitements nomme chaque fournisseur qui reçoit des données.
- **Journal** : chaque changement de l'onglet est inscrit au journal d'audit, jamais avec une
  clé.
- **Démonstration** : l'entreprise fictive de démonstration est fournie par l'exploitant, en
  formule avec plafond mensuel.
- Un refus du serveur s'affiche sous le formulaire tel que le serveur le dit, avec ses bornes
  (par exemple « Le budget mensuel d’escalade va de 1 à 10 000 USD »).

## Voir aussi

- [Consommation](consommation.md) : ce que chaque rôle de modèle a coûté.
- [Compétences](competences.md) : la case « Demande le modèle d’escalade », les évaluations et
  leur dépense.
- [Registre des traitements](registre-traitements.md) : les fournisseurs qui reçoivent des
  données.
- [Missions](../utilisateur/missions.md), [Mémoire](../utilisateur/memoire.md),
  [Documents](../utilisateur/documents.md), [Validations](../utilisateur/validations.md) : ce
  que ces réglages changent côté utilisateur.

## Références

- ADR-024 (modèle par entreprise), ADR-074 et ADR-075 (mémoire sémantique), ADR-076 et
  ADR-077 (leçons), ADR-093 (limites des missions), ADR-108 (modèle de contrôle), ADR-154 et
  ADR-155 (limite des évaluations), ADR-207 (escalade, routeur, conseiller), ADR-208 à ADR-212
  (fourniture du modèle, alertes, montants payés), ADR-213 (service de décision, D1 à D6),
  ADR-230 (niveaux du modèle, réglages avancés repliés), ADR-257 (contenu suspect gardé
  pour la suite d'une conversation ou d'une mission).
- `apps/web/components/admin/llm/` (niveaux : `preset-section.tsx`).
- `crates/api/src/routes/admin/` (`llm.rs`, `model_supply.rs`, `model_escalation.rs`,
  `decisions.rs`, `embedding.rs`, `memory_settings.rs`, `mission_settings.rs`,
  `evaluation_settings.rs`), `crates/api/src/services/admin/`,
  `model_presets.rs`, `crates/agent/src/llm/presets.rs`,
  `crates/agent/src/llm/escalation.rs`, `crates/agent/src/llm/advisor.rs`,
  `crates/agent/src/decision/usage.rs`.
