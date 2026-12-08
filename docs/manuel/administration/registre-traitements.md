# Registre des traitements

L'onglet « Registre des traitements » de l'administration donne le registre des activités de
traitement de votre entreprise (article 30 du RGPD) : ce que la plateforme traite pour elle,
dans quel but, sur qui, envoyé à qui et gardé combien de temps. Il est tiré des réglages de
l'entreprise à chaque ouverture, si bien qu'il ne prend jamais de retard sur eux. Il s'adresse
surtout au délégué à la protection des données, qui le lit, le télécharge et le complète dans
son propre registre.

## Qui y a accès

C'est un onglet de la vue avancée : si vous administrez aussi un onglet de la vue simple,
il apparaît avec le bouton « Afficher l’administration avancée » (voir
[Vue simple et vue avancée](premiers-pas.md#vue-simple-et-vue-avancée)).

L'onglet s'ouvre à qui détient `compliance:read` (« Consulter le registre des traitements »)
sur toute l'entreprise ; cette permission ne s'attribue pas sur une seule unité. Elle est non
délégable et ne donne accès à rien d'autre de l'administration : un délégué à la protection
des données lit le registre sans rien administrer. À l'inverse, qui règle les modèles, les
connecteurs, l'audit ou la conservation ne lit pas le registre sans elle. Sans cette
permission, l'onglet n'apparaît pas.

## Lire le registre

L'en-tête « Registre des traitements » nomme le « Responsable du traitement » (votre
entreprise) et la date à laquelle le registre a été tiré de vos réglages. Il suit chaque
changement de vos modèles, connecteurs, passerelles et durées de conservation.

Quand l'exploitant de la plateforme a enregistré vos coordonnées d'après votre contrat, la
carte « Coordonnées du responsable du traitement » les donne : « Raison sociale »,
« Adresse », « Contact » et, si vous en avez, « Représentant dans l’Union » et « Délégué à
la protection des données ». Elle se lit seulement : pour corriger l'une d'elles,
adressez-vous à l'exploitant, qui la change pour vous. Sans coordonnées enregistrées, la
carte n'apparaît pas et elles restent dans la liste « À compléter par votre entreprise ».

Suit une carte par traitement :

- « Comptes et connexion » ;
- « Assistant d’IA des collaborateurs » ;
- « Mémoire de l’assistant » ;
- « Documents déposés » ;
- « Connecteurs et comptes reliés », quand un connecteur est activé, ou quand un connecteur
  désactivé garde encore des données de personnes (comptes reliés, comptes de messagerie,
  autorisations données par chacun) ;
- « Passerelles de conversation », quand une passerelle (Slack, Telegram, Teams) est activée,
  ou quand une passerelle désactivée garde encore des identités reliées ou des fils de
  conversation ;
- « Journal d’audit » ;
- « Consommation » ;
- « Temps gagné » : l'issue de chaque demande et la réponse de la personne à « Cette
  réponse vous a-t-elle fait gagner du temps ? », gardées 25 mois ; le choix de recevoir le
  rapport mensuel du bilan et chaque envoi, sans l'adresse.

Chaque carte donne la finalité, les « Personnes concernées », les « Données », le cas échéant
les « Données sensibles », puis ses destinataires dans un tableau à quatre colonnes :

- « Destinataire » : le service qui reçoit les données ;
- « Reçoit les données pour » : ce qu'il en fait ;
- « Localisation » : ce que la plateforme sait de l'endroit où il se tient ;
- « Choisi par » : « Choisi par l’entreprise » ou « Fourni par l’exploitant (son
  sous-traitant) ».

Un traitement sans destinataire affiche « Aucun destinataire hors de la plateforme. ». La
carte se termine par la « Conservation » et, s'il y en a, des « Remarques ».

Viennent enfin deux listes :

- « Mesures de sécurité » : une description générale, dont le second facteur que l'entreprise
  exige et sa connexion par un fournisseur d'identité ;
- « À compléter par votre entreprise » : ce que seule l'entreprise peut dire (coordonnées du
  responsable et de son délégué, tant que l'exploitant ne les a pas enregistrées, coordonnées
  et contrat de l'exploitant, base légale de chaque traitement, garanties des transferts hors
  de l'Union européenne, information des personnes, analyse d'impact, conservation de ce
  qu'elle exporte).

## Les localisations

La colonne « Localisation » prend l'une de ces valeurs :

- « Fournisseur établi dans l’Union européenne » (Mistral AI, par exemple) ;
- « Groupe établi hors de l’Union européenne : transfert possible, à encadrer (décision
  d’adéquation ou clauses contractuelles types) » (Anthropic, OpenAI, OpenRouter, Google,
  Microsoft, Slack, Telegram, TypeSafe) ;
- « Serveur désigné par l’exploitant : localisation selon son hébergement » ;
- « Service déclaré par l’entreprise : localisation selon son hébergement ou son contrat » ;
- « Infrastructure de l’exploitant de la plateforme » ;
- « Fournisseur inconnu de la plateforme : localisation à vérifier ».

C'est ce que la plateforme sait du fournisseur ; votre contrat avec lui dit où il traite vos
données.

## Ce qui fait apparaître un destinataire

Un destinataire est nommé là où vont les données maintenant :

- le modèle de vos conversations, le vôtre ou celui de l'exploitant quand sa formule vous le
  fournit ; un modèle de contrôle choisi à part ; votre modèle d'embeddings ;
- TypeSafe (Jev), seulement quand Jev est choisi, ouvert par l'exploitant, sa clé enregistrée
  et qu'un usage du service de décision n'est pas désactivé, dans les traitements que servent
  ces usages ;
- chaque connecteur activé, par l'adresse que ses outils atteignent, Microsoft 365 et Google
  Workspace ; le connecteur de démonstration n'a aucun destinataire, une remarque dit que ses
  données sont fictives ;
- chaque passerelle activée et chaque fournisseur d'identité activé ;
- le fournisseur d'identité quand un jeton SCIM existe, le SIEM quand un jeton d'export du
  journal existe ;
- le relais d'e-mails de l'exploitant, quand la plateforme envoie des e-mails.

Hors les coordonnées que l'exploitant a enregistrées pour vous (dont le contact et le
délégué, qui peuvent être une adresse e-mail), le registre ne contient jamais de clé, de
jeton ni d'adresse e-mail.

## Télécharger le registre

1. Cliquez sur « Télécharger (CSV) ».

Le fichier `registre-des-traitements-AAAA-MM-JJ.csv` est daté du jour, à Paris, où le registre
a été tiré. Il s'ouvre tel quel dans un tableur : séparateur point-virgule, encodage UTF-8. Il
compte une ligne par destinataire de chaque traitement (une seule pour un traitement sans
destinataire), en colonnes : « Responsable du traitement », « Traitement », « Finalité »,
« Personnes concernées », « Catégories de données », « Données sensibles », « Destinataire »,
« Reçoit les données pour », « Localisation », « Choisi par », « Durées de conservation » et
« Remarques ». La colonne « Responsable du traitement » donne le nom de l'entreprise, suivi,
une par ligne dans la même cellule, de ses coordonnées quand l'exploitant les a enregistrées.
Les mesures de sécurité et la liste à compléter restent à l'écran.

## Bon à savoir

- **Jamais enregistré** : le registre est tiré à chaque ouverture de l'onglet. Ce qui n'était
  plus vrai hier n'y est plus ; pour garder un état daté, téléchargez-le.
- **Durées** : ce sont celles que la purge applique. Un raccourcissement en attente est dit
  avec le jour où il s'appliquera.
- **Passerelle désactivée** : elle ne prend ni n'écrit aucun message, son service n'est donc
  pas nommé. Tant qu'elle garde des identités reliées (les comptes reliés de sa carte, dans
  « Connecteurs ») ou des fils de conversation, qui portent l'identifiant de chacun chez le
  service, une remarque du traitement des passerelles le dit, avec leur nombre, jamais qui,
  et jusqu'à quand chacun reste. Sans l'un ni l'autre, elle n'apparaît pas.
- **Exclu** : un fournisseur d'identité désactivé n'apparaît pas.

## Voir aussi

- [Modèle d’IA](modele-ia.md) : les modèles et le service de décision qui reçoivent des
  données.
- [Conservation des données](conservation-donnees.md) : les durées que l'entreprise règle.
- [Connexion](connexion.md) : fournisseurs d'identité et second facteur exigé.
- [Journal d’audit](journal-audit.md) : l'export vers un SIEM.
- [Connecteurs](connecteurs.md) et [Passerelles](passerelles.md) : les services joints.

## Références

- ADR-217 (registre tiré des réglages), ADR-218 (écran et téléchargement), ADR-220 (ce que
  garde un connecteur désactivé), ADR-242 (ce que garde une passerelle désactivée),
  ADR-244 (coordonnées enregistrées par l'exploitant), ADR-245 (temps gagné), ADR-255
  (coordonnées montrées dans le registre de l'entreprise).
- `apps/web/components/admin/register/`.
- `crates/api/src/routes/admin/processing_register.rs`,
  `crates/api/src/services/admin/processing_register/`,
  `crates/core/src/processing_register/`.
